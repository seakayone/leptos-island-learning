# Islands vs Regular Leptos: HomePage Comparison

## Architecture Pattern

| Aspect | Islands | Regular |
|--------|---------|---------|
| Component macro | `#[island]` for `TagBadge`, `TagDropdown` | `#[component]` for all |
| Hydration | Partial (only islands hydrate) | Full (entire page hydrates) |

## State Management

**Islands** - Form-driven with hidden inputs:
```rust
// Closures reading URL directly
let q = move || query_map.read().get("q");

// Hidden inputs carry state for form submission
<input type="hidden" name="t" value=tag_id.to_string() node_ref=input_ref />
```

**Regular** - Callbacks with programmatic navigation:
```rust
// Memos for derived state
let q = Memo::new(move |_| query_map.read().get("q").unwrap_or_default());

// Callbacks update URL via navigate()
let set_q = Callback::new(move |new_q: String| {
    let url = build_url(&new_q, d.get(), &t.get());
    nav(&url, Default::default());
});
```

## Form Submission

**Islands** - Native HTML form with `requestSubmit()`:
```rust
<form method="GET" ...>
    oninput="...this.form.requestSubmit()"
```

**Regular** - No form, just event handlers:
```rust
<div class="flex flex-col gap-4">
    on:input=move |ev| set_q.run(event_target_value(&ev))
```

## Component Props

**Islands** - Data only (no callbacks cross island boundary):
```rust
fn TagBadge(tag_id: i32, tag_name: String)
fn TagDropdown(tags: Vec<(i32, String)>)
```

**Regular** - Data + callbacks:
```rust
fn TagBadge(tag_id: i32, tag_name: String, on_remove: Callback<i32>)
fn TagDropdown(tags: Vec<(i32, String)>, on_add: Callback<i32>)
```

## Key Differences

1. **Islands needs workarounds**: `onfocus` hack for cursor position, hidden inputs for state
2. **Islands uses inline JS**: Debouncing via `oninput="setTimeout(...)"`
3. **Regular uses `prop:` bindings**: `prop:value`, `prop:checked` for proper reactivity
4. **Regular has helper functions**: `build_url()` constructs URLs programmatically

The islands version is more constrained because callbacks can't pass between server-rendered code and hydrated islands, so it relies on HTML forms and hidden inputs as the communication mechanism.

## Verdict: Regular is better for this use case

### The page is almost entirely interactive

The only non-interactive parts are:
- Field labels ("Search", "Status", "Tags", "Results")
- Table headers

Everything else requires hydration: search input, radio buttons, tag badges, tag dropdown, and the results table (for hover effects). You're not saving much JS payload with islands.

### Islands adds complexity without benefit here

| Issue | Islands workaround | Regular solution |
|-------|-------------------|------------------|
| Callbacks can't cross island boundary | Hidden inputs + form submit | Just pass `Callback<T>` |
| Cursor position on hydration | `onfocus` JS hack | Works naturally |
| Debouncing | Inline JS string | Could use Rust-side debounce |
| State communication | Form submission round-trip | Direct reactive updates |

### When islands *would* be better

- **Content-heavy pages**: Blog posts, documentation, marketing pages with small interactive widgets
- **Progressive enhancement**: When the page must work without JS
- **Large apps**: When total JS bundle size becomes a concern
- **Isolated widgets**: Comments section, like button, newsletter signup on otherwise static pages

### Conclusion

This is a **dashboard/tool page** where interactivity is the core purpose. The regular approach gives you:
- Cleaner, more idiomatic Leptos code
- Better developer experience
- More responsive UI (no form submission overhead)
- Easier to extend and maintain

The islands version is a good **learning exercise** for understanding the constraints of partial hydration, but for production, the regular approach is more appropriate for this UI pattern.
