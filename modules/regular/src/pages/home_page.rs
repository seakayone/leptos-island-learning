use leptos::{either::Either, prelude::*};
use leptos_router::hooks::use_query_map;
use singlestage::Badge;

use domain::{find_all_tags, find_todos_by_search_term};

#[derive(Clone, Debug, PartialEq)]
pub enum DoneFilter {
    All,
    Done,
    Pending,
}

impl DoneFilter {
    fn from_str(s: Option<&str>) -> Self {
        match s {
            Some("true") => Self::Done,
            Some("false") => Self::Pending,
            _ => Self::All,
        }
    }

    fn to_query_value(&self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Done => Some("true"),
            Self::Pending => Some("false"),
        }
    }

    fn to_bool_filter(&self) -> Option<bool> {
        match self {
            Self::All => None,
            Self::Done => Some(true),
            Self::Pending => Some(false),
        }
    }
}

#[component]
fn TagBadge(tag_id: i32, tag_name: String, selected_tags: RwSignal<Vec<i32>>) -> impl IntoView {
    let on_click = move |_| {
        selected_tags.update(|tags| {
            tags.retain(|&id| id != tag_id);
        });
    };

    view! {
        <span on:click=on_click class="cursor-pointer">
            <Badge variant="outline">
                {tag_name.clone()}
                <span class="font-bold">"×"</span>
            </Badge>
        </span>
    }
}

#[component]
fn TagDropdown(tags: Vec<(i32, String)>, selected_tags: RwSignal<Vec<i32>>) -> impl IntoView {
    let on_change = move |ev: leptos::ev::Event| {
        let value = event_target_value(&ev);
        if let Ok(id) = value.parse::<i32>() {
            selected_tags.update(|tags| {
                if !tags.contains(&id) {
                    tags.push(id);
                }
            });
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
fn TagFilter(selected_tags: RwSignal<Vec<i32>>) -> impl IntoView {
    let tags = Resource::new(|| (), |_| find_all_tags());

    view! {
        <fieldset class="border p-4 flex flex-wrap items-center gap-2">
            <legend class="px-2 font-bold">Tags</legend>
            <Suspense fallback=|| ()>
                {move || {
                    // Read signal here (in tracked closure), not inside async block
                    let selected = selected_tags.get();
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
                                                selected_tags=selected_tags
                                            />
                                        }
                                    })
                                    .collect_view()}
                            </div>
                            <TagDropdown tags=unselected selected_tags=selected_tags />
                        }
                    })
                }}
            </Suspense>
        </fieldset>
    }
}

#[component]
pub fn HomePage() -> impl IntoView {
    use leptos::wasm_bindgen::{closure::Closure, JsCast, JsValue};

    let query_map = use_query_map();

    // Helper to parse URL params into signal values
    fn parse_url_params() -> (String, DoneFilter, Vec<i32>) {
        let params = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .and_then(|s| web_sys::UrlSearchParams::new_with_str(&s).ok());

        let Some(params) = params else {
            return (String::new(), DoneFilter::All, Vec::new());
        };

        let q = params.get("q").unwrap_or_default();
        let d = DoneFilter::from_str(params.get("d").as_deref());
        let t: Vec<i32> = params
            .get_all("t")
            .iter()
            .filter_map(|v| v.as_string()?.parse().ok())
            .collect();

        (q, d, t)
    }

    // Initialize signals from URL query parameters
    let initial_q = query_map.read_untracked().get("q").unwrap_or_default();
    let initial_d = DoneFilter::from_str(query_map.read_untracked().get("d").as_deref());
    let initial_t: Vec<i32> = query_map
        .read_untracked()
        .get_all("t")
        .unwrap_or_default()
        .into_iter()
        .filter_map(|s| s.parse::<i32>().ok())
        .collect();

    let q = RwSignal::new(initial_q);
    let d = RwSignal::new(initial_d);
    let t = RwSignal::new(initial_t);

    // Track whether we're updating from popstate (to avoid pushing state)
    let is_popstate = RwSignal::new(false);

    // Handle browser back/forward navigation
    Effect::new(move |_| {
        let closure = Closure::<dyn Fn()>::new(move || {
            let (new_q, new_d, new_t) = parse_url_params();
            is_popstate.set(true);
            q.set(new_q);
            d.set(new_d);
            t.set(new_t);
            is_popstate.set(false);
        });

        if let Some(window) = web_sys::window() {
            let _ = window.add_event_listener_with_callback(
                "popstate",
                closure.as_ref().unchecked_ref(),
            );
        }

        closure.forget(); // Leak closure to keep it alive
    });

    // Effect to sync signals to URL
    Effect::new(move |_| {
        let params = web_sys::UrlSearchParams::new().unwrap();

        let query_val = q.get();
        if !query_val.is_empty() {
            params.set("q", &query_val);
        }

        let done_val = d.get();
        if let Some(done_str) = done_val.to_query_value() {
            params.set("d", done_str);
        }

        for tag_id in t.get() {
            params.append("t", &tag_id.to_string());
        }

        // Skip pushing state if this update came from popstate
        if is_popstate.get_untracked() {
            return;
        }

        let query = params.to_string().as_string().unwrap_or_default();
        let url = if query.is_empty() { "/".into() } else { format!("/?{query}") };

        if let Some(window) = web_sys::window() {
            let _ = window.history().and_then(|history| {
                history.push_state_with_url(&JsValue::NULL, "", Some(&url))
            });
        }
    });

    let data = Resource::new(
        move || (q.get(), d.get(), t.get()),
        |(query, done_filter, tag_ids)| async move {
            find_todos_by_search_term(query, done_filter.to_bool_filter(), tag_ids).await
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
            <div class="flex flex-col gap-4">
                <fieldset class="border p-4 flex gap-4 items-center">
                    <legend class="px-2 font-bold">"Search"</legend>
                    <input
                        type="search"
                        prop:value=move || q.get()
                        on:input=move |ev| q.set(event_target_value(&ev))
                        placeholder="Type to search"
                        class="p-2 border"
                        onfocus="this.setSelectionRange(this.value.length,this.value.length);"
                        autofocus
                    />
                </fieldset>
                <fieldset class="border p-4 flex gap-4 items-center">
                    <legend class="px-2 font-bold">"Status"</legend>
                    <label class="flex items-center gap-1 cursor-pointer">
                        <input
                            type="radio"
                            name="d"
                            checked=move || d.get() == DoneFilter::All
                            on:change=move |_| d.set(DoneFilter::All)
                        />
                        "All"
                    </label>
                    <label class="flex items-center gap-1 cursor-pointer">
                        <input
                            type="radio"
                            name="d"
                            checked=move || d.get() == DoneFilter::Done
                            on:change=move |_| d.set(DoneFilter::Done)
                        />
                        "Done"
                    </label>
                    <label class="flex items-center gap-1 cursor-pointer">
                        <input
                            type="radio"
                            name="d"
                            checked=move || d.get() == DoneFilter::Pending
                            on:change=move |_| d.set(DoneFilter::Pending)
                        />
                        "Pending"
                    </label>
                </fieldset>
                <TagFilter selected_tags=t />
            </div>
        </section>
        <Suspense fallback=|| {
            view! { <div class="mt-4 p-4 border">"Loading..."</div> }
        }>{view}</Suspense>
    }
}
