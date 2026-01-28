use leptos::{either::EitherOf3, prelude::*};
use leptos_router::hooks::use_query_map;

use crate::domain::repo::find_todos_by_search_term;

#[component]
pub fn HomePage() -> impl IntoView {
    let q = use_query_map();

    let q = move || q.read().get("q");

    let data = Resource::new(q, |q| async move {
        if let Some(q) = q {
            find_todos_by_search_term(q).await
        } else {
            Ok(vec![])
        }
    });

    let view = move || {
        Suspend::new(async move {
            let todos= data.await.unwrap();
            if q().is_none() {
                EitherOf3::A(view! { <p class="note">"Enter a search to begin viewing todos."</p> })
            } else if todos.is_empty() {
                EitherOf3::B(view! { <p class="note">"No todos found matching that search."</p> })
            } else {
                EitherOf3::C(view! {
                    <table>
                        <tbody>
                            <For each=move || todos.clone() key=|todo| todo.id let:todo>
                                <tr>
                                    <td>{todo.id}</td>
                                    <td>{todo.name}</td>
                                </tr>
                            </For>
                        </tbody>
                    </table>
                })
            }
        })
    };

    view! {
        <section>
            <form method="GET" class="search">
                <input
                    type="search"
                    name="q"
                    value=q
                    autofocus
                    oninput="this.form.requestSubmit()"
                />
            </form>
        </section>
        <Suspense fallback=|| view! { <div>"Loading..."</div> }>{view}</Suspense>
    }
}
