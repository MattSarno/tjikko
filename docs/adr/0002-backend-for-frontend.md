# 0002: The server handles sign-in, and the browser never sees Neon

Something has to send and check the codes from [0001](0001-emailed-codes.md), and something has to remember who is signed in. Whatever the browser holds to prove who you are can be stolen by a harmful script, if scripts can read it.

We had already picked Neon for our database. It is free, and its features beat the other Postgres services we looked at. It happens to include sign-in, so we use that too, and did not compare it with other sign-in services.

For remembering who is signed in, we looked at:
- **Neon's own code in the browser:** it puts Neon's tokens where scripts can read them.
- **Neon's tokens, kept in our cookie:** signing out could take up to 15 minutes to work.
- **Tokens we sign ourselves:** they cannot be cancelled before they run out.
- **A backend for frontend, with our own sessions in Postgres:** the server does all the talking to Neon, and the browser only gets a cookie that scripts cannot read. Deleting a session ends it at once.

We chose the backend for frontend, because the security guidance points to it:
- [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html) says never to keep tokens or session IDs in browser storage, and to use cookies scripts cannot read, or this pattern.
- [RFC 10017](https://www.rfc-editor.org/rfc/rfc10017), the internet standards body's advice for signing in to browser apps, ranks it the most secure option and strongly recommends it for apps that handle personal data.

So the server asks Neon to check a code, then finds or creates our user and starts our session. People are matched on Neon's account ID, never on their email, so a different Neon account with the same email cannot get into yours.

What it costs us:
- Every request from someone signed in needs a database lookup.
- Session security is ours to get right.
- Nobody can sign in while Neon is down, though people already signed in stay signed in.
- A new provider would give everyone a new account ID, so we would have to move each user across.
