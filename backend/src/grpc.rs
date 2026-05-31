use tonic::{transport::Server, Request, Response, Status, Streaming};
use futures::Stream;
use std::pin::Pin;
use chrono::{DateTime, Utc};
use sqlx::{Row, PgPool};
use crate::{AppState, spectrum::*};
use crate::db;

pub struct SpectrumServiceImpl {
    state: AppState,
}

async fn get_vibration_data_chunked(
    pool: &PgPool,
    device_id: &str,
    start_time: i64,
    end_time: i64,
    page_size: i32,
) -> Result<Vec<SpectrumData>, sqlx::Error> {
    let start_dt = DateTime::<Utc>::from_timestamp_millis(start_time).unwrap_or_else(Utc::now);
    let end_dt = DateTime::<Utc>::from_timestamp_millis(end_time).unwrap_or_else(Utc::now);
    let limit = if page_size > 0 { page_size } else { 100 };

    let records = sqlx::query(
        r#"
        SELECT device_id, timestamp, samples, sample_rate
        FROM vibration_data
        WHERE device_id = $1 AND timestamp BETWEEN $2 AND $3
        ORDER BY timestamp ASC
        LIMIT $4
        "#
    )
    .bind(device_id)
    .bind(start_dt)
    .bind(end_dt)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    let mut result = Vec::new();
    for record in records {
        let samples: Vec<f32> = record.get::<Vec<f32>, _>("samples");
        result.push(SpectrumData {
            device_id: record.get("device_id"),
            timestamp: record.get::<DateTime<Utc>, _>("timestamp").timestamp_millis(),
            frequencies: Vec::new(),
            magnitudes: samples,
            sample_rate: record.get("sample_rate"),
            alarm_freq_indices: Vec::new(),
        });
    }

    Ok(result)
}

#[tonic::async_trait]
impl spectrum_service_server::SpectrumService for SpectrumServiceImpl {
    type GetHistoricalSpectraStream = Pin<Box<dyn Stream<Item = Result<SpectrumData, Status>> + Send>>;

    async fn get_historical_spectra(
        &self,
        request: Request<TimeRangeRequest>,
    ) -> Result<Response<Self::GetHistoricalSpectraStream>, Status> {
        let req = request.into_inner();
        let pool = self.state.db_pool.clone();
        let page_size = req.page_size;
        let device_id = req.device_id.clone();
        let start_time = req.start_time;
        let end_time = req.end_time;

        let stream = async_stream::stream! {
            let mut current_start = start_time;
            let page_size = if page_size > 0 { page_size } else { 100 };
            let mut has_more = true;

            while has_more {
                match get_vibration_data_chunked(&pool, &device_id, current_start, end_time, page_size).await {
                    Ok(batch) => {
                        if batch.is_empty() {
                            has_more = false;
                        } else {
                            if let Some(last) = batch.last() {
                                current_start = last.timestamp + 1;
                            }
                            for data in batch {
                                yield Ok(data);
                            }
                            if batch.len() < page_size as usize {
                                has_more = false;
                            }
                        }
                    }
                    Err(e) => {
                        yield Err(Status::internal(e.to_string()));
                        has_more = false;
                    }
                }
            }
        };

        Ok(Response::new(Box::pin(stream)))
    }

    type StreamSpectraStream = Pin<Box<dyn Stream<Item = Result<SpectrumData, Status>> + Send>>;

    async fn stream_spectra(
        &self,
        request: Request<StreamRequest>,
    ) -> Result<Response<Self::StreamSpectraStream>, Status> {
        let _req = request.into_inner();
        let mut rx = self.state.vibration_tx.subscribe();

        let stream = async_stream::stream! {
            loop {
                match rx.recv().await {
                    Ok(v) => {
                        yield Ok(SpectrumData {
                            device_id: v.device_id,
                            timestamp: v.timestamp,
                            frequencies: Vec::new(),
                            magnitudes: v.samples,
                            sample_rate: v.sample_rate,
                            alarm_freq_indices: Vec::new(),
                        });
                    }
                    Err(e) => {
                        yield Err(Status::internal(e.to_string()));
                    }
                }
            }
        };

        Ok(Response::new(Box::pin(stream)))
    }

    async fn get_thresholds(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ThresholdList>, Status> {
        let thresholds = db::get_thresholds(&self.state.db_pool)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(ThresholdList { thresholds }))
    }

    async fn update_threshold(
        &self,
        request: Request<ThresholdUpdate>,
    ) -> Result<Response<AlarmThreshold>, Status> {
        let mut threshold = request.into_inner().threshold.unwrap_or_default();
        
        if threshold.id.is_empty() {
            threshold.id = uuid::Uuid::new_v4().to_string();
        }
        if threshold.created_at == 0 {
            threshold.created_at = Utc::now().timestamp_millis();
        }
        threshold.updated_at = Utc::now().timestamp_millis();

        let saved = db::upsert_threshold(&self.state.db_pool, &threshold)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        let _ = self.state.threshold_tx.send(saved.clone());

        Ok(Response::new(saved))
    }

    async fn delete_threshold(
        &self,
        request: Request<ThresholdDelete>,
    ) -> Result<Response<Empty>, Status> {
        let id = request.into_inner().id;

        db::delete_threshold(&self.state.db_pool, &id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        let thresholds = self.state.thresholds.read().await;
        if let Some(threshold) = thresholds.iter().find(|t| t.id == id) {
            let mut deleted = threshold.clone();
            deleted.enabled = false;
            drop(thresholds);
            let _ = self.state.threshold_tx.send(deleted);
        }

        Ok(Response::new(Empty {}))
    }

    type StreamThresholdsStream = Pin<Box<dyn Stream<Item = Result<AlarmThreshold, Status>> + Send>>;

    async fn stream_thresholds(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Self::StreamThresholdsStream>, Status> {
        let mut rx = self.state.threshold_tx.subscribe();

        let stream = async_stream::stream! {
            loop {
                match rx.recv().await {
                    Ok(threshold) => {
                        yield Ok(threshold);
                    }
                    Err(e) => {
                        yield Err(Status::internal(e.to_string()));
                    }
                }
            }
        };

        Ok(Response::new(Box::pin(stream)))
    }
}

pub async fn start_grpc_server(addr: &str, state: AppState) -> Result<(), Box<dyn std::error::Error>> {
    let service = SpectrumServiceImpl { state };

    Server::builder()
        .add_service(spectrum_service_server::SpectrumServiceServer::new(service))
        .serve(addr.parse()?)
        .await?;

    Ok(())
}
