# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
cargo leptos watch           # Development with hot reload (runs on localhost:3000)
cargo leptos build --release # Production build
cargo leptos end-to-end      # Run Playwright e2e tests (requires npm install in end2end/ first)
```

## Prerequisites

- Rust nightly: `rustup toolchain install nightly --allow-downgrade`
- WASM target: `rustup target add wasm32-unknown-unknown`
- cargo-leptos: `cargo install cargo-leptos --locked`

## Architecture

This is a Leptos 0.8 project using **islands architecture** (partial hydration) with Axum as the backend server.

### Islands Pattern

- Components marked with `#[island]` are hydrated on the client; everything else is server-rendered HTML
- The `hydrate` feature compiles to WASM for client-side interactivity
- The `ssr` feature enables Axum server-side rendering
- Islands reduce JavaScript payload by only hydrating interactive components

### Code Structure

- **`src/app.rs`**: Root App component, HTML shell, and router setup
- **`src/pages/`**: Page components (HomePage handles search/filter UI)
- **`src/components/`**: Reusable UI components (Nav with ThemeSwitcher island)
- **`src/domain/`**: Business logic - Todo/Tag models and in-memory repository
- **`src/lib.rs`**: WASM hydration entry point
- **`src/main.rs`**: Axum server entry point

### Key Libraries

- **singlestage**: UI component library (Button, Badge, Tooltip, ThemeProvider)
- **leptos_router**: Client-side routing with islands support
- **icondata**: Icon library (using Bootstrap Icons)

### Reactive Patterns

- Uses `RwSignal` for state management
- `Resource` for async data loading with suspense
- Query parameters (`q`, `d`, `t`) drive reactive UI updates via GET forms

### Styling

- Tailwind CSS configured via `style/tailwind.css`
- Theme support (dark/light) via ThemeProvider from singlestage

## Testing

E2E tests use Playwright in `end2end/`:
```bash
cd end2end && npm install  # First time only
cargo leptos end-to-end
```
