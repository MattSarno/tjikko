# Tjikko design

## Overview
Tjikko is a gardening companion app.

## Architecture
- **Scheduler**: its own crate with no database, HTTP or clock dependencies, so the compiler keeps I/O out and its tests build without the server.
- **Server** (axum): owns HTTP.
- **Frontend**: a static Svelte SPA talking to the server's API.
- API routes live under `/api`.
