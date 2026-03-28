use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Form,
};
use domain::{ItemService, ItemStatus};
use maud::html;
use serde::Deserialize;
use tracing::debug;

use crate::{cognito::OrgContext, state::AppState};

#[derive(Debug, Deserialize)]
pub struct UpdateItemForm {
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
}

pub async fn update_item(
    State(state): State<AppState>,
    org: OrgContext,
    Path(id): Path<u64>,
    Form(payload): Form<UpdateItemForm>,
) -> impl IntoResponse {
    debug!("Updating item {} for organization {}", id, org.organization.id);

    match ItemService::get_by_id(&state.repository, id).await {
        Ok(item) => {
            if item.organization_id != org.organization.id {
                return (StatusCode::FORBIDDEN, "Access denied").into_response();
            }

            let status = payload.status.map(|s| match s.as_str() {
                "archived" => ItemStatus::Archived,
                _ => ItemStatus::Active,
            });

            match ItemService::update(&state.repository, id, payload.name, payload.description, status).await {
                Ok(updated) => {
                    let markup = html! {
                        div class="p-6 bg-blue-50 border border-blue-200 rounded" {
                            h3 class="font-bold text-blue-800" { "Item updated" }
                            p { (updated.name) }
                        }
                    };
                    markup.into_response()
                }
                Err(e) => {
                    debug!("Failed to update item: {}", e);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Failed to update item").into_response()
                }
            }
        }
        Err(_) => (StatusCode::NOT_FOUND, "Item not found").into_response(),
    }
}
