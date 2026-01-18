# rust-microservice-template

This is my personal Rust microservices boilerplate, extracted from production patterns I developed for Go Long (a motorcycle rental platform in the Philippines).

## What's Inside

After building multiple services for Go Long, I realized I kept copying the same patterns:

- **Dual-mode auth** - Dev tokens for local testing (`Bearer dev:email@test.com:admin`), real Cognito JWT verification in prod
- **DynamoDB singleton** - OnceCell pattern so you're not creating clients on every request
- **Cursor pagination** - Base64-encoded DynamoDB LastEvaluatedKey, works out of the box
- **CORS helpers** - Because every Lambda needs these
- **Manual routing** - Lighter than Axum/Actix for Lambda, pattern matching on path/method

## Structure

```
rust-microservice-template/
├── Cargo.toml              # Workspace root
├── common/                 # Shared utilities
│   └── src/
│       ├── auth.rs         # Dual-mode JWT (dev/Cognito)
│       ├── db.rs           # DynamoDB client singleton
│       ├── cors.rs         # CORS helpers
│       ├── health.rs       # Health endpoint
│       └── pagination.rs   # Cursor pagination
└── services/
    └── example/            # Example CRUD service
        └── src/
            ├── main.rs
            ├── handlers/
            └── models/
```

## Quick Start

```bash
# Check it compiles
cargo check

# Run tests
cargo test

# Build for Lambda (requires cargo-lambda)
cargo lambda build --release
```

## Auth Modes

### Dev Mode (default)

Send requests with dev tokens:

```bash
curl -H "Authorization: Bearer dev:matt@example.com:user" \
  http://localhost:9000/items
```

Format: `Bearer dev:<email>:<role>`

### Cognito Mode

Set environment variables:

```bash
AUTH_MODE=cognito
COGNITO_REGION=ap-southeast-1
COGNITO_USER_POOL_ID=your-pool-id
COGNITO_USER_POOL_CLIENT_ID=your-client-id
```

Then send real JWTs from Cognito.

## Adding a New Service

1. Create `services/your-service/`
2. Add to workspace members in root `Cargo.toml`
3. Copy the example service structure
4. Implement your handlers

## Why These Patterns

| Pattern | Why |
|---------|-----|
| OnceCell for clients | Cold starts matter in Lambda. Initialize once, reuse forever |
| Manual routing | Axum is great but adds weight. Pattern matching is explicit and fast |
| Dual-mode auth | I got tired of generating test tokens. Dev mode just works |
| Cursor pagination | Offset pagination doesn't work with DynamoDB. Cursors do |

## Dependencies

- `lambda_http` - AWS Lambda runtime
- `aws-sdk-dynamodb` - DynamoDB client
- `jsonwebtoken` - JWT verification
- `serde` / `serde_json` - Serialization
- `once_cell` - Lazy statics

---

Extracted from [Go Long](https://github.com/matthewenarle/go-long) - a motorcycle rental platform I'm building.
