use tonic::{Request, Response, Status};
use crate::state::SharedState;

pub mod proto {
  tonic::include_proto!("tracking");
}

use proto::{DriverRequest, DriverResponse};

pub struct MyTrackingService{
  pub state: SharedState
}

#[tonic::async_trait]
impl proto::tracking_service_server::TrackingService for MyTrackingService {
  async fn get_driver_status(
    &self,
    request: Request<DriverRequest>,
  ) -> Result<Response<DriverResponse>, Status> {
    let req = request.into_inner();

    let lock = self.state.lock().await;

    match lock.drivers.get(&req.driver_id) {
      Some(driver) => {
        let reply = DriverResponse {
          driver_id: driver.driver_id.clone(),
          name: driver.name.clone(),
          last_status: "AVAILABLE".to_string(),
        };
        Ok(Response::new(reply))
      }
      None => {
        Err(Status::not_found("Chauffeur non trouvé dans le hub Rust"))
      }
    }
  }
}