# Laravel Starter Kit for Leptos

A Laravel for Rust and Inertia application modeled on the [team-enabled Laravel React starter kit](https://github.com/laravel/react-starter-kit/tree/teams). The screens are written in Rust. Registration creates a personal team and sends a signed verification link. Settings cover profile, password, two-factor authentication, recovery codes, passkeys, appearance, team membership and invitations.

## Run locally

On a fresh checkout, copy `.env.example` to `.env`. Configure PostgreSQL in `.env`, set `APP_URL=http://localhost:8000`, and generate an application key with `cargo run -- key:generate` on first setup.

```sh
rustup target add wasm32-unknown-unknown
npm ci
cargo run -- migrate
npm run dev
```

In an Amp orb, start at `cargo run -- migrate`. Orb setup installs the toolchain and locked dependencies; activation prepares `.env`, PostgreSQL, and a separate browser-test database. The first build still compiles the app.

Open [localhost:8000](http://localhost:8000). The development command starts Laravel, Vite, and the queue worker. The default log mailer writes verification, reset, and invitation emails to the worker output. Configure a delivery mailer and keep a queue worker running when hosting the app. WebAuthn uses the domain in `APP_URL`. Use localhost in development and a stable HTTPS domain in production.

## Structure

- `resources/leptos/src/pages/` contains one Rust module per screen. Page-specific props live beside their views.
- `resources/leptos/src/components/ui/` contains one module per component family. For example, `card.rs` exports `Card`, `CardHeader`, `CardTitle`, `CardDescription`, `CardContent`, and `CardFooter`.
- `resources/leptos/src/layouts.rs` assembles the authentication, sidebar, and settings layouts.
- Appearance follows the system unless the signed-in user chooses Light or Dark in Settings → Appearance. The choice is saved to their account and never applies to guests.
- `resources/js/starter-kit.ts` connects the browser’s WebAuthn APIs. The local `crates/inertia-leptos` adapter handles navigation and form submissions.
- `src/routes/web.rs` and `src/http/handlers/` contain the Laravel routes, team authorization, and account flows.

## Verification

Run `cargo test --locked` for Laravel feature tests. Run `npm run build` and `npm run test:browser` for the browser suite. The browser tests use a dedicated PostgreSQL database configured by `BROWSER_DATABASE_URL` and a Chromium virtual authenticator. Create an empty database first (the default is `starter_browser_test` on localhost). Run `npx playwright install chromium` or set `CHROMIUM_PATH` to an installed Chromium executable.

The welcome illustration and design tokens are adapted from the official [Laravel React starter kit](https://github.com/laravel/react-starter-kit). Icons are from Lucide.
