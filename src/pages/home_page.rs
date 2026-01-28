use leptos::{either::Either, prelude::*};
use leptos_router::hooks::use_query_map;

use crate::domain::repo::find_todos_by_search_term;

#[component]
pub fn HomePage() -> impl IntoView {
    let query_map = use_query_map();

    let q = move || query_map.read().get("q");
    let d = move || query_map.read().get("d");

    let done_filter = move || match d().as_deref() {
        Some("true") => Some(true),
        Some("false") => Some(false),
        _ => None,
    };

    let data = Resource::new(
        move || (q(), done_filter()),
        |(q, done_filter)| async move {
           find_todos_by_search_term(q.unwrap_or_default(), done_filter).await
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
            </form>
        </section>
        <Suspense fallback=|| view! { <div>"Loading..."</div> }>{view}</Suspense>
    }
}
