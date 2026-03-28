pub mod list;
pub mod get;
pub mod create;
pub mod update;
pub mod delete;

use axum::{
    routing::get,
    Router,
};

use crate::state::AppState;

pub fn item_routes() -> Router<AppState> {
    Router::new()
        .route("/items", get(list::list_items).post(create::create_item))
        .route("/items/{id}", get(get::get_item).put(update::update_item).delete(delete::delete_item))
}
