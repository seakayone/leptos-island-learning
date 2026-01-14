use leptos::prelude::*;
use leptos_meta::Title;
use crate::components::counter::Counter;

#[component]
pub fn CounterPage() -> impl IntoView {
    view! {
        <Title text="Counter | Leptos" />
        <h1>"Counter Page"</h1>
        <Counter />
    }
}
