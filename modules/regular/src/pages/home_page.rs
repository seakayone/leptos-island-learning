use leptos::{either::Either, prelude::*};
use leptos_router::hooks::{use_navigate, use_query_map};
use singlestage::Badge;

use domain::{find_all_tags, find_todos_by_search_term};

fn parse_done_filter(s: Option<&str>) -> Option<bool> {
    match s {
        Some("true") => Some(true),
        Some("false") => Some(false),
        _ => None,
    }
}

fn build_url(q: &str, d: Option<bool>, t: &[i32]) -> String {
    let params = web_sys::UrlSearchParams::new().unwrap();
    if !q.is_empty() {
        params.append("q", q);
    }
    if let Some(done) = d {
        params.append("d", &done.to_string());
    }
    for tag_id in t {
        params.append("t", &tag_id.to_string());
    }
    match params.to_string().as_string() {
        Some(qs) if !qs.is_empty() => format!("/?{}", qs),
        _ => "/".to_string(),
    }
}

#[component]
fn TagBadge(tag_id: i32, tag_name: String, on_remove: Callback<i32>) -> impl IntoView {
    let on_click = move |_| {
        on_remove.run(tag_id);
    };

    view! {
        <span on:click=on_click class="cursor-pointer">
            <Badge variant="outline">{tag_name.clone()} <span class="font-bold">"×"</span></Badge>
        </span>
    }
}

#[component]
fn TagDropdown(tags: Vec<(i32, String)>, on_add: Callback<i32>) -> impl IntoView {
    let on_change = move |ev: leptos::ev::Event| {
        let value = event_target_value(&ev);
        if let Ok(id) = value.parse::<i32>() {
            on_add.run(id);
        }
        // Reset select to placeholder
        if let Some(target) = ev.target() {
            use leptos::wasm_bindgen::JsCast;
            if let Some(select) = target.dyn_ref::<web_sys::HtmlSelectElement>() {
                select.set_value("");
            }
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
    }
}

#[component]
fn TagFilter(
    selected_tags: Memo<Vec<i32>>,
    on_add_tag: Callback<i32>,
    on_remove_tag: Callback<i32>,
) -> impl IntoView {
    let tags = Resource::new(|| (), |_| find_all_tags());

    view! {
        <fieldset class="border p-4 flex flex-wrap items-center gap-2">
            <legend class="px-2 font-bold">Tags</legend>
            <Suspense fallback=|| ()>
                {move || {
                    let selected = selected_tags.get();
                    let on_add = on_add_tag;
                    let on_remove = on_remove_tag;
                    Suspend::new(async move {
                        let all_tags = tags.await;
                        let (selected_tags_data, unselected_tags): (Vec<_>, Vec<_>) = all_tags
                            .into_iter()
                            .partition(|tag| selected.contains(&tag.id));
                        let unselected: Vec<(i32, String)> = unselected_tags
                            .into_iter()
                            .map(|tag| (tag.id, tag.tag))
                            .collect();
                        view! {
                            <div class="flex flex-wrap gap-2">
                                {selected_tags_data
                                    .into_iter()
                                    .map(|tag| {
                                        view! {
                                            <TagBadge
                                                tag_id=tag.id
                                                tag_name=tag.tag.clone()
                                                on_remove=on_remove
                                            />
                                        }
                                    })
                                    .collect_view()}
                            </div>
                            <TagDropdown tags=unselected on_add=on_add />
                        }
                    })
                }}
            </Suspense>
        </fieldset>
    }
}

#[component]
pub fn HomePage() -> impl IntoView {
    let query_map = use_query_map();
    let navigate = use_navigate();

    // Derive state reactively from URL query parameters
    let q = Memo::new(move |_| query_map.read().get("q").unwrap_or_default());
    let d = Memo::new(move |_| parse_done_filter(query_map.read().get("d").as_deref()));
    let t = Memo::new(move |_| {
        query_map
            .read()
            .get_all("t")
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| s.parse::<i32>().ok())
            .collect::<Vec<i32>>()
    });

    let data = Resource::new(
        move || (q.get(), d.get(), t.get()),
        |(query, done_filter, tag_ids)| async move {
            find_todos_by_search_term(query, done_filter, tag_ids).await
        },
    );

    let tags = Resource::new(|| (), |_| find_all_tags());

    // Callbacks for updating URL
    let nav = navigate.clone();
    let set_q = Callback::new(move |new_q: String| {
        let url = build_url(&new_q, d.get(), &t.get());
        nav(&url, Default::default());
    });

    let nav = navigate.clone();
    let set_d = Callback::new(move |new_d: Option<bool>| {
        let url = build_url(&q.get(), new_d, &t.get());
        nav(&url, Default::default());
    });

    let nav = navigate.clone();
    let on_add_tag = Callback::new(move |tag_id: i32| {
        let mut tags = t.get();
        if !tags.contains(&tag_id) {
            tags.push(tag_id);
        }
        let url = build_url(&q.get(), d.get(), &tags);
        nav(&url, Default::default());
    });

    let nav = navigate;
    let on_remove_tag = Callback::new(move |tag_id: i32| {
        let mut tags = t.get();
        tags.retain(|&id| id != tag_id);
        let url = build_url(&q.get(), d.get(), &tags);
        nav(&url, Default::default());
    });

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
            <div class="flex flex-col gap-4">
                <fieldset class="border p-4 flex gap-4 items-center">
                    <legend class="px-2 font-bold">"Search"</legend>
                    <input
                        type="search"
                        prop:value=move || q.get()
                        on:input=move |ev| set_q.run(event_target_value(&ev))
                        placeholder="Type to search"
                        class="p-2 border"
                        autofocus
                    />
                </fieldset>
                <fieldset class="border p-4 flex gap-4 items-center">
                    <legend class="px-2 font-bold">"Status"</legend>
                    <label class="flex items-center gap-1 cursor-pointer">
                        <input
                            type="radio"
                            name="d"
                            prop:checked=move || d.get().is_none()
                            on:change=move |_| set_d.run(None)
                        />
                        "All"
                    </label>
                    <label class="flex items-center gap-1 cursor-pointer">
                        <input
                            type="radio"
                            name="d"
                            prop:checked=move || d.get() == Some(true)
                            on:change=move |_| set_d.run(Some(true))
                        />
                        "Done"
                    </label>
                    <label class="flex items-center gap-1 cursor-pointer">
                        <input
                            type="radio"
                            name="d"
                            prop:checked=move || d.get() == Some(false)
                            on:change=move |_| set_d.run(Some(false))
                        />
                        "Pending"
                    </label>
                </fieldset>
                <TagFilter selected_tags=t on_add_tag=on_add_tag on_remove_tag=on_remove_tag />
            </div>
        </section>
        <Suspense fallback=|| {
            view! { <div class="mt-4 p-4 border">"Loading..."</div> }
        }>{view}</Suspense>
    }
}
