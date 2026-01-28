# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
# From modules/islands directory
cd modules/islands
cargo leptos watch    # Development with hot reload (localhost:3000)
cargo leptos build --release  # Production build

# From modules/regular directory
cd modules/regular
cargo leptos watch    # Development with hot reload (localhost:3002)
cargo leptos build --release  # Production build

# E2E tests (requires npm install in end2end/ first)
cd modules/islands/end2end && npm install  # First time only
cd modules/islands && cargo leptos end-to-end
```

## Prerequisites

- Rust nightly: `rustup toolchain install nightly --allow-downgrade`
- WASM target: `rustup target add wasm32-unknown-unknown`
- cargo-leptos: `cargo install cargo-leptos --locked`

## Project Structure

This repository contains independent Rust projects:

```
/
└── modules/
    ├── domain/            # Business logic crate (shared dependency)
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs     # Re-exports (Tag, Todo, repo functions)
    │       ├── todo.rs    # Todo model
    │       ├── tags.rs    # Tag model
    │       └── repo.rs    # In-memory repository
    ├── islands/           # Leptos islands application
    │   ├── Cargo.toml
    │   ├── src/
    │   │   ├── app.rs     # Root App component, HTML shell, router
    │   │   ├── lib.rs     # WASM hydration entry point
    │   │   ├── main.rs    # Axum server entry point
    │   │   ├── pages/     # Page components (HomePage)
    │   │   └── components/# UI components (Nav, ThemeSwitcher)
    │   ├── style/         # Tailwind CSS
    │   ├── public/        # Static assets
    │   └── end2end/       # Playwright e2e tests
    └── regular/           # Regular Leptos application (non-islands)
        ├── Cargo.toml
        ├── src/
        ├── style/
        └── public/
```

## Dependencies

Each project has its own `Cargo.toml` with explicit dependency versions:
- `leptos` 0.8.0 - Reactive web framework
- `serde` 1.0.228 - Serialization
- `singlestage` 0.4.1 - UI component library
- `icondata` 0.7.0 - Icon library

The `islands` and `regular` projects depend on `domain` via path dependency.

## Architecture

Leptos 0.8 project using **islands architecture** (partial hydration) with Axum as the backend server.

### Islands Pattern

- Components marked with `#[island]` are hydrated on the client; everything else is server-rendered HTML
- The `hydrate` feature compiles to WASM for client-side interactivity
- The `ssr` feature enables Axum server-side rendering
- Islands reduce JavaScript payload by only hydrating interactive components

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

E2E tests use Playwright in `modules/islands/end2end/`:
```bash
cd modules/islands/end2end && npm install  # First time only
cd modules/islands && cargo leptos end-to-end
```
