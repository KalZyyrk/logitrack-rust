use std::net::SocketAddr;
use std::time::Duration;
use axum::{routing::{post, get}, Router};
use tokio::net::TcpListener;
use tokio_tungstenite::connect_async;
use futures_util::StreamExt;

// On importe les modules de notre propre binaire (nom de ton package dans Cargo.toml)
use logitrack_rust::state;
use logitrack_rust::server::rest::update_location_handler;
use logitrack_rust::server::websocket::ws_handler;

#[tokio::test]
async fn test_rest_to_websocket_integration() {
  // 1. Initialisation d'un State isolé pour le test
  let test_secret = "test-secret-key".to_string();
  let app_state = state::create_initial_state(test_secret);

  // 2. Configuration d'un routeur Axum dédié au test
  let app = Router::new()
      .route("/api/v1/drivers/:driverId/location", post(update_location_handler))
      .route("/ws", get(ws_handler))
      .with_state(app_state.clone());

  // 3. Liaison sur un port libre éphémère (port 0) pour éviter les conflits
  let addr = SocketAddr::from(([127, 0, 0, 1], 0));
  let listener = TcpListener::bind(addr).await.unwrap();
  let local_addr = listener.local_addr().unwrap(); // On récupère le port assigné par l'OS

  // Lancement du serveur en tâche de fond
  tokio::spawn(async move {
    axum::serve(listener, app).await.unwrap();
  });

  // 4. Connexion d'un CLIENT WebSocket de test sur ce serveur éphémère
  let ws_url = format!("ws://{}/ws", local_addr);
  let (ws_stream, _) = connect_async(&ws_url)
      .await
      .expect("❌ Impossible de connecter le client WS de test");
  let (_, mut ws_receiver) = ws_stream.split();

  // 5. Simulation de la requête HTTP POST REST d'ingestion via reqwest
  let client = reqwest::Client::new();
  let post_url = format!("http://{}/api/v1/drivers/driver-test/location", local_addr);

  let payload = serde_json::json!({
        "lat": 43.2965,
        "lng": 5.3698
    });

  let response = client
      .post(&post_url)
      .json(&payload)
      .send()
      .await
      .expect("❌ Échec du POST REST");

  assert_eq!(response.status(), reqwest::StatusCode::OK);

  // 6. Interception asynchrone du message sur la WebSocket avec un Timeout
  let ws_msg_future = ws_receiver.next();

  match tokio::time::timeout(Duration::from_millis(500), ws_msg_future).await {
    Ok(Some(Ok(msg))) => {
      let text = msg.to_text().unwrap();
      let json_val: serde_json::Value = serde_json::from_str(text).unwrap();

      // Assertions sur la structure du payload reçu par la socket
      assert_eq!(json_val["event"], "LOCATION_UPDATED");
      assert_eq!(json_val["data"]["driver_id"], "driver-test");
      assert_eq!(json_val["data"]["lat"], 43.2965);
      assert_eq!(json_val["data"]["lng"], 5.3698);
      println!("✅ Test d'intégration REST -> WebSocket réussi avec succès !");
    }
    Ok(None) | Ok(Some(Err(_))) => panic!("❌ Erreur lors de la réception du message WS"),
    Err(_) => panic!("⏳ Timeout : Le serveur WebSocket n'a envoyé aucun message suite au POST REST"),
  }

  // 7. Vérification finale : Est-ce que la donnée est bien stockée dans le State ?
  let lock = app_state.lock().await;
  let driver_in_state = lock.drivers.get("driver-test").unwrap();
  assert_eq!(driver_in_state.name, "Chauffeur Anonyme");
}