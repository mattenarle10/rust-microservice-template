use lambda_http::service_fn;
use lambda_http::Error;

mod handlers;
mod models;

#[tokio::main]
async fn main() -> Result<(), Error> {
    lambda_http::run(service_fn(handlers::route)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::handlers::route;
    use lambda_http::Body;
    use lambda_http::http::{Request as HttpRequest, StatusCode};

    #[tokio::test]
    async fn health_returns_ok() {
        let request = HttpRequest::builder()
            .method("GET")
            .uri("/items/health")
            .body(Body::Empty)
            .expect("failed to build request");

        let response = route(request).await.expect("handler failed");
        assert_eq!(response.status(), StatusCode::OK);
    }
}
