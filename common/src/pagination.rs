use aws_sdk_dynamodb::types::AttributeValue;
use base64::Engine;
use serde::Serialize;
use std::collections::HashMap;

pub struct PaginationParams {
    pub limit: i32,
    pub cursor: Option<HashMap<String, AttributeValue>>,
}

impl PaginationParams {
    pub fn from_query_string(query: &str) -> Self {
        let limit = parse_query_param(query, "limit")
            .and_then(|l| l.parse::<i32>().ok())
            .unwrap_or(20);
        let cursor = parse_query_param(query, "cursor").and_then(|c| decode_cursor(&c));
        Self { limit, cursor }
    }
}

#[derive(Serialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl<T> PaginatedResponse<T> {
    pub fn new(items: Vec<T>, last_evaluated_key: Option<HashMap<String, AttributeValue>>) -> Self {
        let count = items.len();
        let next_cursor = last_evaluated_key.as_ref().map(encode_cursor);
        let has_more = last_evaluated_key.is_some();
        Self { items, count, next_cursor, has_more }
    }
}

fn encode_cursor(key: &HashMap<String, AttributeValue>) -> String {
    let mut map = serde_json::Map::new();
    for (k, v) in key {
        match v {
            AttributeValue::S(s) => { map.insert(k.clone(), serde_json::json!({ "S": s })); }
            AttributeValue::N(n) => { map.insert(k.clone(), serde_json::json!({ "N": n })); }
            AttributeValue::B(b) => {
                let encoded = base64::engine::general_purpose::STANDARD.encode(b);
                map.insert(k.clone(), serde_json::json!({ "B": encoded }));
            }
            _ => {}
        }
    }
    let json = serde_json::to_string(&map).unwrap_or_default();
    base64::engine::general_purpose::STANDARD.encode(json.as_bytes())
}

fn decode_cursor(cursor: &str) -> Option<HashMap<String, AttributeValue>> {
    let decoded = base64::engine::general_purpose::STANDARD.decode(cursor).ok()?;
    let json_str = String::from_utf8(decoded).ok()?;
    let map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&json_str).ok()?;

    let mut result = HashMap::new();
    for (k, v) in map {
        if let Some(obj) = v.as_object() {
            if let Some(s) = obj.get("S").and_then(|v| v.as_str()) {
                result.insert(k, AttributeValue::S(s.to_string()));
            } else if let Some(n) = obj.get("N").and_then(|v| v.as_str()) {
                result.insert(k, AttributeValue::N(n.to_string()));
            } else if let Some(b) = obj.get("B").and_then(|v| v.as_str()) {
                if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(b) {
                    result.insert(k, AttributeValue::B(decoded.into()));
                }
            }
        }
    }
    Some(result)
}

fn parse_query_param(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let mut parts = pair.splitn(2, '=');
        let k = parts.next()?;
        let v = parts.next()?;
        if k == key { Some(v.to_string()) } else { None }
    })
}
