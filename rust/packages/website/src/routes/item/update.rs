use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect},
    Form,
};
use domain::{ItemService, ItemStatus};
use serde::Deserialize;
use tracing::debug;

use crate::{
    cognito::OrgContext,
    html::{layout::DashboardLayout, pages::ItemFormPage},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct UpdateItemForm {
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
}

/// GET /items/{id}/edit — render the edit form
pub async fn edit_item_form(
    State(state): State<AppState>,
    org: OrgContext,
    Path(id): Path<u64>,
) -> impl IntoResponse {
    match ItemService::get_by_id(&state.repository, id).await {
        Ok(item) => {
            if item.organization_id != org.organization.id {
                return (StatusCode::FORBIDDEN, "Access denied").into_response();
            }

            let display_name = org.user_claims.display_name().to_string();
            let content = ItemFormPage::render_edit_markup(&item);
            let page = DashboardLayout::render(
                &format!("Edit {}", item.name),
                content,
                Some(&display_name),
            );
            Html(page.into_string()).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "Item not found").into_response(),
    }
}

/// POST /items/{id}/edit — handle edit form submission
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
                Ok(_updated) => Redirect::to(&format!("/items/{}", id)).into_response(),
                Err(e) => {
                    debug!("Failed to update item: {}", e);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Failed to update item").into_response()
                }
            }
        }
        Err(_) => (StatusCode::NOT_FOUND, "Item not found").into_response(),
    }
}
