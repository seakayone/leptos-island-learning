use leptos::prelude::*;
use crate::components::counter::Counter;

#[component]
pub fn CounterPage() -> impl IntoView {
    view! {
        <h1>"Counter Page"</h1>
        <Counter />
    }
}
