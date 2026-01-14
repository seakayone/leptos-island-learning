use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <Title text="Home | Leptos" />
        <h1>"Welcome to Leptos!"</h1>
        <p>"Use the navigation bar above to explore the different pages."</p>
    }
}
