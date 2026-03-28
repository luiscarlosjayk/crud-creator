use maud::{html, Markup};
use domain::Item;

pub struct ItemFormFields;

impl ItemFormFields {
    pub fn render_create() -> Markup {
        html! {
            div class="space-y-6" {
                div {
                    label for="name" class="block text-sm font-medium text-gray-700" { "Item Name" }
                    input type="text" id="name" name="name" required
                        class="mt-1 block w-full rounded-md border border-gray-300 shadow-sm p-2 focus:border-blue-500 focus:ring-blue-500" {}
                }

                div {
                    label for="description" class="block text-sm font-medium text-gray-700" { "Description" }
                    textarea id="description" name="description" rows="4"
                        class="mt-1 block w-full rounded-md border border-gray-300 shadow-sm p-2 focus:border-blue-500 focus:ring-blue-500" {}
                }

                div {
                    label for="status" class="block text-sm font-medium text-gray-700" { "Status" }
                    select id="status" name="status"
                        class="mt-1 block w-full rounded-md border border-gray-300 shadow-sm p-2 focus:border-blue-500 focus:ring-blue-500" {
                        option value="active" { "Active" }
                        option value="archived" { "Archived" }
                    }
                }
            }
        }
    }

    pub fn render_edit(item: &Item) -> Markup {
        html! {
            div class="space-y-6" {
                div {
                    label for="name" class="block text-sm font-medium text-gray-700" { "Item Name" }
                    input type="text" id="name" name="name" value=(item.name) required
                        class="mt-1 block w-full rounded-md border border-gray-300 shadow-sm p-2 focus:border-blue-500 focus:ring-blue-500" {}
                }

                div {
                    label for="description" class="block text-sm font-medium text-gray-700" { "Description" }
                    textarea id="description" name="description" rows="4"
                        class="mt-1 block w-full rounded-md border border-gray-300 shadow-sm p-2 focus:border-blue-500 focus:ring-blue-500" {
                        (item.description)
                    }
                }

                div {
                    label for="status" class="block text-sm font-medium text-gray-700" { "Status" }
                    select id="status" name="status"
                        class="mt-1 block w-full rounded-md border border-gray-300 shadow-sm p-2 focus:border-blue-500 focus:ring-blue-500" {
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
            }
        }
    }
}
