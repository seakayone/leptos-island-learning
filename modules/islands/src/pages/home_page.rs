use leptos::{either::Either, prelude::*};
use leptos_router::hooks::use_query_map;
use singlestage::Badge;

use domain::{find_all_tags, find_todos_by_search_term};

/// Submits the parent form of the given input.
fn submit_form(input_ref: NodeRef<leptos::html::Input>) {
    use leptos::wasm_bindgen::JsCast;
    use leptos::web_sys::HtmlFormElement;

    if let Some(input) = input_ref.get() {
        if let Ok(Some(form)) = input.closest("form") {
            if let Some(form) = form.dyn_ref::<HtmlFormElement>() {
                let _ = form.request_submit();
            }
        }
    }
}

/// Disables the input and submits its parent form.
fn disable_and_submit_form(input_ref: NodeRef<leptos::html::Input>) {
    if let Some(input) = input_ref.get() {
        input.set_disabled(true);
    }
    submit_form(input_ref);
}

#[island]
fn TagBadge(tag_id: i32, tag_name: String) -> impl IntoView {
    let input_ref = NodeRef::<leptos::html::Input>::new();

    view! {
        <Badge
            variant="outline"
            on:click=move |_| disable_and_submit_form(input_ref)
            class="cursor-pointer"
        >
            {tag_name.clone()}
            <span class="font-bold">"×"</span>
            <input type="hidden" name="t" value=tag_id.to_string() node_ref=input_ref />
        </Badge>
    }
}

#[island]
fn TagDropdown(tags: Vec<(i32, String)>) -> impl IntoView {
    let input_ref = NodeRef::<leptos::html::Input>::new();

    let on_change = move |ev: leptos::ev::Event| {
        let value = event_target_value(&ev);
        if !value.is_empty() {
            if let Some(input) = input_ref.get() {
                input.set_value(&value);
            }
            submit_form(input_ref);
        }
    };

    view! {
        <select on:change=on_change class="py-1 px-2 border">
            <option value="">"Add tag..."</option>
            {tags
                .into_iter()
                .map(|(id, name)| {
                    view! { <option value=id.to_string()>{name}</option> }
                })
                .collect_view()}
        </select>
        <input type="hidden" name="t" node_ref=input_ref />
    }
}

#[component]
fn TagFilter(selected_tag_ids: Vec<i32>) -> impl IntoView {
    let tags = Resource::new(|| (), |_| find_all_tags());

    view! {
        <fieldset class="border p-4 flex flex-wrap items-center gap-2">
            <legend class="px-2 font-bold">Tags</legend>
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
                                <div class="flex flex-wrap gap-2">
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

    let tags = Resource::new(|| (), |_| find_all_tags());

    let view = move || {
        Suspend::new(async move {
            let todos = data.await.unwrap();
            let all_tags = tags.await;
            let tag_lookup: std::collections::HashMap<i32, String> =
                all_tags.into_iter().map(|tag| (tag.id, tag.tag)).collect();
            if todos.is_empty() {
                Either::Right(view! {
                    <fieldset class="border p-4 mt-4">
                        <legend class="px-2 font-bold">"Results"</legend>
                        <p>"No todos found matching that search."</p>
                    </fieldset>
                })
            } else {
                Either::Left(view! {
                    <fieldset class="border p-4 mt-4">
                        <legend class="px-2 font-bold">"Results"</legend>
                        <table class="w-full border-collapse">
                            <thead>
                                <th class="border p-2 text-left font-bold">"ID"</th>
                                <th class="border p-2 text-left font-bold">"DONE"</th>
                                <th class="border p-2 text-left font-bold">"NAME"</th>
                                <th class="border p-2 text-left font-bold">"TAGS"</th>
                            </thead>
                            <tbody>
                                <For each=move || todos.clone() key=|todo| todo.id let:todo>
                                    <tr class="hover:outline hover:outline-2 hover:-outline-offset-2">
                                        <td class="border p-2">{todo.id}</td>
                                        <td class="border p-2">
                                            {if todo.done {
                                                view! { <Badge variant="secondary">Done</Badge> }
                                            } else {
                                                view! { <Badge variant="primary">Pending</Badge> }
                                            }}
                                        </td>
                                        <td class="border p-2">{todo.name}</td>
                                        <td class="border p-2">
                                            <div class="flex flex-wrap gap-1">
                                                {todo
                                                    .tag_ids
                                                    .iter()
                                                    .filter_map(|id| tag_lookup.get(id).cloned())
                                                    .map(|name| {
                                                        view! { <Badge variant="outline">{name}</Badge> }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </td>
                                    </tr>
                                </For>
                            </tbody>
                        </table>
                    </fieldset>
                })
            }
        })
    };

    view! {
        <section class="mb-8">
            <form method="GET" class="flex flex-col gap-4">
                <fieldset class="border p-4 flex gap-4 items-center">
                    <legend class="px-2 font-bold">"Search"</legend>
                    <input
                        type="search"
                        name="q"
                        value=q
                        placeholder="Type to search"
                        class="p-2 border"
                        // There's no standard HTML way to control cursor position within an input field.
                        // The onfocus is a workaround for autofocus not positioning the cursor on the end of the value
                        // on page load due to island mode. https://stackoverflow.com/questions/17780756/put-cursor-at-end-of-text-inputs-value
                        onfocus="this.setSelectionRange(this.value.length,this.value.length);"
                        autofocus
                        // oninput="this.form.requestSubmit;"
                        // debounce the input for fast typists
                        oninput="clearTimeout(this.dataset.timeout); this.dataset.timeout = setTimeout(() => this.form.requestSubmit(), 300)"
                    />
                </fieldset>
                <fieldset class="border p-4 flex gap-4 items-center">
                    <legend class="px-2 font-bold">"Status"</legend>
                    <label class="flex items-center gap-1 cursor-pointer">
                        <input
                            type="radio"
                            name="d"
                            value=""
                            checked=move || d().is_none() || d().as_deref() == Some("")
                            onchange="this.form.requestSubmit()"
                        />
                        "All"
                    </label>
                    <label class="flex items-center gap-1 cursor-pointer">
                        <input
                            type="radio"
                            name="d"
                            value="true"
                            checked=move || d().as_deref() == Some("true")
                            onchange="this.form.requestSubmit()"
                        />
                        "Done"
                    </label>
                    <label class="flex items-center gap-1 cursor-pointer">
                        <input
                            type="radio"
                            name="d"
                            value="false"
                            checked=move || d().as_deref() == Some("false")
                            onchange="this.form.requestSubmit()"
                        />
                        "Pending"
                    </label>
                </fieldset>
                <TagFilter selected_tag_ids=t() />
            </form>
        </section>
        <Suspense fallback=|| {
            view! { <div class="mt-4 p-4 border">"Loading..."</div> }
        }>{view}</Suspense>
    }
}
