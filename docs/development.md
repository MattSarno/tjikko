# Development

## Setup

You need:
- Stable Rust
- Postgres 18 running locally, with a login that can create databases
- Node at the version in `web/.node-version`
- pnpm (`npm install -g pnpm`), which switches itself to the version in `web/package.json`

Then:

1. Create the database, once: `createdb tjikko`
2. Tell the server where it is: `export DATABASE_URL=postgres:///tjikko`
3. Tell the server its own web address: `export APPLICATION_URL=http://localhost:5173`
4. Tell the server where Neon Auth is: `export AUTH_PROVIDER_URL=<your Auth URL>`. In the Neon console, it is under Settings > Better Auth > Project Info. Keep it secret: anyone who has it can go around Tjikko's sign-in limits. Keep signing up with email turned on there, or new people never get a code.
5. Start the server, from `server/`: `cargo run`. It updates the database tables when it starts.
6. Start the web app, from `web/`: `pnpm install`, then `pnpm dev`
7. Open http://localhost:5173/api/version. If you see a version number, the two are talking. Tjikko itself is at http://localhost:5173.

When Tjikko runs behind an edge provider, set `VISITOR_ADDRESS_HEADER` to the header it puts each visitor's address in, so each visitor gets their own limits. Without it, everyone using Tjikko shares the same limits.

The server listens on port 8080. Set `PORT` to change it, and update the proxy in `web/vite.config.ts` to match.

## Testing

Every feature tests its business rules: the things that would be wrong for the gardener if they broke. These rules are on top of that:

- **Private data:** every endpoint that reads or writes a user's data gets a test that another user cannot reach it.
- **Dates:** only the server's `time` feature reads the clock. The web app sends its time zone, never its date, and tests set the time themselves. Test date logic in time zones on both sides of UTC, such as Denver and Kiritimati, because a machine set to UTC hides the bugs.
- **Database:** use a real local one, never a shared or cloud one. `#[sqlx::test]` gives each test its own empty database, using `DATABASE_URL` to reach Postgres.
- **Test data:** use invented gardens, never real ones.

## Conventions

- **Tests** live in the `tests/` folder of `server/` or `web/`, never in the source file.
- **Server features** each get one folder in `server/src/features/`, with one file per operation. In its `mod.rs`, `pub use` marks everything the feature offers the rest of the app.
- **Rust files** go in the same order: constants, enums, structs, then functions. Within each, public comes before private, and anything comes before the things it uses. An `impl` block sits right below its type.
- **Outside services**, such as Neon, each get their own feature, named after what it does for us. Only that feature knows which service is behind it, so no other feature has to change when the service does.
- **Routes** belong to their feature. Each feature with routes has a `register_routes` that only `server/src/lib.rs` calls. Clippy refuses it anywhere else, and a test in `server/tests/architecture.rs` fails until a new feature is on Clippy's list.
- **Server tests** mirror the features, such as `server/tests/accounts/` for `server/src/features/accounts/`.
- **Web features** each get one folder in `web/src/features/`. The design system is a feature too. Each has an `index.ts` that names everything the feature offers the rest of the app, never `export *`, and the linter refuses imports that reach past it.
- **Web pages** each declare their own `path`, and `web/src/routes.ts` lists every page. The homepage's path is in `routing` instead, so any feature can link home without depending on the home feature. Link to pages with a normal `<a href>`.
- **Web file names** are kebab-case, such as `account-status.svelte`. The component keeps its capitalized name in code, because Svelte needs it.
- **Icons** come from [Lucide](https://lucide.dev/icons). Import each one by its own path, such as `@lucide/svelte/icons/log-out`, so only the icons we use reach the browser.
- **Web functions never throw.** They return every outcome, each with its own `status`, such as `signed-in`, `signed-out` or `unavailable`. When a browser call can throw, such as `fetch`, catch it in the function that makes the call.
- **The top of `src/`** only holds what starts the app and puts the features together.
- **No catch-all folders**, such as `components`, `lib`, `shared` or `utils`. Shared code belongs to the feature it is about, and other features use it from there.
- **Dependencies** are pinned to exact versions: `=x.y.z` in Cargo, and no `^` or `~` in pnpm. `web/pnpm-workspace.yaml` also refuses npm packages published in the last week, because hijacked releases are usually caught within days.
