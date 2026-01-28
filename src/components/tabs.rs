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
        <div class="tabs-buttons">{buttons}</div>
        {children()}
    }
}

#[island]
pub fn Tab(index: usize, children: Children) -> impl IntoView {
    let selected = expect_context::<ReadSignal<usize>>();
    view! {
        <div
            class="tab-content"
            class:tab-content--hidden=move || selected.get() != index
        >
            {children()}
        </div>
    }
}
