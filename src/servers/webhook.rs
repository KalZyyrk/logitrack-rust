use std::time::{SystemTime, UNIX_EPOCH};
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

#[derive(Clone)]
pub struct WebhookManager {
  client: reqwest::Client,
  secret_key: String
}


impl WebhookManager {
  pub fn new(secret: String) -> Self {
    Self {
      client: reqwest::Client::new(),
      secret_key: secret
    }
  }

  pub fn trigger_webhook(&self, target_url: String, event_type: String, data: serde_json::Value) {
    let client = self.client.clone();
    let secret = self.secret_key.clone();

    tokio::spawn(async move {
      let timestamp = SystemTime::now()
          .duration_since(UNIX_EPOCH)
          .unwrap()
          .as_secs();

      let payload = serde_json::json!({
        "event": event_type,
        "timestamp": timestamp,
        "data": data,
      });

      let json_bytes = serde_json::to_vec(&payload).unwrap();

      let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
          .expect("HMAC capable d'accepter des clés de toutes tailles");
      mac.update(&json_bytes);
      let result = mac.finalize();
      let signature_hex = hex::encode(result.into_bytes());

      match client
          .post(&target_url)
          .header("Content-Type", "application/json")
          .header("X-LogiTrack-Signature", signature_hex)
          .body(json_bytes)
          .send()
          .await
      {
        Ok(response) => {
          println!(
            "📡 [Webhook Rust] Événement envoyé. Statut du partenaire: {}",
            response.status()
          );
        }
        Err(e) => {
          println!("❌ [Webhook Rust] Erreur lors de l'envoi vers {}: {}", target_url, e);
        }
      }
    });
  }
}