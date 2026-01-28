use leptos::prelude::*;
use singlestage::{icon, Mode, Switch, ThemeProviderContext};

#[component]
pub fn Nav() -> impl IntoView {
    view! {
        <nav class="flex justify-between items-center p-4 border-b">
            <ul class="flex list-none gap-4 m-0 p-0">
                <li>
                    <a href="/">"Todos"</a>
                </li>
                <li>
                    <a href="">"Home2"</a>
                </li>
            </ul>
            <div class="ml-auto">
                <ThemeModeSwitcher />
            </div>
        </nav>
    }
}

#[island]
pub fn ThemeModeSwitcher() -> impl IntoView {
    let theme_context = expect_context::<ThemeProviderContext>();
    let value = RwSignal::new(true);
    Effect::new(move || {
        if value.get() {
            theme_context.mode.set(Mode::Light);
        } else {
            theme_context.mode.set(Mode::Dark);
        }
    });

    view! { <Switch checked=value>{icon!(icondata::MdiThemeLightDark, height=20)}</Switch> }
}
