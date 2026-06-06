use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, Mutex};
use serde::{Deserialize, Serialize};
use crate::servers::queue::QueueManager;
use crate::servers::webhook::WebhookManager;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Driver {
  pub driver_id: String,
  pub name: String,
  pub lat: f64,
  pub lng: f64,
}

#[derive(Debug, Serialize, Clone)]
pub struct WsMessage {
    pub event: String,
    pub data: Driver
}

pub struct HubState {
  pub drivers: HashMap<String, Driver>,
  pub tx: broadcast::Sender<WsMessage>,
  pub webhook_manager: WebhookManager,
  pub queue_manager: Option<QueueManager>
}

pub type SharedState = Arc<Mutex<HubState>>;

pub fn create_initial_state(webhook_secret: String) -> SharedState {
  let mut drivers = HashMap::new();
  let (tx, _) = broadcast::channel(16384);
  let webhook_manager = WebhookManager::new(webhook_secret);
  drivers.insert(
    "driver-1".to_string(),
    Driver{
      driver_id: "driver-1".to_string(),
      name: "Alexandre".to_string(),
      lat: 48.8566,
      lng: 2.3522,
    }
  );

  Arc::new(Mutex::new(HubState {drivers, tx, webhook_manager, queue_manager: None }))
}

