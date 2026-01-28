use leptos::{either::Either, prelude::*};
use leptos_router::hooks::use_query_map;
use singlestage::Badge;

use crate::domain::repo::{find_all_tags, find_todos_by_search_term};

/// Disables the input and submits its parent form.
fn disable_and_submit_form(input_ref: NodeRef<leptos::html::Input>) {
    use leptos::wasm_bindgen::JsCast;
    use leptos::web_sys::{HtmlFormElement, HtmlInputElement};

    if let Some(input) = input_ref.get() {
        let input: &HtmlInputElement = &input;
        input.set_disabled(true);

        if let Ok(Some(form)) = input.closest("form") {
            if let Some(form) = form.dyn_ref::<HtmlFormElement>() {
                let _ = form.request_submit();
            }
        }
    }
}

#[island]
fn TagBadge(tag_id: i32, tag_name: String) -> impl IntoView {
    let input_ref = NodeRef::<leptos::html::Input>::new();

    view! {
        <Badge on:click=move |_| disable_and_submit_form(input_ref) class="cursor-pointer">
            {tag_name.clone()}
            <span class="font-bold">"×"</span>
            <input type="hidden" name="t" value=tag_id.to_string() node_ref=input_ref />
        </Badge>
    }
}

#[island]
fn TagDropdown(tags: Vec<(i32, String)>) -> impl IntoView {
    use leptos::wasm_bindgen::JsCast;
    use leptos::web_sys::HtmlFormElement;

    let select_ref = NodeRef::<leptos::html::Select>::new();

    let on_change = move |_| {
        if let Some(select) = select_ref.get() {
            let value = select.value();
            if !value.is_empty() {
                // Create a hidden input with the selected tag and submit the form
                if let Ok(Some(form)) = select.closest("form") {
                    if let Some(form) = form.dyn_ref::<HtmlFormElement>() {
                        let document = leptos::prelude::document();
                        if let Ok(input) = document.create_element("input") {
                            let _ = input.set_attribute("type", "hidden");
                            let _ = input.set_attribute("name", "t");
                            let _ = input.set_attribute("value", &value);
                            let _ = form.append_child(&input);
                            let _ = form.request_submit();
                        }
                    }
                }
            }
        }
    };

    view! {
        <select node_ref=select_ref on:change=on_change>
            <option value="">"Add tag..."</option>
            {tags
                .into_iter()
                .map(|(id, name)| {
                    view! { <option value=id.to_string()>{name}</option> }
                })
                .collect_view()}
        </select>
    }
}


#[component]
fn TagFilter(selected_tag_ids: Vec<i32>) -> impl IntoView {
    let tags = Resource::new(|| (), |_| find_all_tags());

    view! {
        <fieldset class="tag-filter">
            <legend>Tags</legend>
            <Suspense fallback=|| ()>
                {
                    let selected = selected_tag_ids.clone();
                    move || {
                        let selected = selected.clone();
                        Suspend::new(async move {
                            let all_tags = tags.await;
                            let (selected_tags, unselected_tags): (Vec<_>, Vec<_>) = all_tags
                                .into_iter()
                                .partition(|tag| selected.contains(&tag.id));
                            let unselected: Vec<(i32, String)> = unselected_tags
                                .into_iter()
                                .map(|tag| (tag.id, tag.tag))
                                .collect();
                            view! {
                                <div class="tag-badges">
                                    {selected_tags
                                        .into_iter()
                                        .map(|tag| {
                                            view! {
                                                <TagBadge tag_id=tag.id tag_name=tag.tag.clone() />
                                            }
                                        })
                                        .collect_view()}
                                </div>
                                <TagDropdown tags=unselected />
                            }
                        })
                    }
                }
            </Suspense>
        </fieldset>
    }
}

#[component]
pub fn HomePage() -> impl IntoView {
    let query_map = use_query_map();

    let q = move || query_map.read().get("q");
    let d = move || query_map.read().get("d");
    let t = move || {
        query_map
            .read()
            .get_all("t")
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| s.parse::<i32>().ok())
            .collect::<Vec<_>>()
    };

    let done_filter = move || match d().as_deref() {
        Some("true") => Some(true),
        Some("false") => Some(false),
        _ => None,
    };

    let data = Resource::new(
        move || (q(), done_filter(), t()),
        |(q, done_filter, tag_ids)| async move {
           find_todos_by_search_term(q.unwrap_or_default(), done_filter, tag_ids).await
        },
    );

    let view = move || {
        Suspend::new(async move {
            let todos= data.await.unwrap();
            if todos.is_empty() {
                Either::Right(view! { <p class="note">"No todos found matching that search."</p> })
            } else {
                    Either::Left(view! {
                        <div>
                            <h1>Results</h1>
                            <table>
                                <thead>
                                    <th>ID</th>
                                    <th>DONE</th>
                                    <th>NAME</th>
                                    <th>TAGS</th>
                                </thead>
                                <tbody>
                                    <For each=move || todos.clone() key=|todo| todo.id let:todo>
                                        <tr>
                                            <td>{todo.id}</td>
                                            <td>{todo.done}</td>
                                            <td>{todo.name}</td>
                                            <td>
                                                {todo
                                                    .tag_ids
                                                    .iter()
                                                    .map(|id| id.to_string())
                                                    .collect::<Vec<_>>()
                                                    .join(",")}
                                            </td>
                                        </tr>
                                    </For>
                                </tbody>
                            </table>
                        </div>
                    })
            }
        })
    };

    view! {
        <section>
            <h1>Search</h1>
            <form method="GET" class="search">
                <input
                    type="search"
                    name="q"
                    value=q
                    // There's no standard HTML way to control cursor position within an input field.
                    // The onfocus is a workaround for autofocus not positioning the cursor on the end of the value
                    // on page load due to island mode. https://stackoverflow.com/questions/17780756/put-cursor-at-end-of-text-inputs-value
                    // onfocus="this.setSelectionRange(this.value.length,this.value.length);"
                    autofocus
                    oninput="this.form.requestSubmit()"
                />
                <fieldset class="done-filter">
                    <legend>Status</legend>
                    <label>
                        <input
                            type="radio"
                            name="d"
                            value=""
                            checked=move || d().is_none() || d().as_deref() == Some("")
                            onchange="this.form.requestSubmit()"
                        />
                        All
                    </label>
                    <label>
                        <input
                            type="radio"
                            name="d"
                            value="true"
                            checked=move || d().as_deref() == Some("true")
                            onchange="this.form.requestSubmit()"
                        />
                        Done
                    </label>
                    <label>
                        <input
                            type="radio"
                            name="d"
                            value="false"
                            checked=move || d().as_deref() == Some("false")
                            onchange="this.form.requestSubmit()"
                        />
                        Not Done
                    </label>
                </fieldset>
                <TagFilter selected_tag_ids=t() />
            </form>
        </section>
        <Suspense fallback=|| view! { <div>"Loading..."</div> }>{view}</Suspense>
    }
}
