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
- API routes live under `/api`. The health check is at `/health`.
- The server is the only thing that talks to the database. It updates the tables itself when it starts, from `server/migrations/`.
- In development, Vite serves the web app and passes `/api` through to the server, so the browser only ever sees one address.

## Accounts

- Neon only proves who someone is. Tjikko keeps its own users and sessions.
- People are matched on Neon's account ID, never on email. If their email changes, Tjikko picks up the new one the next time they sign in.
- Every sign-in creates a new session with a random ID.
- The session ID works like a password. Only the person's browser keeps it.
- The database stores a SHA-256 hash of the session ID. A stolen copy of the database cannot be used to sign in as someone.
