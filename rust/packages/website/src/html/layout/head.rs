use maud::{html, Markup};

pub struct HeadComponent;

impl HeadComponent {
    pub fn render(title: &str) -> Markup {
        html! {
            head {
                meta charset="utf-8" {}
                meta name="viewport" content="width=device-width, initial-scale=1" {}
                title { (title) }
                link rel="stylesheet" href="/assets/styles.css" {}
                script src="https://cdn.tailwindcss.com" {}
            }
        }
    }
}
