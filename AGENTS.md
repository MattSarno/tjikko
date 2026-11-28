# Tjikko
A gardening companion app: Rust (axum) API, static Svelte SPA, Postgres on Neon, Fly.io.

## Rules to enforce
- The scheduler never takes a database, HTTP or clock dependency. Detail: `docs/design.md` § Architecture
- Tests live in each project's `tests/` folder, never in the source file. Detail: `docs/development.md` § Conventions

## Where to look
- Change an entity or who can see what → `docs/design.md` § Tenancy and entities
- Store, send or show a date → `docs/design.md` § Dates
- Add a feature → `docs/development.md` § Conventions

## Layout
- `scheduler/`: pure scheduling logic. No database, HTTP or clock crates.
- `server/`: axum; serves the API and the built SPA.
- `web/`: static Svelte SPA.
- `docs/`: design and development docs.

## Build and test
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cd web && npm ci && npm run lint && npm run check && npm test && npm run build
