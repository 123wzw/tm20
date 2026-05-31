use rumqttc::{MqttOptions, AsyncClient, Event, Packet, QoS};
use serde::Deserialize;
use crate::{AppState, spectrum::VibrationData, db, alarm};
use tracing::{info, error, warn};
use std::time::Duration;
use std::collections::HashMap;

#[derive(Deserialize)]
struct MqttVibrationMessage {
    device_id: String,
    timestamp: i64,
    samples: Vec<f32>,
    sample_rate: f32,
}

struct ExponentialBackoff {
    current_delay: Duration,
    max_delay: Duration,
    factor: u32,
    attempts: u32,
}

impl ExponentialBackoff {
    fn new(initial_delay: Duration, max_delay: Duration, factor: u32) -> Self {
        Self {
            current_delay: initial_delay,
            max_delay,
            factor,
            attempts: 0,
        }
    }

    fn next_delay(&mut self) -> Duration {
        let delay = self.current_delay;
        self.attempts += 1;
        self.current_delay = std::cmp::min(
            self.current_delay * self.factor,
            self.max_delay,
        );
        delay
    }

    fn reset(&mut self) {
        self.current_delay = Duration::from_secs(1);
        self.attempts = 0;
    }

    fn attempts(&self) -> u32 {
        self.attempts
    }
}

async fn create_mqtt_client(
    host: &str,
    port: u16,
) -> Result<(AsyncClient, rumqttc::EventLoop), Box<dyn std::error::Error>> {
    let client_id = format!("vibration-backend-{}", uuid::Uuid::new_v4());
    let mut mqttoptions = MqttOptions::new(client_id, host, port);
    mqttoptions.set_keep_alive(Duration::from_secs(15));
    mqttoptions.set_connection_timeout(Duration::from_secs(10));

    let (client, eventloop) = AsyncClient::new(mqttoptions, 50);

    client.subscribe("sensors/+/vibration", QoS::AtLeastOnce).await?;

    Ok((client, eventloop))
}

fn compute_fft_simple(samples: &[f32]) -> Vec<f32> {
    let n = samples.len();
    let n2 = n / 2;
    let mut magnitudes = vec![0.0; n2];

    for k in 0..n2 {
        let mut real = 0.0;
        let mut imag = 0.0;
        for t in 0..n {
            let window = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * t as f32 / (n - 1) as f32).cos());
            let windowed = samples[t] * window;
            let angle = (-2.0 * std::f32::consts::PI * k as f32 * t as f32) / n as f32;
            real += windowed * angle.cos();
            imag += windowed * angle.sin();
        }
        let magnitude = (real * real + imag * imag).sqrt() / (n as f32 * 0.5);
        let db = 20.0 * magnitude.max(1e-10).log10();
        magnitudes[k] = db;
    }

    magnitudes
}

async fn handle_mqtt_event(
    event: Event,
    state: &AppState,
    backoff: &mut ExponentialBackoff,
) -> bool {
    match event {
        Event::Incoming(Packet::Publish(publish)) => {
            let payload_str = String::from_utf8_lossy(&publish.payload);
            
            match serde_json::from_str::<MqttVibrationMessage>(&payload_str) {
                Ok(msg) => {
                    let vibration_data = VibrationData {
                        device_id: msg.device_id.clone(),
                        timestamp: msg.timestamp,
                        samples: msg.samples.clone(),
                        sample_rate: msg.sample_rate,
                    };

                    let thresholds = state.thresholds.read().await;
                    let magnitudes = compute_fft_simple(&msg.samples);
                    let mut hit_counts = HashMap::new();
                    for entry in state.alarm_hit_counts.iter() {
                        hit_counts.insert(entry.key().clone(), *entry.value());
                    }

                    let alarm_events = alarm::check_alarm(
                        &magnitudes,
                        msg.sample_rate,
                        &thresholds,
                        &msg.device_id,
                        msg.timestamp,
                        &mut hit_counts,
                    );

                    for (k, v) in hit_counts {
                        if v > 0 {
                            state.alarm_hit_counts.insert(k, v);
                        } else {
                            state.alarm_hit_counts.remove(&k);
                        }
                    }

                    drop(thresholds);

                    for event in alarm_events {
                        let _ = state.alarm_tx.send(event);
                    }

                    if let Err(e) = db::insert_vibration_data(&state.db_pool, &vibration_data).await {
                        error!("Failed to insert vibration data: {}", e);
                    }

                    let _ = state.vibration_tx.send(vibration_data);
                }
                Err(e) => {
                    error!("Failed to parse MQTT message: {}", e);
                }
            }
            true
        }
        Event::Incoming(Packet::ConnAck(_)) => {
            info!("MQTT connected successfully");
            backoff.reset();
            true
        }
        Event::Incoming(Packet::SubAck(_)) => {
            info!("MQTT subscription confirmed");
            true
        }
        Event::Outgoing(_) => {
            true
        }
        _ => {
            true
        }
    }
}

pub async fn start_mqtt_subscriber(
    host: &str,
    port: u16,
    state: AppState,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut backoff = ExponentialBackoff::new(
        Duration::from_secs(1),
        Duration::from_secs(60),
        2,
    );

    loop {
        info!("Attempting to connect to MQTT broker at {}:{} (attempt {})", 
              host, port, backoff.attempts() + 1);

        match create_mqtt_client(host, port).await {
            Ok((client, mut eventloop)) => {
                info!("MQTT client created, starting event loop");
                
                loop {
                    match eventloop.poll().await {
                        Ok(event) => {
                            if !handle_mqtt_event(event, &state, &mut backoff).await {
                                break;
                            }
                        }
                        Err(e) => {
                            error!("MQTT event loop error: {}", e);
                            break;
                        }
                    }
                }

                warn!("MQTT connection lost, will retry");
                let _ = client.disconnect().await;
            }
            Err(e) => {
                error!("Failed to create MQTT client: {}", e);
            }
        }

        let delay = backoff.next_delay();
        warn!("Retrying MQTT connection in {:?}...", delay);
        tokio::time::sleep(delay).await;
    }
}
