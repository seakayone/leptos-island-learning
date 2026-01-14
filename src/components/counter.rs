use leptos::prelude::*;

/// Renders the home page of your application.
#[island]
pub fn Counter() -> impl IntoView {
    // Creates a reactive value to update the button
    let count = RwSignal::new(0);
    let on_click = move |_| *count.write() += 1;

    view! { <button on:click=on_click>"Click Me: " {count}</button> }
}
