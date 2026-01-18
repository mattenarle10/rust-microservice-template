use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use lambda_http::http::StatusCode;
use lambda_http::{Body, Request, Response};
use once_cell::sync::OnceCell;
use serde::{Deserialize, Serialize};

/// Auth mode: Dev uses simple tokens, Cognito verifies JWTs against AWS Cognito.
pub enum AuthMode {
    Dev,
    Cognito,
}

pub struct AuthConfig {
    pub mode: AuthMode,
}

impl AuthConfig {
    pub fn from_env() -> Self {
        let mode = match std::env::var("AUTH_MODE") {
            Ok(value) if value.eq_ignore_ascii_case("cognito") => AuthMode::Cognito,
            _ => AuthMode::Dev,
        };
        AuthConfig { mode }
    }
}

/// Authenticated user extracted from JWT.
pub struct AuthUser {
    pub user_id: String,
    pub email: String,
    pub role: String,
}

/// JWT claims structure.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub role: String,
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub exp: u64,
}

/// Extract authenticated user from request.
pub async fn get_auth_user(request: &Request) -> Result<AuthUser, Response<Body>> {
    let auth_header = request
        .headers()
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            Response::builder()
                .status(StatusCode::UNAUTHORIZED)
                .body(Body::Text("missing authorization header".to_string()))
                .unwrap()
        })?;

    let claims = parse_token(auth_header).ok_or_else(|| {
        Response::builder()
            .status(StatusCode::UNAUTHORIZED)
            .body(Body::Text("invalid token".to_string()))
            .unwrap()
    })?;

    Ok(AuthUser {
        user_id: claims.user_id,
        email: claims.email,
        role: claims.role,
    })
}

pub fn parse_token(header: &str) -> Option<Claims> {
    let config = AuthConfig::from_env();
    match config.mode {
        AuthMode::Dev => parse_dev_token(header),
        AuthMode::Cognito => verify_cognito_jwt(header),
    }
}

/// Dev mode: parse "Bearer dev:email:role" tokens.
pub fn parse_dev_token(header: &str) -> Option<Claims> {
    const PREFIX: &str = "Bearer dev:";
    if !header.starts_with(PREFIX) {
        return None;
    }

    let rest = &header[PREFIX.len()..];
    let mut parts = rest.split(':');
    let email = parts.next()?.trim().to_string();
    if email.is_empty() {
        return None;
    }

    let role = parts.next().unwrap_or("user").trim().to_string();
    let sub = format!("dev-{}", email);
    let user_id = format!("dev-user-{}", email.replace('@', "-at-"));

    Some(Claims {
        sub,
        email,
        role,
        user_id,
        exp: 9999999999,
    })
}

// Cognito JWT verification

#[derive(Debug, Deserialize)]
struct CognitoJwtClaims {
    sub: String,
    #[serde(default)]
    email: Option<String>,
    #[serde(rename = "custom:user_id", default)]
    user_id: Option<String>,
    #[serde(rename = "custom:role", default)]
    role: Option<String>,
}

#[derive(Debug, Deserialize)]
struct JwkKey {
    kid: String,
    n: String,
    e: String,
    #[allow(dead_code)]
    kty: String,
    alg: String,
    #[allow(dead_code)]
    #[serde(rename = "use")]
    use_: String,
}

#[derive(Debug, Deserialize)]
struct Jwks {
    keys: Vec<JwkKey>,
}

static JWK_SET: OnceCell<Option<Jwks>> = OnceCell::new();

fn get_jwks() -> Option<&'static Jwks> {
    JWK_SET
        .get_or_init(|| {
            let region = std::env::var("COGNITO_REGION").ok()?;
            let user_pool_id = std::env::var("COGNITO_USER_POOL_ID").ok()?;
            let url = format!(
                "https://cognito-idp.{}.amazonaws.com/{}/.well-known/jwks.json",
                region, user_pool_id
            );
            reqwest::blocking::get(&url).ok()?.json::<Jwks>().ok()
        })
        .as_ref()
}

fn verify_cognito_jwt(header: &str) -> Option<Claims> {
    const PREFIX: &str = "Bearer ";
    if !header.starts_with(PREFIX) {
        return None;
    }

    let token = header[PREFIX.len()..].trim();
    if token.is_empty() {
        return None;
    }

    let jwks = get_jwks()?;
    let jwt_header = decode_header(token).ok()?;
    let kid = jwt_header.kid?;
    let jwk = jwks.keys.iter().find(|k| k.kid == kid && k.alg == "RS256")?;
    let decoding_key = DecodingKey::from_rsa_components(&jwk.n, &jwk.e).ok()?;

    let region = std::env::var("COGNITO_REGION").ok()?;
    let user_pool_id = std::env::var("COGNITO_USER_POOL_ID").ok()?;
    let client_id = std::env::var("COGNITO_USER_POOL_CLIENT_ID").ok()?;
    let issuer = format!("https://cognito-idp.{}.amazonaws.com/{}", region, user_pool_id);

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_audience(&[client_id.as_str()]);
    validation.set_issuer(&[issuer.as_str()]);

    let token_data = decode::<CognitoJwtClaims>(token, &decoding_key, &validation).ok()?;
    let claims = token_data.claims;

    let email = claims.email.unwrap_or_default();
    if email.is_empty() {
        return None;
    }

    Some(Claims {
        sub: claims.sub.clone(),
        email,
        role: claims.role.unwrap_or_else(|| "user".to_string()),
        user_id: claims.user_id.unwrap_or_else(|| claims.sub.clone()),
        exp: 9999999999,
    })
}
