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

## Accounts

- Neon only proves who someone is. Tjikko keeps its own users and sessions.
- People are matched on Neon's account ID, never on email.
