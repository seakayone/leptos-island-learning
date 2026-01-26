use leptos::prelude::*;
use singlestage::{Button, ButtonGroup};

/// Renders the home page of your application.
#[island]
pub fn Counter() -> impl IntoView {
    // Creates a reactive value to update the button
    let count = RwSignal::new(0);

    view! {
        <ButtonGroup>
            <Button variant="outline" on:click=move |_| *count.write() -= 1>
                "-"
            </Button>
            <Button variant="outline">{count}</Button>
            <Button variant="outline" on:click=move |_| *count.write() += 1>
                "+"
            </Button>
        </ButtonGroup>
    }
}
