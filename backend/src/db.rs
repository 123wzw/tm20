use sqlx::{PgPool, postgres::PgPoolOptions, Row};
use crate::spectrum::{VibrationData, AlarmThreshold};
use chrono::{DateTime, Utc};

pub async fn init_db(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .connect(database_url)
        .await?;
    Ok(pool)
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE EXTENSION IF NOT EXISTS timescaledb;
        "#
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS vibration_data (
            device_id TEXT NOT NULL,
            timestamp TIMESTAMPTZ NOT NULL,
            samples REAL[] NOT NULL,
            sample_rate REAL NOT NULL,
            PRIMARY KEY (device_id, timestamp)
        );
        "#
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        SELECT create_hypertable('vibration_data', 'timestamp', if_not_exists => TRUE);
        "#
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS alarm_thresholds (
            id TEXT PRIMARY KEY,
            device_id TEXT NOT NULL,
            name TEXT NOT NULL,
            freq_min REAL NOT NULL,
            freq_max REAL NOT NULL,
            threshold_db REAL NOT NULL,
            consecutive_hits INTEGER NOT NULL DEFAULT 1,
            enabled BOOLEAN NOT NULL DEFAULT TRUE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        );
        "#
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn insert_vibration_data(
    pool: &PgPool,
    data: &VibrationData,
) -> Result<(), sqlx::Error> {
    let timestamp = DateTime::<Utc>::from_timestamp_millis(data.timestamp)
        .unwrap_or_else(Utc::now);

    let samples: Vec<f32> = data.samples.iter().map(|&x| x).collect();

    sqlx::query(
        r#"
        INSERT INTO vibration_data (device_id, timestamp, samples, sample_rate)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (device_id, timestamp) DO NOTHING
        "#
    )
    .bind(&data.device_id)
    .bind(timestamp)
    .bind(&samples[..])
    .bind(data.sample_rate)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_vibration_data_by_time_range(
    pool: &PgPool,
    device_id: &str,
    start_time: i64,
    end_time: i64,
) -> Result<Vec<VibrationData>, sqlx::Error> {
    let start_dt = DateTime::<Utc>::from_timestamp_millis(start_time).unwrap_or_else(Utc::now);
    let end_dt = DateTime::<Utc>::from_timestamp_millis(end_time).unwrap_or_else(Utc::now);

    let records = sqlx::query!(
        r#"
        SELECT device_id, timestamp, samples, sample_rate
        FROM vibration_data
        WHERE device_id = $1 AND timestamp BETWEEN $2 AND $3
        ORDER BY timestamp ASC
        "#,
        device_id,
        start_dt,
        end_dt
    )
    .fetch_all(pool)
    .await?;

    let mut result = Vec::new();
    for record in records {
        let samples: Vec<f32> = record.samples.iter().map(|&x| x).collect();
        result.push(VibrationData {
            device_id: record.device_id,
            timestamp: record.timestamp.timestamp_millis(),
            samples,
            sample_rate: record.sample_rate,
        });
    }

    Ok(result)
}

pub async fn get_vibration_data_stream(
    pool: &PgPool,
    device_id: &str,
    start_time: i64,
    end_time: i64,
    page_size: i32,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    let start_dt = DateTime::<Utc>::from_timestamp_millis(start_time).unwrap_or_else(Utc::now);
    let end_dt = DateTime::<Utc>::from_timestamp_millis(end_time).unwrap_or_else(Utc::now);
    let limit = if page_size > 0 { page_size } else { 100 };

    sqlx::query(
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
    .execute(pool)
    .await
}

pub async fn get_thresholds(pool: &PgPool) -> Result<Vec<AlarmThreshold>, sqlx::Error> {
    let records = sqlx::query(
        r#"
        SELECT id, device_id, name, freq_min, freq_max, threshold_db, consecutive_hits, enabled, created_at, updated_at
        FROM alarm_thresholds
        ORDER BY created_at ASC
        "#
    )
    .fetch_all(pool)
    .await?;

    let mut result = Vec::new();
    for record in records {
        result.push(AlarmThreshold {
            id: record.get("id"),
            device_id: record.get("device_id"),
            name: record.get("name"),
            freq_min: record.get("freq_min"),
            freq_max: record.get("freq_max"),
            threshold_db: record.get("threshold_db"),
            consecutive_hits: record.get::<i32, _>("consecutive_hits"),
            enabled: record.get("enabled"),
            created_at: record.get::<DateTime<Utc>, _>("created_at").timestamp_millis(),
            updated_at: record.get::<DateTime<Utc>, _>("updated_at").timestamp_millis(),
        });
    }

    Ok(result)
}

pub async fn upsert_threshold(
    pool: &PgPool,
    threshold: &AlarmThreshold,
) -> Result<AlarmThreshold, sqlx::Error> {
    let now = Utc::now();

    let record = sqlx::query(
        r#"
        INSERT INTO alarm_thresholds (id, device_id, name, freq_min, freq_max, threshold_db, consecutive_hits, enabled, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        ON CONFLICT (id) DO UPDATE SET
            device_id = EXCLUDED.device_id,
            name = EXCLUDED.name,
            freq_min = EXCLUDED.freq_min,
            freq_max = EXCLUDED.freq_max,
            threshold_db = EXCLUDED.threshold_db,
            consecutive_hits = EXCLUDED.consecutive_hits,
            enabled = EXCLUDED.enabled,
            updated_at = EXCLUDED.updated_at
        RETURNING id, device_id, name, freq_min, freq_max, threshold_db, consecutive_hits, enabled, created_at, updated_at
        "#
    )
    .bind(&threshold.id)
    .bind(&threshold.device_id)
    .bind(&threshold.name)
    .bind(threshold.freq_min)
    .bind(threshold.freq_max)
    .bind(threshold.threshold_db)
    .bind(threshold.consecutive_hits)
    .bind(threshold.enabled)
    .bind(DateTime::<Utc>::from_timestamp_millis(threshold.created_at).unwrap_or(now))
    .bind(now)
    .fetch_one(pool)
    .await?;

    Ok(AlarmThreshold {
        id: record.get("id"),
        device_id: record.get("device_id"),
        name: record.get("name"),
        freq_min: record.get("freq_min"),
        freq_max: record.get("freq_max"),
        threshold_db: record.get("threshold_db"),
        consecutive_hits: record.get::<i32, _>("consecutive_hits"),
        enabled: record.get("enabled"),
        created_at: record.get::<DateTime<Utc>, _>("created_at").timestamp_millis(),
        updated_at: record.get::<DateTime<Utc>, _>("updated_at").timestamp_millis(),
    })
}

pub async fn delete_threshold(pool: &PgPool, id: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        DELETE FROM alarm_thresholds WHERE id = $1
        "#
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}
