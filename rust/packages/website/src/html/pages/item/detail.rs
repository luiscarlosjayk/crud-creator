use maud::{html, Markup};
use domain::Item;

pub struct ItemDetailPage;

impl ItemDetailPage {
    pub fn render_markup(item: &Item) -> Markup {
        html! {
            div {
                a href="/items" class="text-blue-500 hover:underline mb-4 inline-block" { "Back to Items" }

                div class="bg-white p-8 rounded-lg shadow-lg max-w-2xl" {
                    h1 class="text-3xl font-bold mb-4" { (item.name) }

                    div class="space-y-4 mb-6" {
                        div {
                            label class="block text-sm font-medium text-gray-700" { "Description" }
                            p class="mt-1 text-gray-900" { (item.description) }
                        }

                        div {
                            label class="block text-sm font-medium text-gray-700" { "Status" }
                            p class="mt-1 text-gray-900" { (format!("{:?}", item.status)) }
                        }

                        div {
                            label class="block text-sm font-medium text-gray-700" { "Created" }
                            p class="mt-1 text-gray-600" { (item.created_at) }
                        }

                        div {
                            label class="block text-sm font-medium text-gray-700" { "Updated" }
                            p class="mt-1 text-gray-600" { (item.updated_at) }
                        }
                    }

                    div class="space-x-4" {
                        a href={"/items/" (item.id) "/edit"} class="inline-block px-6 py-2 bg-blue-600 text-white rounded hover:bg-blue-700" {
                            "Edit"
                        }
                        form method="post" action={"/items/" (item.id) "/delete"} style="display:inline;" {
                            button type="submit" class="px-6 py-2 bg-red-600 text-white rounded hover:bg-red-700" onclick="return confirm('Are you sure?')" {
                                "Delete"
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn render(item: &Item) -> String {
        Self::render_markup(item).into_string()
    }
}
