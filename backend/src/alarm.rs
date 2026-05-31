use crate::spectrum::{AlarmEvent, AlarmThreshold};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::{info, error, warn};
use serde::Serialize;

#[derive(Clone)]
pub struct AlarmNotifier {
    webhook_url: Option<String>,
    last_notifications: HashMap<String, Instant>,
    min_interval: Duration,
}

impl AlarmNotifier {
    pub fn new() -> Self {
        let webhook_url = std::env::var("WECHAT_WEBHOOK_URL").ok();
        if webhook_url.is_some() {
            info!("WeChat webhook configured");
        } else {
            warn!("WECHAT_WEBHOOK_URL not set, alarm notifications will be logged only");
        }

        Self {
            webhook_url,
            last_notifications: HashMap::new(),
            min_interval: Duration::from_secs(60),
        }
    }

    pub fn should_notify(&mut self, threshold_id: &str) -> bool {
        let now = Instant::now();
        if let Some(last) = self.last_notifications.get(threshold_id) {
            if now.duration_since(*last) < self.min_interval {
                return false;
            }
        }
        self.last_notifications.insert(threshold_id.to_string(), now);
        true
    }

    pub async fn notify_alarm(
        &mut self,
        event: &AlarmEvent,
        threshold: &AlarmThreshold,
    ) {
        info!(
            "ALARM TRIGGERED: Device {} - {} ({:.1} dB > {:.1} dB) at frequency band {:.0}-{:.0} Hz",
            event.device_id,
            event.threshold_name,
            event.max_magnitude,
            event.threshold_db,
            event.freq_min,
            event.freq_max,
        );

        if !self.should_notify(&event.threshold_id) {
            info!("Alarm notification suppressed due to rate limiting");
            return;
        }

        if let Some(url) = &self.webhook_url {
            if let Err(e) = self.send_wechat_notification(url, event, threshold).await {
                error!("Failed to send WeChat notification: {}", e);
            }
        }
    }

    async fn send_wechat_notification(
        &self,
        url: &str,
        event: &AlarmEvent,
        threshold: &AlarmThreshold,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let message = WeChatMessage::markdown(&format!(
            "## 设备振动报警\n\n\
            **设备ID**: {}\n\n\
            **报警规则**: {}\n\n\
            **频率范围**: {:.0} - {:.0} Hz\n\n\
            **最大幅值**: {:.2} dB\n\n\
            **阈值**: {:.2} dB\n\n\
            **超出量**: {:.2} dB\n\n\
            **时间**: <t:{}>
            ",
            event.device_id,
            event.threshold_name,
            event.freq_min,
            event.freq_max,
            event.max_magnitude,
            event.threshold_db,
            event.max_magnitude - event.threshold_db,
            event.timestamp / 1000,
        ));

        let client = reqwest::Client::new();
        let response = client.post(url)
            .json(&message)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await?;
            return Err(format!("WeChat API error: {} - {}", status, text).into());
        }

        info!("WeChat notification sent successfully");
        Ok(())
    }
}

#[derive(Serialize)]
struct WeChatMessage {
    msgtype: String,
    markdown: WeChatMarkdown,
}

#[derive(Serialize)]
struct WeChatMarkdown {
    content: String,
}

impl WeChatMessage {
    fn markdown(content: &str) -> Self {
        Self {
            msgtype: "markdown".to_string(),
            markdown: WeChatMarkdown {
                content: content.to_string(),
            },
        }
    }
}

pub fn check_alarm(
    magnitudes: &[f32],
    sample_rate: f32,
    thresholds: &[AlarmThreshold],
    device_id: &str,
    timestamp: i64,
    hit_counts: &mut HashMap<String, i32>,
) -> Vec<AlarmEvent> {
    let mut events = Vec::new();
    let n = magnitudes.len();
    let freq_resolution = sample_rate / (n * 2) as f32;

    for threshold in thresholds {
        if !threshold.enabled || threshold.device_id != device_id {
            continue;
        }

        let start_bin = (threshold.freq_min / freq_resolution).floor() as usize;
        let end_bin = (threshold.freq_max / freq_resolution).ceil() as usize;
        let start_bin = start_bin.min(n.saturating_sub(1));
        let end_bin = end_bin.min(n);

        let mut max_magnitude = f32::NEG_INFINITY;
        let mut has_exceedance = false;

        for i in start_bin..end_bin {
            if i < magnitudes.len() && magnitudes[i] > max_magnitude {
                max_magnitude = magnitudes[i];
            }
            if i < magnitudes.len() && magnitudes[i] > threshold.threshold_db {
                has_exceedance = true;
            }
        }

        if has_exceedance {
            let count = hit_counts.entry(threshold.id.clone()).or_insert(0);
            *count += 1;

            if *count >= threshold.consecutive_hits {
                events.push(AlarmEvent {
                    id: uuid::Uuid::new_v4().to_string(),
                    device_id: device_id.to_string(),
                    threshold_id: threshold.id.clone(),
                    threshold_name: threshold.name.clone(),
                    freq_min: threshold.freq_min,
                    freq_max: threshold.freq_max,
                    max_magnitude,
                    threshold_db: threshold.threshold_db,
                    timestamp,
                });
                *count = 0;
            }
        } else {
            hit_counts.remove(&threshold.id);
        }
    }

    events
}
