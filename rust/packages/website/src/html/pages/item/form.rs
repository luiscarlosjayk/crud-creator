use maud::{html, Markup};
use domain::Item;

pub struct ItemFormPage;

impl ItemFormPage {
    pub fn render_create_markup() -> Markup {
        html! {
            div {
                a href="/items" class="text-blue-500 hover:underline mb-4 inline-block" { "← Back to Items" }

                div class="bg-white p-8 rounded-lg shadow-lg max-w-2xl" {
                    h1 class="text-3xl font-bold mb-6" { "Create New Item" }

                    form method="post" action="/items" class="space-y-6" {
                        div {
                            label for="name" class="block text-sm font-medium text-gray-700" { "Name" }
                            input type="text" id="name" name="name" required class="mt-1 block w-full rounded-md border-gray-300 shadow-sm p-2 border" {}
                        }

                        div {
                            label for="description" class="block text-sm font-medium text-gray-700" { "Description" }
                            textarea id="description" name="description" rows="4" class="mt-1 block w-full rounded-md border-gray-300 shadow-sm p-2 border" {}
                        }

                        div {
                            label for="status" class="block text-sm font-medium text-gray-700" { "Status" }
                            select id="status" name="status" class="mt-1 block w-full rounded-md border-gray-300 shadow-sm p-2 border" {
                                option value="active" { "Active" }
                                option value="archived" { "Archived" }
                            }
                        }

                        button type="submit" class="px-6 py-2 bg-green-600 text-white rounded hover:bg-green-700" { "Create" }
                    }
                }
            }
        }
    }

    pub fn render_create() -> String {
        Self::render_create_markup().into_string()
    }

    pub fn render_edit_markup(item: &Item) -> Markup {
        html! {
            div {
                a href="/items" class="text-blue-500 hover:underline mb-4 inline-block" { "← Back to Items" }

                div class="bg-white p-8 rounded-lg shadow-lg max-w-2xl" {
                    h1 class="text-3xl font-bold mb-6" { "Edit Item" }

                    form method="post" action={"/items/" (item.id) "/edit"} class="space-y-6" {
                        div {
                            label for="name" class="block text-sm font-medium text-gray-700" { "Name" }
                            input type="text" id="name" name="name" value=(item.name) required class="mt-1 block w-full rounded-md border-gray-300 shadow-sm p-2 border" {}
                        }

                        div {
                            label for="description" class="block text-sm font-medium text-gray-700" { "Description" }
                            textarea id="description" name="description" rows="4" class="mt-1 block w-full rounded-md border-gray-300 shadow-sm p-2 border" {
                                (item.description)
                            }
                        }

                        div {
                            label for="status" class="block text-sm font-medium text-gray-700" { "Status" }
                            select id="status" name="status" class="mt-1 block w-full rounded-md border-gray-300 shadow-sm p-2 border" {
                                @match item.status {
                                    domain::ItemStatus::Active => {
                                        option value="active" selected { "Active" }
                                        option value="archived" { "Archived" }
                                    }
                                    domain::ItemStatus::Archived => {
                                        option value="active" { "Active" }
                                        option value="archived" selected { "Archived" }
                                    }
                                }
                            }
                        }

                        button type="submit" class="px-6 py-2 bg-blue-600 text-white rounded hover:bg-blue-700" { "Update" }
                    }
                }
            }
        }
    }

    pub fn render_edit(item: &Item) -> String {
        Self::render_edit_markup(item).into_string()
    }
}
