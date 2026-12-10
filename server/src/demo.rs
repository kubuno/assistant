//! Demo mode (`KUBUNO_DEMO_MODE=1`, set by the core on a public demo instance).
//!
//! In the demo no prompt may leave for a third party: the provider settings
//! cannot be changed (403 `DEMO_DISABLED`), no remote provider is ever built
//! (see `AppState::instance`) and the local engine address comes from the
//! deploy configuration only (see `services::registry`).

use axum::{
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use crate::state::AppState;

/// Message shown by every refusal.
pub const DEMO_DISABLED_MESSAGE: &str = "Disabled in the demo";

/// `true` when the demo forbids `method path` (path as the module routes it).
pub fn is_blocked(method: &Method, path: &str) -> bool {
    let p = path
        .strip_prefix("/api/v1/assistant")
        .or_else(|| path.strip_prefix("/assistant").filter(|r| r.starts_with('/')))
        .unwrap_or(path);
    let read = matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS);
    !read && (p == "/settings/providers" || p.starts_with("/settings/providers/"))
}

/// Layer refusing the requests of [`is_blocked`] when the demo is on.
pub async fn demo_guard(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if state.settings.demo_mode && is_blocked(req.method(), req.uri().path()) {
        tracing::info!(method = %req.method(), path = %req.uri().path(), "Demo mode: request refused");
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "DEMO_DISABLED", "message": DEMO_DISABLED_MESSAGE, "demo": true })),
        )
            .into_response();
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_writes_are_refused() {
        assert!(is_blocked(&Method::PATCH, "/settings/providers/openai"));
        assert!(is_blocked(&Method::PATCH, "/api/v1/assistant/settings/providers/ollama"));
        assert!(is_blocked(&Method::PUT, "/settings/providers"));
    }

    #[test]
    fn everyday_use_stays_open() {
        assert!(!is_blocked(&Method::GET, "/settings/providers"));
        assert!(!is_blocked(&Method::GET, "/settings/info"));
        assert!(!is_blocked(&Method::POST, "/conversations/abc/chat"));
        assert!(!is_blocked(&Method::POST, "/tools/call"));
    }
}
