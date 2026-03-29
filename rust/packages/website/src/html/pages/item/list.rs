use maud::{html, Markup};
use domain::Item;

pub struct ItemListPage;

impl ItemListPage {
    pub fn render_markup(items: &[Item]) -> Markup {
        html! {
            div {
                h1 class="text-3xl font-bold mb-6" { "Items" }

                a href="/items/new" class="inline-block px-4 py-2 mb-6 bg-green-600 text-white rounded hover:bg-green-700" {
                    "Add New Item"
                }

                @if items.is_empty() {
                    p class="text-gray-500" { "No items found." }
                } @else {
                    div class="space-y-4" {
                        @for item in items {
                            div class="p-6 bg-white border rounded-lg shadow hover:shadow-lg transition" {
                                div class="flex justify-between items-start" {
                                    div {
                                        h3 class="text-xl font-bold text-gray-900" { (item.name) }
                                        p class="text-gray-600 mt-2" { (item.description) }
                                        p class="text-sm text-gray-500 mt-2" { "Status: " (format!("{:?}", item.status)) }
                                    }
                                    div class="space-x-2" {
                                        a href={"/items/" (item.id)} class="px-3 py-1 bg-blue-500 text-white text-sm rounded hover:bg-blue-600" {
                                            "View"
                                        }
                                        a href={"/items/" (item.id) "/edit"} class="px-3 py-1 bg-yellow-500 text-white text-sm rounded hover:bg-yellow-600" {
                                            "Edit"
                                        }
                                        form method="post" action={"/items/" (item.id) "/delete"} style="display:inline;" {
                                            button type="submit" class="px-3 py-1 bg-red-500 text-white text-sm rounded hover:bg-red-600" onclick="return confirm('Are you sure?')" {
                                                "Delete"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn render(items: &[Item]) -> String {
        Self::render_markup(items).into_string()
    }
}
