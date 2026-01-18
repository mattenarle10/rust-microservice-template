use aws_sdk_dynamodb::types::AttributeValue;
use lambda_http::http::StatusCode;
use lambda_http::{Body, Error, Request, Response};
use serde_dynamo::{from_items, to_item};

use common::db::{get_client, get_table_name};
use common::pagination::{PaginatedResponse, PaginationParams};

use crate::models::{CreateItemRequest, Item};

pub async fn list_items(request: Request) -> Result<Response<Body>, Error> {
    let client = get_client().await;
    let table_name = get_table_name("ITEMS_TABLE_NAME", "items");
    let query = request.uri().query().unwrap_or("");
    let params = PaginationParams::from_query_string(query);

    let mut scan = client
        .scan()
        .table_name(&table_name)
        .limit(params.limit);

    if let Some(cursor) = params.cursor {
        scan = scan.set_exclusive_start_key(Some(cursor));
    }

    let result = scan.send().await.map_err(|e| {
        eprintln!("DynamoDB error: {:?}", e);
        Error::from("database error")
    })?;

    let items: Vec<Item> = from_items(result.items().to_vec()).unwrap_or_default();

    let response = PaginatedResponse::new(items, result.last_evaluated_key().cloned());
    let body = serde_json::to_string(&response)?;

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(Body::Text(body))
        .map_err(|e| Error::from(e))
}

pub async fn get_item(item_id: &str) -> Result<Response<Body>, Error> {
    let client = get_client().await;
    let table_name = get_table_name("ITEMS_TABLE_NAME", "items");

    let result = client
        .get_item()
        .table_name(&table_name)
        .key("item_id", AttributeValue::S(item_id.to_string()))
        .send()
        .await
        .map_err(|e| {
            eprintln!("DynamoDB error: {:?}", e);
            Error::from("database error")
        })?;

    match result.item() {
        Some(item) => {
            let item: Item = serde_dynamo::from_item(item.clone())?;
            let body = serde_json::to_string(&item)?;
            Response::builder()
                .status(StatusCode::OK)
                .header("Content-Type", "application/json")
                .body(Body::Text(body))
                .map_err(|e| Error::from(e))
        }
        None => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::Text("item not found".to_string()))
            .map_err(|e| Error::from(e)),
    }
}

pub async fn create_item(request: Request) -> Result<Response<Body>, Error> {
    let body = match request.body() {
        Body::Text(text) => text.clone(),
        Body::Binary(bytes) => String::from_utf8_lossy(bytes).to_string(),
        Body::Empty => {
            return Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .body(Body::Text("missing request body".to_string()))
                .map_err(|e| Error::from(e));
        }
    };

    let create_request: CreateItemRequest = serde_json::from_str(&body).map_err(|e| {
        eprintln!("JSON parse error: {:?}", e);
        Error::from("invalid json")
    })?;

    let item = Item::new(create_request.name, create_request.description);

    let client = get_client().await;
    let table_name = get_table_name("ITEMS_TABLE_NAME", "items");

    let dynamo_item = to_item(&item)?;

    client
        .put_item()
        .table_name(&table_name)
        .set_item(Some(dynamo_item))
        .send()
        .await
        .map_err(|e| {
            eprintln!("DynamoDB error: {:?}", e);
            Error::from("database error")
        })?;

    let body = serde_json::to_string(&item)?;
    Response::builder()
        .status(StatusCode::CREATED)
        .header("Content-Type", "application/json")
        .body(Body::Text(body))
        .map_err(|e| Error::from(e))
}
