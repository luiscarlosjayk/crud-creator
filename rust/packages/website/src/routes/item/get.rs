use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse},
};
use domain::ItemService;
use tracing::debug;

use crate::{
    cognito::OrgContext,
    html::{layout::DashboardLayout, pages::ItemDetailPage},
    state::AppState,
};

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

            let display_name = org.user_claims.display_name().to_string();
            let content = ItemDetailPage::render_markup(&item);
            let page = DashboardLayout::render(
                &format!("{} - Item", item.name),
                content,
                Some(&display_name),
            );
            Html(page.into_string()).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "Item not found").into_response(),
    }
}
