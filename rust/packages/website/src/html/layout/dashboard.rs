use maud::{html, Markup};

pub struct DashboardLayout;

impl DashboardLayout {
    pub fn render(title: &str, content: Markup) -> Markup {
        html! {
            html {
                head {
                    meta charset="utf-8" {}
                    meta name="viewport" content="width=device-width, initial-scale=1" {}
                    title { (title) }
                    link rel="stylesheet" href="/assets/styles.css" {}
                }
                body {
                    div class="flex h-screen" {
                        // Sidebar
                        aside class="w-64 bg-gray-900 text-white p-4" {
                            h2 class="text-xl font-bold mb-6" { "CRUD App" }
                            nav class="space-y-2" {
                                a href="/" class="block p-2 rounded hover:bg-gray-800" { "Dashboard" }
                                a href="/items" class="block p-2 rounded hover:bg-gray-800" { "Items" }
                                a href="/auth/logout" class="block p-2 rounded hover:bg-gray-800" { "Logout" }
                            }
                        }
                        // Main content
                        main class="flex-1 overflow-auto" {
                            div class="p-8" {
                                (content)
                            }
                        }
                    }
                    script src="/assets/app.js" {}
                    script defer src="https://cdn.jsdelivr.net/npm/alpinejs@3.x.x/dist/cdn.min.js" {}
                }
            }
        }
    }
}
