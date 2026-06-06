use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use crate::state::SharedState;

#[derive(Deserialize, Debug)]
#[serde(rename = "Envelope")]
pub struct SoapEnvelopeRequest {
  #[serde(rename="Body")]
  pub body: SoapBodyRequest,
}

#[derive(Deserialize, Debug)]
pub struct SoapBodyRequest {
  #[serde(rename = "GetDriverStatus")]
  pub get_driver_status: GetDriverStatusRequest,
}

#[derive(Deserialize, Debug)]
pub struct GetDriverStatusRequest {
  #[serde(rename = "driverId")]
  pub driver_id: String,
}

#[derive(Serialize, Debug)]
#[serde(rename = "soapenv:Envelope")]
pub struct SoapEnvelopeResponse {
  #[serde(rename = "xmlns:soapenv")]
  pub xmlns_soapenv: String,
  #[serde(rename = "xmlns:web")]
  pub xmlns_web: String,
  #[serde(rename = "soapenv:Body")]
  pub body: SoapBodyResponse,
}

#[derive(Serialize, Debug)]
pub struct SoapBodyResponse {
  #[serde(rename = "web:GetDriverStatusResponse")]
  pub response: GetDriverStatusResponse,
}

#[derive(Serialize, Debug)]
pub struct GetDriverStatusResponse {
  #[serde(rename = "web:status")]
  pub status: String,
}

pub async fn soap_handler(
  State(state): State<SharedState>,
  body_content: String
) -> impl IntoResponse {
  let soap_req: SoapEnvelopeRequest = match quick_xml::de::from_str(&body_content) {
    Ok(req) => req,
    Err(e) => {
      println!("❌ [SOAP] Erreur de parsing XML: {}", e);
      return (StatusCode::BAD_REQUEST, "Malformed SOAP XML").into_response();
    }
  };

  let driver_id = soap_req.body.get_driver_status.driver_id;

  let lock = state.lock().await;
  let status_text = if lock.drivers.contains_key(&driver_id) {
    "ACTIVE"
  } else {
    "NOT_FOUND"
  };

  let soap_resp = SoapEnvelopeResponse {
    xmlns_soapenv: "http://schemas.xmlsoap.org/soap/envelope/".to_string(),
    xmlns_web: "http://www.examples.com/wsdl/TrackingService.wsdl".to_string(),
    body: SoapBodyResponse {
      response: GetDriverStatusResponse {
        status: status_text.to_string(),
      },
    },
  };

  let mut xml_output = String::new();
  xml_output.push_str(r#"<?xml version="1.0" encoding="utf-8"?>"#);
  
  match quick_xml::se::to_string(&soap_resp) {
    Ok(serialized_xml) => {
      xml_output.push_str(&serialized_xml);

      axum::response::Response::builder()
          .status(StatusCode::OK)
          .header("Content-Type", "text/xml; charset=utf-8")
          .body(axum::body::Body::from(xml_output))
          .unwrap()
    }
    Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "XML Serialization Error").into_response(),
  }
}