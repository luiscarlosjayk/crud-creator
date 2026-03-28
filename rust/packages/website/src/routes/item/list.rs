use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
};
use domain::ItemService;
use maud::html;
use tracing::debug;

use crate::{cognito::OrgContext, state::AppState};

pub async fn list_items(
    State(state): State<AppState>,
    org: OrgContext,
) -> impl IntoResponse {
    debug!("Listing items for organization {}", org.organization.id);

    match ItemService::list_by_org(&state.repository, org.organization.id).await {
        Ok(items) => {
            let markup = html! {
                div class="space-y-4" {
                    h2 class="text-2xl font-bold" { "Items" }
                    @if items.is_empty() {
                        p { "No items found." }
                    } @else {
                        ul class="space-y-2" {
                            @for item in items {
                                li class="p-4 border rounded" {
                                    h3 class="font-bold" { (item.name) }
                                    p { (item.description) }
                                }
                            }
                        }
                    }
                }
            };
            markup.into_response()
        }
        Err(e) => {
            debug!("Failed to list items: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to list items").into_response()
        }
    }
}
