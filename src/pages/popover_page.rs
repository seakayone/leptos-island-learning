use leptos::prelude::*;
use singlestage::*;

use crate::components::counter::Counter;

#[component]
pub fn PopoverPage() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>
                <Button variant="outline">"Open popover"</Button>
            </PopoverTrigger>
            <PopoverContent class="w-80">
                <h1>Hello Counter</h1>
                <div>
                    <Counter />
                </div>
            </PopoverContent>
        </Popover>
    }
}
