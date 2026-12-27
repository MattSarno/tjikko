# Tjikko

A gardening companion app that helps gardeners through the whole season: planning what goes in which container, when to start, transplant and harvest, watering, and what each plant needs next.

What matters most is that it is simple. When two options conflict, pick the one that is easier for the gardener:
- Fast, with big buttons, drag and drop, and a clear picture of what is happening.
- It tracks a garden, it does not draw one. Never make someone place everything exactly.
- Simple never means wrong. Seed packets give ranges, but the math on them is always correct.

## Working in Tjikko

Check the server, from `server/`, with `DATABASE_URL` set as in `docs/development.md`:

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

Check the web app, from `web/`:

    pnpm install --frozen-lockfile
    pnpm lint
    pnpm check
    pnpm test
    pnpm build

Read `docs/design.md` before changing how the parts fit together, and `docs/development.md` before writing code.
