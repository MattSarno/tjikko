# Design

Tjikko is a web app with two parts: a server that owns the data and the logic, and a browser app that shows it.

## Stack

| Part | Built with |
|---|---|
| Server | Rust, Axum |
| Web app | Svelte, TypeScript, Vite |

## How they fit together

- The web app is static files. It gets everything else from the server's API.
- API routes live under `/api`. The health check is at `/health`.
- In development, Vite serves the web app and passes `/api` through to the server, so the browser only ever sees one address.
