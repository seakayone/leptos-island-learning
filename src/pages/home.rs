use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <h1>"Welcome to Leptos!"</h1>
        <p>"Use the navigation bar above to explore the different pages."</p>
    }
}
