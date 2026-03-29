use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
};
use domain::ItemService;
use tracing::debug;

use crate::{
    cognito::OrgContext,
    html::{layout::DashboardLayout, pages::ItemListPage},
    state::AppState,
};

pub async fn list_items(
    State(state): State<AppState>,
    org: OrgContext,
) -> impl IntoResponse {
    debug!("Listing items for organization {}", org.organization.id);

    match ItemService::list_by_org(&state.repository, org.organization.id).await {
        Ok(items) => {
            let display_name = org.user_claims.display_name().to_string();
            let content = ItemListPage::render_markup(&items);
            let page = DashboardLayout::render("Items", content, Some(&display_name));
            Html(page.into_string()).into_response()
        }
        Err(e) => {
            debug!("Failed to list items: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to list items").into_response()
        }
    }
}
