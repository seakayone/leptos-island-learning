use leptos::prelude::*;

#[island]
pub fn Tabs(labels: Vec<String>, children: Children) -> impl IntoView {
    let (selected, set_selected) = signal(0);
    provide_context(selected);
    let buttons = labels
        .into_iter()
        .enumerate()
        .map(|(index,label)| view! { <button on:click=move |_| set_selected.set(index)>{label}</button> })
        .collect_view();
    view! {
        <div style="display: flex; width: 100%; justify-content: space-between;">{buttons}</div>
        {children()}
    }
}

#[island]
pub fn Tab(index: usize, children: Children) -> impl IntoView {
    let selected = expect_context::<ReadSignal<usize>>();
    view! {
        <div
            style:background-color="lightgreen"
            style:padding="10px"
            style:display=move || if selected.get() == index { "block" } else { "none" }
        >
            {children()}
        </div>
    }
}
