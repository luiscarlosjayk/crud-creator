use maud::{html, Markup};

pub struct NavMenu;

impl NavMenu {
    pub fn render(user_email: Option<&str>) -> Markup {
        html! {
            nav class="bg-gray-900 text-white shadow-lg" {
                div class="container mx-auto px-4 py-4 flex justify-between items-center" {
                    a href="/" class="text-2xl font-bold" { "CRUD App" }
                    ul class="flex items-center space-x-6" {
                        li {
                            a href="/" class="hover:text-blue-400" { "Home" }
                        }
                        li {
                            a href="/items" class="hover:text-blue-400" { "Items" }
                        }
                        @if let Some(email) = user_email {
                            li class="text-sm text-slate-400" {
                                (email)
                            }
                        }
                        li {
                            a href="/auth/logout" class="hover:text-blue-400" { "Logout" }
                        }
                    }
                }
            }
        }
    }
}
