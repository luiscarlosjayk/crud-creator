use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use domain::ItemService;
use maud::html;
use tracing::debug;

use crate::{cognito::OrgContext, state::AppState};

pub async fn get_item(
    State(state): State<AppState>,
    org: OrgContext,
    Path(id): Path<u64>,
) -> impl IntoResponse {
    debug!("Getting item {} for organization {}", id, org.organization.id);

    match ItemService::get_by_id(&state.repository, id).await {
        Ok(item) => {
            if item.organization_id != org.organization.id {
                return (StatusCode::FORBIDDEN, "Access denied").into_response();
            }

            let markup = html! {
                div class="p-6 border rounded" {
                    h2 class="text-2xl font-bold mb-4" { (item.name) }
                    p class="mb-2" { "Description: " (item.description) }
                    p class="mb-2" { "Status: " (format!("{:?}", item.status)) }
                    p class="text-sm text-gray-500" { "Created: " (item.created_at) }
                }
            };
            markup.into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "Item not found").into_response(),
    }
}
