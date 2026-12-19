# Sign in page: markup and API notes

Client logic is `deploy/site/src/signin.js`, a plain deferred script with no build step.
Load it with `<script src="/src/signin.js" defer></script>` (adjust the path to where the build copies it).
The page lives at `https://hoi4factory.app/signin`.

## Markup skeleton

Every id below is required unless marked optional. Panels start with `hidden` except the sign-in form. The script shows and hides panels with the `hidden` attribute, so style `[hidden] { display: none }` explicitly if a class sets `display`. `<body>` may carry `data-api="http://localhost:8080"` to point the page at another API.

```html
<body data-api="https://api.hoi4factory.app">
<main>
  <p id="signin-status" role="status" aria-live="polite"></p>

  <form id="signin-form" novalidate>
    <h1>Sign in</h1>
    <p id="signin-error" role="alert" hidden></p>
    <label for="signin-email">Email address</label>
    <input id="signin-email" name="email" type="email" autocomplete="username"
           autocapitalize="none" spellcheck="false" required>
    <label for="signin-password">Password</label>
    <input id="signin-password" name="password" type="password"
           autocomplete="current-password" required>
    <button id="signin-show" type="button" aria-controls="signin-password" aria-pressed="false">Show</button>
    <button id="signin-submit" type="submit">Sign in</button>
    <p><a href="#forgot" data-view="forgot">Forgot your password?</a></p>
    <p>No account yet? <a href="#create-account" data-view="signup">Create one</a></p>
  </form>

  <form id="signup-form" novalidate hidden>
    <h1>Create an account</h1>
    <p id="signup-error" role="alert" hidden></p>
    <label for="signup-email">Email address</label>
    <input id="signup-email" name="email" type="email" autocomplete="email"
           autocapitalize="none" spellcheck="false" required>
    <label for="signup-password">Password (at least 10 characters)</label>
    <input id="signup-password" name="password" type="password"
           autocomplete="new-password" minlength="10" required>
    <button id="signup-submit" type="submit">Create account</button>
    <p>Already have one? <a href="#signin" data-view="signin">Sign in</a></p>
  </form>

  <form id="forgot-form" novalidate hidden>
    <h1>Reset your password</h1>
    <label for="forgot-email">Email address</label>
    <input id="forgot-email" name="email" type="email" autocomplete="email"
           autocapitalize="none" spellcheck="false" required>
    <button id="forgot-submit" type="submit">Send reset link</button>
    <p id="forgot-done" role="status" hidden>If an account exists for that address, a reset link is on its way. The link opens the reset page of HOI4 Agentic Setup.</p>
    <p><a href="#signin" data-view="signin">Back to sign in</a></p>
  </form>

  <section id="signed-in" hidden>
    <h1>You are signed in</h1>
    <p>Signed in as <strong id="signed-in-email"></strong>.</p>
    <p id="signed-in-verify" hidden>Your email address is not verified yet.
      <button id="resend-verification" type="button">Send the link again</button></p> <!-- both optional -->
    <button id="signout" type="button">Sign out</button>
  </section>
</main>
<script src="/src/signin.js" defer></script>
</body>
```

Details the script relies on:

- `novalidate` on the forms lets the script show its own plain messages. Drop it if you prefer browser bubbles.
- `#signin-status` holds the "Accounts open soon" line, "Signing in...", and similar short notes. Keep it outside the forms so it stays visible when they are disabled.
- Hooks for styling: `body[data-accounts]` is `checking`, `up` or `down`. `body[data-view]` is `signin`, `signup`, `forgot` or `signed-in`. Links with `data-view` get `aria-current="page"` when they point at the visible panel. Busy forms get `aria-busy="true"`, and disabled-by-outage forms `aria-disabled="true"`.
- Hash links: `#create-account` opens sign-up and `#forgot` opens reset. `#signin` or no hash opens sign-in. The script updates the hash with `replaceState` on a `data-view` click.
- `?error=github_...` on the page URL shows a message in `#signin-error` (see GitHub below).

## API contract

Base `https://api.hoi4factory.app`, every route under `/api/v1` (`API_PREFIX` in `crates/accounts/src/lib.rs`, nested in `crates/server/src/accounts_only.rs`). Requests use `credentials: 'include'`. Bodies are `application/json` and reject unknown fields (`deny_unknown_fields`), so send only the fields listed.

| Call | Request body | Success |
|---|---|---|
| `GET /auth/me` | none | 200 `{"account": Account}`. Signed out: 401 `unauthenticated` |
| `POST /auth/signup` | `{"email","password"}` (optional `display_name`) | 201 `{"account","verification_email_sent": bool}` and a session cookie. The new account is signed in at once |
| `POST /auth/signin` | `{"email","password"}` | 200 `{"account"}` and a session cookie |
| `POST /auth/signout` | none | 204, cookie cleared. Idempotent |
| `POST /auth/password-reset/request` | `{"email"}` | 202 `{"status":"ok"}`, always, whether or not the address has an account |
| `POST /auth/password-reset/confirm` | `{"token","new_password"}` | 200 `{"status":"password_changed"}`. Used by /setup/, not this page |
| `POST /auth/verify-email` | `{"token"}` | 200 `{"account"}`. Used by /setup/, not this page |
| `POST /auth/resend-verification` | none, needs the session | 202 `{"sent","already_verified"}` |

`Account` is `{id, email, email_verified, display_name, github_linked, has_password, created_at}`.

Session: cookie `hf_session`, HttpOnly, `SameSite=Lax`, `Path=/`, Secure outside development. The page and the API are same-site (`hoi4factory.app` and `api.hoi4factory.app`), so Lax sends it on cross-origin fetches with credentials.

Errors: any non-2xx answer has `{"error": {"code","message","retry_class","affected_ids","evidence_refs"}}`. `affected_ids.field` names the field for password and email problems. Codes the page handles:

| Status and code | Meaning | Page message |
|---|---|---|
| 401 `invalid_credentials` | wrong email or password (same answer for unknown email) | "That email address or password is not correct." |
| 403 `account_disabled` | account disabled | disabled message |
| 403 `signup_closed` | sign-up allow-list refuses this address | "Sign-up is invite-only for now..." |
| 403 `origin_not_allowed` | Origin header not in the allowed list | reload message |
| 400 `invalid_request` | bad email, password under 10 or over 256 characters | server message shown as is |
| 409 `email_taken` | address already registered | "An account with this email address already exists" |
| 429 `rate_limited` | per IP and per email limits | "Too many attempts. Wait a minute..." |
| 503 `mail_unavailable` | no mail transport, reset cannot work | "Password reset is not available yet." |
| 5xx `internal` | server fault | "Something went wrong on our side." |

`email_not_verified` (403) is never returned by sign-in. It gates other features, so the page only keeps a message for it.

CSRF: `origin_guard` in `crates/accounts/src/http/mod.rs` refuses a state-changing request (not GET, HEAD, OPTIONS) whose `Origin` is not `FACTORY_PUBLIC_URL` or listed in `FACTORY_ALLOWED_ORIGINS`, and one with no Origin whose `Sec-Fetch-Site` is `cross-site`. The browser sets Origin itself, so the page needs nothing extra, but `https://hoi4factory.app` must be in `FACTORY_ALLOWED_ORIGINS`.

CORS: the server's `cors_layer` (`crates/server/src/hardening.rs`) allows only the configured origins, with credentials, methods GET POST PUT PATCH DELETE, headers `Content-Type`, `Authorization` and the request id header. A JSON POST triggers a preflight, which that layer answers. `Retry-After` is not exposed to browsers, so the page cannot show a wait time.

## Uncertain

- GitHub sign-in is not wired into the markup. `GET /auth/github/start` redirects to GitHub, and the callback ends with a relative redirect: `/signin?error=github_<code>` on failure and `post_login_redirect` (default `/`) on success. Those are relative to the API host, so as written they land on `api.hoi4factory.app/signin` and `/`. Set `FACTORY_POST_LOGIN_REDIRECT` to an absolute `https://hoi4factory.app/...` URL, and make the failure redirect absolute, before adding a GitHub button. The page already shows `?error=github_*` messages.
- A Cloudflare 530 or tunnel failure carries no CORS headers, so the browser reports it as a network error. The page treats that and any 5xx on `me` the same: accounts are down.
- After a sign-in the page only shows the signed-in panel. It does not redirect, and it does not know where /setup/ expects the user to go next.
- Verification and reset mail links point to `/setup/?verify_token=` and `/setup/?reset_token=` per the brief. The service builds them from `FACTORY_VERIFY_LINK` and `FACTORY_RESET_LINK` templates holding `{token}`, so those must be set to that shape.
- The client length check for sign-up uses 10 characters, mirroring `MIN_PASSWORD_CHARS` in `crates/accounts/src/password.rs`. The server stays the authority.
