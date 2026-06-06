use redis::{AsyncCommands, Client};
use serde::{Deserialize, Serialize};
use crate::state::{SharedState};

const QUEUE_NAME: &str = "logitrack_jobs";

#[derive(Serialize, Deserialize, Debug)]
pub struct LocationJob {
  pub driver_id: String,
  pub lat: f64,
  pub lng: f64,
}

#[derive(Clone)]
pub struct QueueManager {
    redis_client: Client,
    state: SharedState,
}

impl QueueManager {
  pub fn new(redis_url: &str, state: SharedState) -> Self {
    let redis_client = Client::open(redis_url).expect("URL Redis invalide");
    Self{ redis_client, state}
  }

  pub async fn enqueue_location_job(&self, driver_id: String, lat: f64, lng: f64) {
    let mut conn = match self.redis_client.get_multiplexed_tokio_connection().await {
      Ok(c) => c,
      Err(e) => {
        println!("❌ [MQ Producer] Erreur connexion Redis: {}", e);
        return;
      }
    };

    let job = LocationJob {driver_id, lat, lng};
    if let Ok(json_str) = serde_json::to_string(&job) {
      let _: Result<i64, _> = conn.lpush(QUEUE_NAME, json_str).await;
      println!("📦 Job empilé avec succès dans la MQ Rust");
    }
  }

  pub fn start_worker(&self) {
    let client = self.redis_client.clone();
    let _state = self.state.clone();

    tokio::spawn(async move {
      let mut conn = client.get_multiplexed_tokio_connection().await.unwrap();
      println!("📡 Worker MQ Rust démarré et à l'écoute de Redis...");

      loop {
        let res: Result<Option<(String, String)>, _> = conn.brpop(QUEUE_NAME, 0.0).await;

        match res {
          Ok(Some((_, json_payload))) => {
            tokio::spawn(async move {
              if let Ok(job) = serde_json::from_str::<LocationJob>(&json_payload) {
                println!(
                  "⚙️ [Worker MQ Rust] Traitement lourd pour le chauffeur {} (Lat: {}, Lng: {})",
                  job.driver_id, job.lat, job.lng
                );
              }
            });
          }
          Ok(None) => {}
          Err(e) => {
            println!("⚠️ [Worker MQ Rust] Erreur lors du pop: {}. Retentative...", e);
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
          }
        }
      }
    });
  }
}