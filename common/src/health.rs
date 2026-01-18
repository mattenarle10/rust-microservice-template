use lambda_http::http::StatusCode;
use lambda_http::{Body, Error, Request, Response};

pub async fn health(_request: Request) -> Result<Response<Body>, Error> {
    Response::builder()
        .status(StatusCode::OK)
        .body(Body::Text("ok".to_string()))
        .map_err(|e| Error::from(e))
}
