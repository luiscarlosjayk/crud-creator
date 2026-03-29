pub mod list;
pub mod get;
pub mod create;
pub mod update;
pub mod delete;

use axum::{
    routing::{get, post},
    Router,
};

use crate::state::AppState;

pub fn item_routes() -> Router<AppState> {
    Router::new()
        .route("/items", get(list::list_items).post(create::create_item))
        // Specific routes BEFORE parameterized {id} route
        .route("/items/new", get(create::new_item_form))
        .route("/items/{id}", get(get::get_item))
        .route("/items/{id}/edit", get(update::edit_item_form).post(update::update_item))
        .route("/items/{id}/delete", post(delete::delete_item))
}
