# Design

Tjikko is a web app with two parts: a server that owns the data and the logic, and a browser app that shows it.

## Stack

| Part | Built with |
|---|---|
| Server | Rust, Axum, sqlx |
| Database | Postgres |
| Web app | Svelte, TypeScript, Vite |

## Gardens

A garden has a growing season: the days it grows, such as October 1 to April 5, which repeat every year. A season is an instance of the growing season with real dates, such as October 1, 2027 to April 5, 2028.

These are promises to the gardener. How Tjikko keeps them can change.

- Without an account, a garden is saved only in the browser. The server never keeps a copy.
- Signing in never loses the garden in the browser.
- Deleting a garden erases it and its seasons for good.
- Today's date never comes from the device, because it can be wrong.
- The server checks every garden and season it is sent. It never counts on the browser to have checked them.

## Accounts

- People sign in with a code sent to their email ([why](adr/0001-emailed-codes.md)).
- Neon only sends and checks the codes. Tjikko keeps its own users and sessions ([why](adr/0002-backend-for-frontend.md)).
