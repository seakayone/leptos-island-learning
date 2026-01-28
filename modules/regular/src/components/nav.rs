use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos_router::components::A;
use singlestage::*;

#[component]
pub fn Nav() -> impl IntoView {
    view! {
        <nav class="flex justify-between items-center p-4 border-b">
            <ul class="flex list-none gap-4 m-0 p-0">
                <li>
                    <A href="/">"Todos"</A>
                </li>
            </ul>
            <div class="ml-auto">
                <ThemeSwitcher />
            </div>
        </nav>
    }
}

#[component]
pub fn ThemeSwitcher() -> impl IntoView {
    let theme_context = expect_context::<ThemeProviderContext>();
    let prefers_dark = RwSignal::new(false);

    // TODO: Make reactive
    Effect::new(move || {
        let media_query = window()
            .match_media("(prefers-color-scheme: dark)")
            .unwrap_or(None);

        if let Some(media_query) = media_query.as_ref() {
            let matches = media_query.matches();

            prefers_dark.set(matches);
        }
    });

    Effect::new(move || {
        if let Ok(cookies) = document().unchecked_ref::<web_sys::HtmlDocument>().cookie() {
            let mut theme = "";
            let mut theme_mode = "";

            let _ = cookies
                .split(";")
                .map(|cookie| {
                    let split = cookie.split("=").collect::<Vec<&str>>();

                    match split[0].trim() {
                        "theme" => theme = split[1],
                        "theme_mode" => theme_mode = split[1],
                        _ => {}
                    }
                })
                .count();

            theme_context.mode.set(Mode::from(theme_mode));
        }
    });

    let swap_theme = move |_| {
        match theme_context.mode.get_untracked() {
            Mode::Dark => {
                theme_context.mode.set(Mode::Light);
            }
            Mode::Light => {
                theme_context.mode.set(Mode::Dark);
            }
            _ => {
                if prefers_dark.get_untracked() {
                    theme_context.mode.set(Mode::Light);
                } else {
                    theme_context.mode.set(Mode::Dark);
                }
            }
        };

        let _ = document()
            .unchecked_ref::<web_sys::HtmlDocument>()
            .set_cookie(
                format!("theme_mode={}; Path=/", theme_context.mode.get_untracked()).as_str(),
            );
    };

    view! {
        <span class="flex space-x-2">
            <Tooltip side="left" value="Toggle dark mode">
                <Button variant="outline" size="sm-icon" on:click=swap_theme>
                    {move || match theme_context.mode.get() {
                        Mode::Light => view! { <span>{icon!(icondata::LuSun)}</span> }.into_any(),
                        Mode::Dark => view! { <span>{icon!(icondata::LuMoon)}</span> }.into_any(),
                        _ => {
                            view! {
                                <span class="block dark:hidden">{icon!(icondata::LuSun)}</span>
                                <span class="hidden dark:block">{icon!(icondata::LuMoon)}</span>
                            }
                                .into_any()
                        }
                    }}
                </Button>
            </Tooltip>
        </span>
    }
}
