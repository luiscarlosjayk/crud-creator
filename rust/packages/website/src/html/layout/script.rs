use maud::{html, Markup};

pub struct ScriptComponent;

impl ScriptComponent {
    pub fn render() -> Markup {
        html! {
            script src="/assets/app.js" {}
            script defer src="https://cdn.jsdelivr.net/npm/alpinejs@3.x.x/dist/cdn.min.js" {}
        }
    }
}
