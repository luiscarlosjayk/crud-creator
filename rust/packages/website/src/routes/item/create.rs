use axum::{
    extract::State,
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
pub struct CreateItemForm {
    pub name: String,
    pub description: String,
    pub status: String,
}

/// GET /items/new — render the create form
pub async fn new_item_form(org: OrgContext) -> impl IntoResponse {
    let display_name = org.user_claims.display_name().to_string();
    let content = ItemFormPage::render_create_markup();
    let page = DashboardLayout::render("New Item", content, Some(&display_name));
    Html(page.into_string())
}

/// POST /items — handle form submission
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
        Ok(_item) => Redirect::to("/items").into_response(),
        Err(e) => {
            debug!("Failed to create item: {}", e);
            let display_name = org.user_claims.display_name().to_string();
            let content = ItemFormPage::render_create_markup();
            let page = DashboardLayout::render("New Item - Error", content, Some(&display_name));
            Html(page.into_string()).into_response()
        }
    }
}
