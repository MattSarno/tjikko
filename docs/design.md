# Design

Tjikko is a web app with two parts: a server that owns the data and the logic, and a browser app that shows it.

## Stack

| Part | Built with |
|---|---|
| Server | Rust, Axum, sqlx |
| Database | Postgres |
| Web app | Svelte, TypeScript, Vite |

## How they fit together

- The web app is static files. It gets everything else from the server's API.
- The server updates the database tables itself when it starts, so there is no separate step to run.
- In development, Vite serves the web app and passes `/api` through to the server, so the browser only ever sees one address.

## Gardens

- The server checks every new garden and works out its first season.
- The server works out today's date from its own clock and the time zone the browser sends, so a device with the wrong date still works. Without a time zone, it uses UTC.
- With an account, new gardens are saved to it, not the browser.
- An account holds one garden for now. The server refuses a second, but saving the same garden again is fine.
- Deleting a garden erases it and its seasons for good. Nothing is kept to bring back.
- Deleting asks for the garden's name first. If the account and the browser both have the same garden, it is deleted from both. If the account can't be checked, nothing is deleted.
- When the account's garden is deleted, a different one waiting in the browser moves to the account by itself.
- Without an account, a garden is saved only in the browser. The server never keeps a copy, even when it works out the garden's next season.
- Opening a garden asks the server for its seasons and today's date, so the page knows which season is growing without trusting the device's date.
- A garden's seasons are planned in order, up to a limit set by one constant. The server checks this when a season is added and when a browser garden moves to an account.
- Signing in moves the browser's garden to the account. If there is no room or the save fails, it stays in the browser with a note saying so.

## Accounts

- People sign in with a code sent to their email ([why](adr/0001-emailed-codes.md)).
- Neon only sends and checks the codes. Tjikko keeps its own users and sessions ([why](adr/0002-backend-for-frontend.md)).
