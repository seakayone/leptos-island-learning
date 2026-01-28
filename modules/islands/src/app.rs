use crate::components::nav::Nav;
use crate::pages::home_page::HomePage;
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};
use singlestage::ThemeProvider;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options islands=true />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/regular.css" />
        <Stylesheet id="leptos" href="/pkg/islands.css" />

        // sets the document title
        <Title text="ISLANDS" />

        // content for this welcome page
        <ThemeProvider>
            <Router>
                <Nav />
                <main class="max-w-3xl mx-auto p-4">
                    <Routes fallback=|| "Page not found.".into_view()>
                        <Route path=path!("") view=HomePage />
                    </Routes>
                </main>
            </Router>
        </ThemeProvider>
    }
}
