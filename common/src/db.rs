use aws_config::BehaviorVersion;
use aws_sdk_dynamodb::Client as DynamoDbClient;
use once_cell::sync::OnceCell;

static DB_CLIENT: OnceCell<DynamoDbClient> = OnceCell::new();

/// Get or initialize the DynamoDB client singleton.
pub async fn get_client() -> &'static DynamoDbClient {
    if DB_CLIENT.get().is_none() {
        let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
        let client = DynamoDbClient::new(&config);
        let _ = DB_CLIENT.set(client);
    }
    DB_CLIENT.get().expect("DynamoDB client not initialized")
}

/// Get table name from env var with fallback default.
pub fn get_table_name(env_var: &str, default: &str) -> String {
    std::env::var(env_var).unwrap_or_else(|_| default.to_string())
}
