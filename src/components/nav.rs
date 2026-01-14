use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn Nav() -> impl IntoView {
    view! {
        <nav style="padding: 10px; background-color: #f0f0f0; margin-bottom: 20px;">
            <ul style="list-style: none; display: flex; gap: 20px; margin: 0; padding: 0;">
                <li><A href="/">"Home"</A></li>
                <li><A href="/counter">"Counter"</A></li>
                <li><A href="/tabs">"Tabs"</A></li>
            </ul>
        </nav>
    }
}
