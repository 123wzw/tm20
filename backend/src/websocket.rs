use actix_web::{
    web::{self, Payload},
    Error, HttpResponse, HttpRequest,
};
use actix_web_actors::ws;
use actix::prelude::*;
use serde::Serialize;
use crate::AppState;
use crate::spectrum::AlarmThreshold;

#[derive(Serialize, Clone)]
pub struct VibrationMessage {
    pub device_id: String,
    pub timestamp: i64,
    pub samples: Vec<f32>,
    pub sample_rate: f32,
}

#[derive(Serialize, Clone)]
pub struct ThresholdMessage {
    pub r#type: String,
    pub threshold: ThresholdData,
}

#[derive(Serialize, Clone)]
pub struct ThresholdData {
    pub id: String,
    pub device_id: String,
    pub name: String,
    pub freq_min: f32,
    pub freq_max: f32,
    pub threshold_db: f32,
    pub consecutive_hits: i32,
    pub enabled: bool,
    pub updated_at: i64,
}

impl From<AlarmThreshold> for ThresholdData {
    fn from(t: AlarmThreshold) -> Self {
        Self {
            id: t.id,
            device_id: t.device_id,
            name: t.name,
            freq_min: t.freq_min,
            freq_max: t.freq_max,
            threshold_db: t.threshold_db,
            consecutive_hits: t.consecutive_hits,
            enabled: t.enabled,
            updated_at: t.updated_at,
        }
    }
}

#[derive(Message)]
#[rtype(result = "()")]
pub enum WsMessage {
    Vibration(VibrationMessage),
    Threshold(ThresholdMessage),
}

struct WsSession {
    state: AppState,
}

impl Actor for WsSession {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        let mut vibration_rx = self.state.vibration_tx.subscribe();
        let mut threshold_rx = self.state.threshold_tx.subscribe();
        let addr = ctx.address();

        actix::spawn(async move {
            loop {
                tokio::select! {
                    Ok(data) = vibration_rx.recv() => {
                        let msg = VibrationMessage {
                            device_id: data.device_id,
                            timestamp: data.timestamp,
                            samples: data.samples,
                            sample_rate: data.sample_rate,
                        };
                        let _ = addr.send(WsMessage::Vibration(msg)).await;
                    }
                    Ok(threshold) = threshold_rx.recv() => {
                        let msg = ThresholdMessage {
                            r#type: "update".to_string(),
                            threshold: threshold.into(),
                        };
                        let _ = addr.send(WsMessage::Threshold(msg)).await;
                    }
                    else => break,
                }
            }
        });
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WsSession {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(msg)) => ctx.pong(&msg),
            Ok(ws::Message::Text(text)) => ctx.text(text),
            Ok(ws::Message::Binary(bin)) => ctx.binary(bin),
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            _ => (),
        }
    }
}

impl Handler<WsMessage> for WsSession {
    type Result = ();

    fn handle(&mut self, msg: WsMessage, ctx: &mut Self::Context) {
        match msg {
            WsMessage::Vibration(msg) => {
                if let Ok(json) = serde_json::to_string(&msg) {
                    ctx.text(json);
                }
            }
            WsMessage::Threshold(msg) => {
                if let Ok(json) = serde_json::to_string(&msg) {
                    ctx.text(json);
                }
            }
        }
    }
}

pub async fn ws_index(
    state: web::Data<AppState>,
    req: HttpRequest,
    stream: Payload,
) -> Result<HttpResponse, Error> {
    let session = WsSession {
        state: (**state).clone(),
    };
    let resp = ws::start(session, &req, stream)?;
    Ok(resp)
}
