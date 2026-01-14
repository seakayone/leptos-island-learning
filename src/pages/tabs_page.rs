use leptos::prelude::*;
use leptos_meta::Title;
use crate::components::tabs::{Tab, Tabs};

#[component]
pub fn TabsPage() -> impl IntoView {
    let files = ["a.txt", "b.txt", "c.txt"];
    let labels: Vec<String> = files.iter().copied().map(Into::into).collect();

    let tabs = move || {
        files
            .into_iter()
            .enumerate()
            .map(|(index, filename)| {
                let content = std::fs::read_to_string(filename).unwrap();
                view! {
                    <Tab index>
                        <h2>{filename.to_string()}</h2>
                        <p>{content}</p>
                    </Tab>
                }
            })
            .collect_view()
    };

    view! {
        <Title text="Tabs | Leptos" />
        <h1>"Tabs Page"</h1>
        <Tabs labels=labels
            .iter()
            .map(|str| str.to_uppercase().to_string())
            .collect()>{tabs()}</Tabs>
        <Tabs labels=labels>{tabs()}</Tabs>
    }
}
