pub mod agent;
pub mod connectors;
pub mod gateway;
pub mod registry;

use axum::Router;

#[derive(Clone, Default)]
pub struct AiState {
    pub gateway: gateway::LlmGateway,
    pub agent: agent::SovereignAgentState,
    pub registry: registry::McpRegistry,
}

pub fn router(state: AiState) -> Router {
    Router::new()
        .merge(gateway::router(state.gateway.clone()))
        .merge(agent::router(state))
}
