# SKILL: Axum API Handler Pattern

## Domain
GIDO Web API - Handler Development

## When to Use
Creating new API endpoints, RESTful handlers, web service routes

## Pattern

### 1. Handler Structure

```rust
use axum::{Json, Extension};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Request {
    pub message: String,
}

pub async fn handler(
    Json(req): Json<Request>,
    // Extension(state): Extension<AppState>,
) -> Result<Json<Response>, ApiError>
{
    // Handler logic
    Ok(Json(Response { result }))
}
```

### 2. Route Registration

```rust
// In src/commands/web/mod.rs
.route("/api/endpoint", axum::routing::post(handler))
```

### 3. Error Handling

```rust
// Use ApiError for consistent responses
pub enum ApiError {
    BadRequest(String),
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
```

## Files Using This Pattern
- `src/commands/web/handlers/analysis/*.rs` (6 files)
- `src/commands/web/handlers/amen.rs` (2 occurrences)
- `src/commands/web/handlers/assistant.rs` (6 occurrences)
- `src/commands/web/handlers/autofix.rs` (8 occurrences)

## Confidence
92% (132 occurrences across codebase)

## Validation
- All handlers use `pub async fn`
- Consistent Json/Extension parameter usage
- ApiError for error responses
