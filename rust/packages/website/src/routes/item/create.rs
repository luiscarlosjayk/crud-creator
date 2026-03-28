use axum::{
    extract::State,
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
pub struct CreateItemForm {
    pub name: String,
    pub description: String,
    pub status: String,
}

pub async fn create_item(
    State(state): State<AppState>,
    org: OrgContext,
    Form(payload): Form<CreateItemForm>,
) -> impl IntoResponse {
    debug!("Creating item for organization {}", org.organization.id);

    let status = match payload.status.as_str() {
        "archived" => ItemStatus::Archived,
        _ => ItemStatus::Active,
    };

    match ItemService::create(
        &state.repository,
        org.organization.id,
        payload.name,
        payload.description,
        status,
    )
    .await
    {
        Ok(item) => {
            let markup = html! {
                div class="p-6 bg-green-50 border border-green-200 rounded" {
                    h3 class="font-bold text-green-800" { "Item created successfully" }
                    p { (item.name) }
                }
            };
            (StatusCode::CREATED, markup).into_response()
        }
        Err(e) => {
            debug!("Failed to create item: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to create item").into_response()
        }
    }
}
