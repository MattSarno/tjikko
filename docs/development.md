# Tjikko development

## Setup
- **Prerequisites:** Rust (stable) and Node at the version in `web/.node-version`.
- **Run it:** `cargo run -p server` starts the API on localhost:8080. `cd web && npm ci && npm run dev` starts the app on localhost:5173, and Vite proxies `/api` to the server. Open http://localhost:5173: if the homepage shows a version number, the two are talking.
- **Env vars:** `PORT`, the server's port (defaults to 8080).
- **Checks:** the commands in `AGENTS.md` § Build and test.

## Workflow
- **Tracker:** [Pando](https://github.com/MattSarno/pando) tasks, not GitHub issues. PR bodies open with `Refs: <task title>`, because task ids aren't stable.

## Testing
- **Scheduler:** tested hardest, because a wrong date fails silently. Unit tests for the spec's examples, plus property tests for its invariants.
- **Time is a parameter:** "now" and "today" are passed in, never read from the clock. In the scheduler, `clippy.toml` bans clock calls.
- **Server:** integration tests against a local Postgres, never a Neon branch. **Every endpoint gets a tenant-isolation test.**
- **Time zones:** code that depends on the time zone runs under more than one, on both sides of UTC, because a UTC machine hides both common bugs. The web tests run under Denver and Kiritimati (UTC+14).
- Test data uses invented gardens, never real ones.

## Conventions
- **Lint config:** `scheduler/clippy.toml` and `web/oxlint.config.ts`.
- **Tests** live in each project's `tests/` folder, never inside the source file.
- **Server features** are vertical slices: one module in `server/src/features/<name>.rs`, declared in `features/mod.rs`.
- **Web:** `src/app/` for app-level code, `src/features/` for one folder per feature, `src/lib/` and `src/components/` for what features share.
- **Plain dates:** Postgres `date`, Rust `time::Date`, `"YYYY-MM-DD"` in JSON.
- **Dependencies** are pinned to exact versions in Cargo (`=x.y.z`) and npm (no `^` or `~`).
