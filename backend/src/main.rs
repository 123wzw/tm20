mod grpc;
mod mqtt;
mod db;
mod websocket;
mod alarm;

use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use actix_web::{App, HttpServer, web, HttpResponse, Responder};
use actix_cors::Cors;
use tracing::info;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use chrono::Utc;

pub mod spectrum {
    tonic::include_proto!("spectrum");
}

#[derive(Deserialize)]
struct UpsertThresholdRequest {
    id: Option<String>,
    device_id: String,
    name: String,
    freq_min: f32,
    freq_max: f32,
    threshold_db: f32,
    consecutive_hits: Option<i32>,
    enabled: Option<bool>,
    created_at: Option<i64>,
}

async fn get_thresholds_handler(
    state: web::Data<AppState>,
) -> impl Responder {
    match db::get_thresholds(&state.db_pool).await {
        Ok(thresholds) => HttpResponse::Ok().json(thresholds),
        Err(e) => HttpResponse::InternalServerError().json(format!("Error: {}", e)),
    }
}

async fn upsert_threshold_handler(
    state: web::Data<AppState>,
    req: web::Json<UpsertThresholdRequest>,
) -> impl Responder {
    let now = Utc::now().timestamp_millis();
    
    let threshold = spectrum::AlarmThreshold {
        id: req.id.clone().unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
        device_id: req.device_id.clone(),
        name: req.name.clone(),
        freq_min: req.freq_min,
        freq_max: req.freq_max,
        threshold_db: req.threshold_db,
        consecutive_hits: req.consecutive_hits.unwrap_or(1),
        enabled: req.enabled.unwrap_or(true),
        created_at: req.created_at.unwrap_or(now),
        updated_at: now,
    };

    match db::upsert_threshold(&state.db_pool, &threshold).await {
        Ok(saved) => {
            let _ = state.threshold_tx.send(saved.clone());
            HttpResponse::Ok().json(saved)
        }
        Err(e) => HttpResponse::InternalServerError().json(format!("Error: {}", e)),
    }
}

async fn delete_threshold_handler(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> impl Responder {
    let id = path.into_inner();
    
    match db::delete_threshold(&state.db_pool, &id).await {
        Ok(_) => {
            let thresholds = state.thresholds.read().await;
            if let Some(threshold) = thresholds.iter().find(|t| t.id == id) {
                let mut deleted = threshold.clone();
                deleted.enabled = false;
                drop(thresholds);
                let _ = state.threshold_tx.send(deleted);
            }
            HttpResponse::Ok().json("Deleted")
        }
        Err(e) => HttpResponse::InternalServerError().json(format!("Error: {}", e)),
    }
}

async fn get_historical_handler(
    state: web::Data<AppState>,
    query: web::Query<HistoricalQuery>,
) -> impl Responder {
    let device_id = query.device_id.clone();
    let start_time = query.start_time;
    let end_time = query.end_time;
    let page_size = query.page_size.unwrap_or(100);

    let pool = state.db_pool.clone();

    HttpResponse::Ok()
        .content_type("application/x-ndjson")
        .streaming(async_stream::stream! {
            use futures::StreamExt;
            
            let start_dt = DateTime::<Utc>::from_timestamp_millis(start_time).unwrap_or_else(Utc::now);
            let end_dt = DateTime::<Utc>::from_timestamp_millis(end_time).unwrap_or_else(Utc::now);
            let mut current_start = start_dt;
            let limit = if page_size > 0 { page_size } else { 100 };

            loop {
                let rows = sqlx::query(
                    r#"
                    SELECT device_id, timestamp, samples, sample_rate
                    FROM vibration_data
                    WHERE device_id = $1 AND timestamp BETWEEN $2 AND $3
                    ORDER BY timestamp ASC
                    LIMIT $4
                    "#
                )
                .bind(&device_id)
                .bind(current_start)
                .bind(end_dt)
                .bind(limit)
                .fetch_all(&pool)
                .await;

                match rows {
                    Ok(records) => {
                        if records.is_empty() {
                            break;
                        }

                        let mut last_ts = current_start;
                        for record in records {
                            let samples: Vec<f32> = record.get::<Vec<f32>, _>("samples");
                            let ts = record.get::<DateTime<Utc>, _>("timestamp");
                            last_ts = ts;

                            let data = serde_json::json!({
                                "device_id": record.get::<String, _>("device_id"),
                                "timestamp": ts.timestamp_millis(),
                                "magnitudes": samples,
                                "sample_rate": record.get::<f32, _>("sample_rate"),
                                "alarm_freq_indices": []
                            });

                            yield Ok::<_, std::convert::Infallible>(bytes::Bytes::from(
                                serde_json::to_string(&data).unwrap() + "\n"
                            ));
                        }

                        if records.len() < limit as usize {
                            break;
                        }

                        current_start = last_ts + chrono::Duration::milliseconds(1);
                    }
                    Err(e) => {
                        yield Ok::<_, std::convert::Infallible>(bytes::Bytes::from(
                            format!("{{\"error\": \"{}\"}}\n", e)
                        ));
                        break;
                    }
                }
            }
        })
}

#[derive(Deserialize)]
struct HistoricalQuery {
    device_id: String,
    start_time: i64,
    end_time: i64,
    page_size: Option<i32>,
}

#[derive(Clone)]
pub struct AppState {
    pub db_pool: sqlx::PgPool,
    pub vibration_tx: broadcast::Sender<spectrum::VibrationData>,
    pub threshold_tx: broadcast::Sender<spectrum::AlarmThreshold>,
    pub alarm_tx: broadcast::Sender<spectrum::AlarmEvent>,
    pub thresholds: Arc<RwLock<Vec<spectrum::AlarmThreshold>>>,
    pub alarm_hit_counts: Arc<DashMap<String, i32>>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost:5432/vibration_db".to_string());
    
    let mqtt_host = std::env::var("MQTT_HOST")
        .unwrap_or_else(|_| "localhost".to_string());
    let mqtt_port: u16 = std::env::var("MQTT_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(1883);

    let pool = db::init_db(&database_url).await?;
    db::run_migrations(&pool).await?;

    let thresholds = db::get_thresholds(&pool).await?;
    info!("Loaded {} alarm thresholds from database", thresholds.len());

    let (vibration_tx, _) = broadcast::channel::<spectrum::VibrationData>(100);
    let (threshold_tx, _) = broadcast::channel::<spectrum::AlarmThreshold>(100);
    let (alarm_tx, _) = broadcast::channel::<spectrum::AlarmEvent>(100);

    let state = AppState {
        db_pool: pool.clone(),
        vibration_tx: vibration_tx.clone(),
        threshold_tx: threshold_tx.clone(),
        alarm_tx: alarm_tx.clone(),
        thresholds: Arc::new(RwLock::new(thresholds)),
        alarm_hit_counts: Arc::new(DashMap::new()),
    };

    let mut threshold_rx = threshold_tx.subscribe();
    let threshold_state = state.clone();
    tokio::spawn(async move {
        while let Ok(threshold) = threshold_rx.recv().await {
            let mut thresholds = threshold_state.thresholds.write().await;
            if let Some(pos) = thresholds.iter().position(|t| t.id == threshold.id) {
                thresholds[pos] = threshold;
            } else {
                thresholds.push(threshold);
            }
            info!("Threshold cache updated: {}", threshold.name);
        }
    });

    let mut alarm_notifier = alarm::AlarmNotifier::new();
    let mut alarm_rx = alarm_tx.subscribe();
    let alarm_state = state.clone();
    tokio::spawn(async move {
        while let Ok(event) = alarm_rx.recv().await {
            let thresholds = alarm_state.thresholds.read().await;
            if let Some(threshold) = thresholds.iter().find(|t| t.id == event.threshold_id) {
                alarm_notifier.notify_alarm(&event, threshold).await;
            }
        }
    });

    let mqtt_state = state.clone();
    tokio::spawn(async move {
        if let Err(e) = mqtt::start_mqtt_subscriber(&mqtt_host, mqtt_port, mqtt_state).await {
            eprintln!("MQTT subscriber error: {}", e);
        }
    });

    let grpc_state = state.clone();
    let grpc_addr = std::env::var("GRPC_ADDR")
        .unwrap_or_else(|_| "[::1]:50051".to_string());
    tokio::spawn(async move {
        if let Err(e) = grpc::start_grpc_server(&grpc_addr, grpc_state).await {
            eprintln!("gRPC server error: {}", e);
        }
    });

    let http_addr = std::env::var("HTTP_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8081".to_string());
    
    info!("Starting HTTP server on {}", http_addr);
    info!("Starting gRPC server on {}", grpc_addr);

    HttpServer::new(move || {
        let cors = Cors::permissive();
        
        App::new()
            .app_data(web::Data::new(state.clone()))
            .wrap(cors)
            .route("/ws", web::get().to(websocket::ws_index))
            .route("/health", web::get().to(|| async { "OK" }))
            .route("/api/thresholds", web::get().to(get_thresholds_handler))
            .route("/api/thresholds", web::post().to(upsert_threshold_handler))
            .route("/api/thresholds/{id}", web::delete().to(delete_threshold_handler))
            .route("/api/historical", web::get().to(get_historical_handler))
    })
    .bind(&http_addr)?
    .run()
    .await?;

    Ok(())
}
