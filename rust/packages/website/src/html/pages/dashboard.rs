use maud::html;
use domain::Organization;

pub struct DashboardPage;

impl DashboardPage {
    pub fn render(org: &Organization) -> String {
        html! {
            div {
                h1 class="text-3xl font-bold mb-6" { "Dashboard" }
                p class="text-lg text-gray-700 mb-4" { "Welcome to " (org.name) }

                div class="grid grid-cols-3 gap-4 mb-8" {
                    div class="p-6 bg-white border rounded-lg shadow" {
                        h3 class="font-bold text-gray-900" { "Items" }
                        p class="text-2xl font-bold text-blue-600" { "0" }
                    }
                }

                a href="/items" class="inline-block px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700" {
                    "Manage Items"
                }
            }
        }.into_string()
    }
}
