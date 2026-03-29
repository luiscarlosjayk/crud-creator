use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect},
};
use domain::ItemService;
use tracing::debug;

use crate::{cognito::OrgContext, state::AppState};

/// POST /items/{id}/delete — delete an item and redirect to list
pub async fn delete_item(
    State(state): State<AppState>,
    org: OrgContext,
    Path(id): Path<u64>,
) -> impl IntoResponse {
    debug!("Deleting item {} for organization {}", id, org.organization.id);

    match ItemService::get_by_id(&state.repository, id).await {
        Ok(item) => {
            if item.organization_id != org.organization.id {
                return (StatusCode::FORBIDDEN, "Access denied").into_response();
            }

            match ItemService::delete(&state.repository, id).await {
                Ok(_) => Redirect::to("/items").into_response(),
                Err(e) => {
                    debug!("Failed to delete item: {}", e);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Failed to delete item").into_response()
                }
            }
        }
        Err(_) => (StatusCode::NOT_FOUND, "Item not found").into_response(),
    }
}
