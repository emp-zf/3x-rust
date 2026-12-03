use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};

/// Session-based authentication middleware.
/// Checks for a valid session cookie; returns 401 if not authenticated.
pub async fn require_auth(req: Request, next: Next) -> Result<Response, StatusCode> {
    // TODO: Implement session validation via tower-sessions
    // For now, allow all requests (scaffolding)
    Ok(next.run(req).await)
}

/// API token authentication middleware.
/// Validates Bearer token against api_tokens table.
pub async fn require_api_token(req: Request, next: Next) -> Result<Response, StatusCode> {
    let headers = req.headers();

    if let Some(auth_header) = headers.get("Authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if auth_str.starts_with("Bearer ") {
                let _token = &auth_str[7..];
                // TODO: Validate token against DB
                return Ok(next.run(req).await);
            }
        }
    }

    Err(StatusCode::UNAUTHORIZED)
}
