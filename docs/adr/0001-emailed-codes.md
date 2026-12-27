# 0001: People sign in with a code sent to their email

Tjikko needs to know whose garden is whose, without making sign-in a chore.

We looked at:
- **Passwords:** we would have to remove them again if passkeys replaced them.
- **A link in an email:** it often opens in a different browser from the one you are signing in on.
- **Passkeys or Google:** good ways to sign in, but they can be added next to codes later.
- **Separate pages to sign up and sign in:** people who forget which email they used still end up with two accounts, and the pages would reveal which emails have one.
- **A code in an email:** you can read it on any device and type it into the browser you are signing in on, and it stays useful as the fallback for anything we add later.

We send a code, and there are no passwords. Signing up and signing in are the same step: enter your email, then the code. A new email creates an account, and the page never reveals which emails already have one.

What it costs us:
- You cannot sign in without getting into your email.
- We depend on emails arriving quickly, and need our own email provider before going online.
- We have to limit how often codes can be sent and guessed.
