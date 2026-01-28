use leptos::{either::Either, prelude::*};
use leptos_router::hooks::use_query_map;

use crate::domain::repo::{find_all_tags, find_todos_by_search_term};
use singlestage::Badge;

#[component]
fn TagFilter(selected_tag_ids: Vec<i32>) -> impl IntoView {
    if selected_tag_ids.is_empty() {
        return Either::Left(());
    }

    let tags = Resource::new(|| (), |_| find_all_tags());

    Either::Right(view! {
        <fieldset class="tag-filter">
            <legend>Tags</legend>
            <Suspense fallback=|| ()>
                {
                    let selected = selected_tag_ids.clone();
                    move || {
                        let selected = selected.clone();
                        Suspend::new(async move {
                            let all_tags = tags.await;
                            let selected_tags: Vec<_> = all_tags
                                .into_iter()
                                .filter(|tag| selected.contains(&tag.id))
                                .collect();
                            view! {
                                <div class="tag-badges">
                                    {selected_tags
                                        .into_iter()
                                        .map(|tag| {
                                            let tag_id = tag.id;
                                            view! {
                                                <span
                                                    data-tag-id=tag_id
                                                    onclick="
                                                        const form = this.closest('form');
                                                        const tagId = this.dataset.tagId;
                                                        const existing = form.querySelector(`input[name='t'][value='${tagId}']`);
                                                        if (existing) {
                                                            existing.remove();
                                                        }
                                                        form.requestSubmit();
                                                    "
                                                >
                                                    <Badge variant="secondary" class="cursor-pointer">
                                                        {tag.tag}
                                                        " ×"
                                                    </Badge>
                                                    <input type="hidden" name="t" value=tag_id.to_string() />
                                                </span>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                        })
                    }
                }
            </Suspense>
        </fieldset>
    })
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
