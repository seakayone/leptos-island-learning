use leptos::prelude::*;
use leptos_router::components::A;
use singlestage::{icon, Mode, Switch, ThemeProviderContext};

#[component]
pub fn Nav() -> impl IntoView {
    view! {
        <nav style="display: flex; justify-content: space-between; align-items: center; padding: 1rem 2rem;">
            <ul>
                <li>
                    <A href="/">"Home"</A>
                </li>
                <li>
                    <A href="/counter">"Counter"</A>
                </li>
                <li>
                    <A href="/tabs">"Tabs"</A>
                </li>
                <li>
                    <A href="/popover">"Popover"</A>
                </li>
            </ul>
            <div>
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
            theme_context.mode.set(Mode::Dark);
        } else {
            theme_context.mode.set(Mode::Light);
        }
    });

    view! { <Switch checked=value>{icon!(icondata::MdiThemeLightDark, height=20)}</Switch> }
}
