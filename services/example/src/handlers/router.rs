use lambda_http::http::StatusCode;
use lambda_http::{Body, Error, Request, Response};

use common::cors::{preflight, with_cors};
use common::health::health;

use super::items::{create_item, get_item, list_items};

pub async fn route(request: Request) -> Result<Response<Body>, Error> {
    let path = request.uri().path().to_string();
    let method = request.method().as_str().to_string();

    let response = match (method.as_str(), path.as_str()) {
        ("OPTIONS", _) => return preflight(),
        ("GET", "/items/health") | ("GET", "/health") => health(request).await?,
        ("GET", "/items") => list_items(request).await?,
        ("POST", "/items") => create_item(request).await?,
        ("GET", p) if p.starts_with("/items/") => {
            let item_id = &p[7..]; // strip "/items/"
            if item_id.is_empty() {
                list_items(request).await?
            } else {
                get_item(item_id).await?
            }
        }
        _ => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::Text("not found".to_string()))?,
    };

    with_cors(response)
}
