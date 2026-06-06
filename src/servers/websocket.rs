use axum::extract::{State, WebSocketUpgrade};
use axum::extract::ws::{Message, WebSocket};
use axum::response::IntoResponse;
use futures_util::{SinkExt, StreamExt};
use crate::state::SharedState;

pub async fn ws_handler(
  ws: WebSocketUpgrade,
  State(state): State<SharedState>
) -> impl IntoResponse{
  ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: SharedState) {
  println!("🔌 Nouveau client connecté aux WebSockets (Rust)");

  let mut rx = {
    let lock = state.lock().await;
    lock.tx.subscribe()
  };

  let (mut sender, mut receiver) = socket.split();

  let mut send_task = tokio::spawn(async move {
    while let Ok(msg) = rx.recv().await {
      if let Ok(json_str) = serde_json::to_string(&msg) {
        if sender.send(Message::Text(json_str)).await.is_err() {
          break
        }
      }
    }
  });

  let mut recv_task = tokio::spawn(async move {
    while let Some(Ok(_)) = receiver.next().await {

    }
  });

  tokio::select! {
    _ = &mut send_task => recv_task.abort(),
    _ = &mut recv_task => send_task.abort()
  }

  println!("🔌 Un client WebSocket s'est déconnecté (Rust)");
}