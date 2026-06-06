use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::response::IntoResponse;
use serde::Deserialize;
use crate::state::{Driver, SharedState, WsMessage};

#[derive(Deserialize)]
pub struct LocationPayload {
    pub lat: f64,
    pub lng: f64,
}

pub async fn update_location_handler(
    Path(driver_id): Path<String>,
    State(state): State<SharedState>,
    Json(payload): Json<LocationPayload>
) -> impl IntoResponse {
    let mut lock =  state.lock().await;

    let name = match lock.drivers.get(&driver_id) {
        Some(d) => d.name.clone(),
        None => "Chauffeur Anonyme".to_string(),
    };

    let updated_driver = Driver {
        driver_id: driver_id.clone(),
        name,
        lat: payload.lat,
        lng: payload.lng,
    };

    lock.drivers.insert(driver_id, updated_driver.clone());

    let _ = lock.tx.send(WsMessage {
        event: "LOCATION_UPDATED".to_string(),
        data: updated_driver.clone()
    });

    let webhook_manager = lock.webhook_manager.clone();
    let driver_json = serde_json::to_value(&updated_driver).unwrap();

    let partner_url = "http://localhost:3001/webhook-receiver".to_string();
    webhook_manager.trigger_webhook(partner_url, "driver.location_updated".to_string(), driver_json);

    if let Some(ref qm) = lock.queue_manager {
        let qm_clone = qm.clone();
        let d_id = updated_driver.driver_id.clone();
        let lat = updated_driver.lat.clone();
        let lng = updated_driver.lng.clone();

        tokio::spawn(async move {
            qm_clone.enqueue_location_job(d_id, lat, lng).await;
        });
    }

    (
        StatusCode::OK,
        Json(serde_json::json!({
            "success": true,
            "message": "Location updated inside Rust Arc<Mutex> State"
        })),
    )
}
