use crate::pages::counter_page::CounterPage;
use crate::pages::home_page::HomePage;
use crate::pages::tabs_page::TabsPage;
use crate::pages::test_page::TestPage;
use crate::{components::nav::Nav, pages::popover_page::PopoverPage};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::path;
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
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
                <HydrationScripts options islands=true islands_router=true />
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
        <Stylesheet id="leptos" href="/pkg/leptos-island-learning.css" />

        // sets the document title
        <Title text="Welcome to Leptos" />

        // content for this welcome page
        <ThemeProvider>
            <Router>
                <Nav />
                <main>
                    <Routes fallback=|| "Page not found.".into_view()>
                        <Route path=StaticSegment("") view=HomePage />
                        <Route path=StaticSegment("counter") view=CounterPage />
                        <Route path=StaticSegment("tabs") view=TabsPage />
                        <Route path=StaticSegment("popover") view=PopoverPage />
                        <Route path=path!("test") view=TestPage />
                    </Routes>
                </main>
            </Router>
        </ThemeProvider>
    }
}
