# rustqueue-workspace

A structured Rust learning curriculum, built as a Cargo workspace, preparing for **RustQueue** — an async job processing engine (Axum, Tokio, sqlx/Postgres) built for a Rust Cohort Demo Day.

Each lesson is its own crate inside the workspace, sharing a single `target/` build cache to save disk space. The final project (`rustqueue`) lives outside this workspace as a standalone crate.

## Why this exists

Rather than jumping straight into the project, I worked through each underlying concept deliberately — with guided exercises, predictions before running code, and deeper follow-up questions — before touching the real RustQueue codebase. This repo is the record of that process.

## Curriculum

| Lesson | Topic | Key concepts |
| --- | --- | --- |
| `01_error_handling` | Error Handling | `unwrap` vs `Result`, the `?` operator, `anyhow`, `.context()`, error chaining (`{}` vs `{:?}`) |
| `02_traits_generics` | Traits & Generics | Traits as contracts (not inheritance), default methods, `<T: Trait>` vs `impl Trait`, `Box<dyn Trait>` and dynamic dispatch |
| `03_async_tokio` | Async & Tokio | Futures are inert until polled, `.await` vs `tokio::spawn`, `JoinHandle`, concurrent vs sequential execution |
| `04_shared_state` | Shared State | `Arc` (shared ownership), `Mutex` (exclusive access), `tokio::sync::broadcast` channels |
| `05_sqlx` | sqlx | Connection pools, hand-written timestamped migrations, `query_as` + `FromRow`, compile-time checked `query!`, feature flags |
| `06_axum` | Axum | Routing, extractors (`Json`, `Path`, `State`), shared application state, Server-Sent Events (SSE) |

## Project structure

```plain
rustqueue-workspace/
├── Cargo.toml              # workspace root
└── lessons/
    ├── 01_error_handling/
    ├── 02_traits_generics/
    ├── 03_async_tokio/
    ├── 04_shared_state/
    ├── 05_sqlx/
    └── 06_axum/
```

## Running a lesson

```bash
cargo run -p <crate_name>
# e.g.
cargo run -p error_handling
cargo run -p axum_lesson
```

For `05_sqlx`, a local Postgres database is required (see that lesson's `.env.example`).

## What this fed into

This curriculum directly informed the design of **RustQueue**: the job executor uses the trait/generics pattern from Lesson 02, the worker loop is built on Lesson 03's async model, shared Postgres access and live status broadcasting use Lesson 04's `Arc`/`Mutex`/`broadcast` pattern, persistence uses Lesson 05's compile-time checked queries, and the HTTP + SSE layer uses Lesson 06's Axum patterns directly.

## Author

Ekojoe Covenant Lemom — Backend Engineer
<https://ekojoe.name.ng>
