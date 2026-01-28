use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

#[component]
pub fn TestPage() -> impl IntoView {
    let f = use_query_map();

    let f = move || f.read().get("f");

    view! {
        <div>Hello Filter</div>
        "Term (f): "
        <section>
            <form method="GET" class="search">
                <input
                    type="search"
                    name="f"
                    value=f
                    autofocus
                    oninput="this.form.requestSubmit()"
                />
                <input type="submit" />
            </form>
        </section>
    }
}
