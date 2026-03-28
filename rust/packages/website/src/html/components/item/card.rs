use maud::{html, Markup};
use domain::Item;

pub struct ItemCard;

impl ItemCard {
    pub fn render(item: &Item) -> Markup {
        html! {
            div class="p-6 bg-white border rounded-lg shadow hover:shadow-lg transition cursor-pointer" {
                h3 class="text-xl font-bold text-gray-900" { (item.name) }
                p class="text-gray-600 mt-2" { (item.description) }
                p class="text-sm text-gray-500 mt-4" {
                    "Status: "
                    span class={
                        @match item.status {
                            domain::ItemStatus::Active => "px-2 py-1 bg-green-100 text-green-800 rounded text-xs font-medium",
                            domain::ItemStatus::Archived => "px-2 py-1 bg-gray-100 text-gray-800 rounded text-xs font-medium",
                        }
                    } { (format!("{:?}", item.status)) }
                }
            }
        }
    }
}
