# Development

## Setup

You need stable Rust, Node at the version in `web/.node-version`, and pnpm (`npm install -g pnpm`), which switches itself to the version in `web/package.json`.

1. Start the server, from `server/`: `cargo run`
2. Start the web app, from `web/`: `pnpm install`, then `pnpm dev`
3. Open http://localhost:5173. If the homepage shows a version number, the two are talking.

The server listens on port 8080. Set `PORT` to change it, and update the proxy in `web/vite.config.ts` to match.

## Testing

Every feature tests its business rules: the things that would be wrong for the gardener if they broke. These rules are on top of that:

- **Private data:** every endpoint that reads or writes a user's data gets a test that another user cannot reach it.
- **Dates:** pass "now" and "today" in, never read them from the clock. Test date logic in time zones on both sides of UTC, such as Denver and Kiritimati, because a machine set to UTC hides the bugs.
- **Database:** use a real local one, never a shared or cloud one.
- **Test data:** use invented gardens, never real ones.

## Conventions

- **Tests** live in the `tests/` folder of `server/` or `web/`, never in the source file.
- **Server features** each get one module in `server/src/features/`.
- **Web features** each get one folder in `web/src/features/`. The design system is a feature too.
- **The top of `src/`** only holds what starts the app and puts the features together.
- **No catch-all folders**, such as `components`, `lib`, `shared` or `utils`. Shared code belongs to the feature it is about, and other features use it from there.
- **Dependencies** are pinned to exact versions: `=x.y.z` in Cargo, and no `^` or `~` in pnpm. `web/pnpm-workspace.yaml` also refuses npm packages published in the last week, because hijacked releases are usually caught within days.
