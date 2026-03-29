use maud::{html, Markup};

pub struct DashboardLayout;

impl DashboardLayout {
    pub fn render(title: &str, content: Markup, user_email: Option<&str>) -> Markup {
        html! {
            html {
                head {
                    meta charset="utf-8" {}
                    meta name="viewport" content="width=device-width, initial-scale=1" {}
                    title { (title) }
                    link rel="stylesheet" href="/assets/styles.css" {}
                    script src="https://cdn.tailwindcss.com" {}
                }
                body {
                    div class="flex h-screen" {
                        // Sidebar
                        aside class="w-64 bg-gray-900 text-white p-4 flex flex-col" {
                            h2 class="text-xl font-bold mb-6" { "CRUD App" }
                            nav class="space-y-2 flex-1" {
                                a href="/" class="block p-2 rounded hover:bg-gray-800" { "Dashboard" }
                                a href="/items" class="block p-2 rounded hover:bg-gray-800" { "Items" }
                            }
                            // User info + logout at the bottom
                            div class="border-t border-gray-700 pt-4 mt-4" {
                                @if let Some(email) = user_email {
                                    p class="text-sm text-slate-400 mb-2 truncate" { (email) }
                                }
                                a href="/auth/logout" class="block p-2 rounded hover:bg-gray-800 text-sm" { "Sign Out" }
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
