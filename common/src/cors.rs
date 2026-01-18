use lambda_http::http::StatusCode;
use lambda_http::{Body, Error, Response};

pub fn cors_headers() -> [(&'static str, &'static str); 4] {
    [
        ("Access-Control-Allow-Origin", "*"),
        ("Access-Control-Allow-Methods", "GET, POST, PATCH, DELETE, OPTIONS"),
        ("Access-Control-Allow-Headers", "Content-Type, Authorization"),
        ("Access-Control-Max-Age", "86400"),
    ]
}

pub fn preflight() -> Result<Response<Body>, Error> {
    let mut builder = Response::builder().status(StatusCode::NO_CONTENT);
    for (key, value) in cors_headers() {
        builder = builder.header(key, value);
    }
    builder.body(Body::Empty).map_err(|e| Error::from(e))
}

pub fn with_cors(response: Response<Body>) -> Result<Response<Body>, Error> {
    let (parts, body) = response.into_parts();
    let mut builder = Response::builder().status(parts.status);
    for (key, value) in parts.headers.iter() {
        builder = builder.header(key, value);
    }
    for (key, value) in cors_headers() {
        builder = builder.header(key, value);
    }
    builder.body(body).map_err(|e| Error::from(e))
}
