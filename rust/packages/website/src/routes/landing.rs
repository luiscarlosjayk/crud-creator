use axum::{
    response::IntoResponse,
    routing::get,
    Router,
};
use maud::html;

pub fn landing_routes() -> Router {
    Router::new()
        .route("/", get(landing_page))
}

async fn landing_page() -> impl IntoResponse {
    let markup = html! {
        html {
            head {
                meta charset="utf-8" {}
                meta name="viewport" content="width=device-width, initial-scale=1" {}
                title { "CRUD Creator" }
                link rel="stylesheet" href="/assets/styles.css" {}
            }
            body {
                div class="container mx-auto py-12" {
                    h1 class="text-4xl font-bold mb-6" { "CRUD Creator Starter Kit" }
                    p class="text-xl mb-4" { "Welcome to the AXUM-based CRUD starter kit" }
                    a href="/health" class="text-blue-500 hover:underline" { "Health Check" }
                }
                script src="/assets/app.js" {}
            }
        }
    };

    markup.into_response()
}
