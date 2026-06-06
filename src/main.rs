use std::net::{SocketAddr};
use axum::Router;
use axum::routing::{get, post};
use crate::servers::grpc::MyTrackingService;
use crate::servers::rest::update_location_handler;
use crate::servers::websocket::ws_handler;
use tonic::transport::Server as TonicServer;
use crate::servers::grpc::proto::tracking_service_server::TrackingServiceServer;
use crate::servers::soap::soap_handler;

pub mod state;
pub mod servers;

#[tokio::main]
async fn main() {
    println!("🚀 Initialisation du moteur LogiTrack en Rust...");

    let webhook_secret = "super-secret-key-logitrack-rust".to_string();

    let app_state = state::create_initial_state(webhook_secret);

    let redis_url = "redis://127.0.0.1:6379";
    let queue_manager = crate::servers::queue::QueueManager::new(redis_url, app_state.clone());

    queue_manager.start_worker();

    {
        let mut lock = app_state.lock().await;
        lock.queue_manager = Some(queue_manager);
    }

    let grpc_state = app_state.clone();

    tokio::spawn(async move {
        let grpc_addr: SocketAddr = "[127.0.0.1]:50051".parse().unwrap();
        println!("📡 Serveur gRPC (Binaire Tonic) à l'écoute sur {}", grpc_addr);

        let service = MyTrackingService {state: grpc_state};

        TonicServer::builder()
            .add_service(TrackingServiceServer::new(service))
            .serve(grpc_addr)
            .await
            .unwrap();
    });

    let app = Router::new()
        .route("/api/v1/drivers/:driverId/location", post(update_location_handler))
        .route("/ws", get(ws_handler))
        .route("/soap", post(soap_handler))
        .with_state(app_state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("📡 Serveur HTTP (Axum) à l'écoute sur http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
