use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{
    handlers::{agents, conversations, delta, folders, messages, models, settings, tools},
    state::AppState,
};

pub fn build(state: AppState) -> Router {
    let api = Router::new()
        // Models
        .route("/models", get(models::list_models))
        // Provider settings
        .route("/settings/providers",           get(settings::list_providers))
        .route("/settings/providers/:provider", axum::routing::patch(settings::update_provider))
        // Agents
        .route("/agents",     get(agents::list_agents).post(agents::create_agent))
        .route("/agents/:id", get(agents::get_agent).patch(agents::update_agent).delete(agents::delete_agent))
        // Dossiers (organisation des conversations)
        .route("/folders",     get(folders::list_folders).post(folders::create_folder))
        .route("/folders/:id", axum::routing::patch(folders::update_folder).delete(folders::delete_folder))
        // Sync deltas (local-first) - MUST precede the /:id catch-alls.
        .route("/conversations/delta", get(delta::conversations_delta))
        .route("/folders/delta",       get(delta::folders_delta))
        .route("/agents/delta",        get(delta::agents_delta))
        // Conversations
        .route("/conversations",     get(conversations::list_conversations).post(conversations::create_conversation))
        .route("/conversations/:id", get(conversations::get_conversation).patch(conversations::update_conversation).delete(conversations::delete_conversation))
        .route("/conversations/:id/messages", get(conversations::list_messages))
        // Send message → SSE stream
        .route("/conversations/:id/chat", post(messages::send_message))
        // Retour 👍/👎 sur un message
        .route("/conversations/:id/messages/:mid/feedback", axum::routing::patch(messages::set_feedback))
        // Suppression d'un message
        .route("/conversations/:id/messages/:mid", axum::routing::delete(messages::delete_message))
        // Execute a single tool (after user confirmation of a `confirm` tool)
        .route("/tools/call", post(tools::call_tool))
        // Module info for the web UI (demo flag).
        .route("/settings/info", get(|axum::extract::State(s): axum::extract::State<AppState>| async move {
            axum::Json(serde_json::json!({ "module": "assistant", "demo": s.settings.demo_mode }))
        }))
        .with_state(state.clone())
        .layer(axum::middleware::from_fn_with_state(state.clone(), crate::demo::demo_guard));

    let health = Router::new()
        .route("/health", get(health_handler))
        .with_state(state);

    Router::new()
        .merge(health)
        .nest("/", api)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}

async fn health_handler() -> axum::http::StatusCode {
    axum::http::StatusCode::OK
}
