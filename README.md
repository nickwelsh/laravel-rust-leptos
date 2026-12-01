<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Folio

Folio is a private task notebook built with Laravel for Rust, Inertia, and Leptos. Open `/` to sign in or create an account. Each account has its own PostgreSQL-backed list. Add a task with Enter, edit it with the pencil or a double-click, and press Enter or leave the field to save. Escape cancels an edit. Saving an empty title removes the task. The filters, checkboxes, and bulk actions follow TodoMVC conventions.

### Run locally

With the Laravel server configured for PostgreSQL, run the following commands.

```sh
rustup target add wasm32-unknown-unknown
npm ci
cargo run -- migrate
npm run dev
```

Vite rebuilds the WebAssembly module when the Leptos source changes. To preview production assets, run `npm run build` and then `cargo run`. The original Laravel welcome screen is available at `/welcome`.

### Where the code lives

| Path | Responsibility |
| --- | --- |
| `src/http/handlers/{sessions,registrations}.rs` | Laravel signs users in and out, validates registration, and hashes passwords. |
| `src/http/handlers/{todos,completed_todos}.rs` | Read and update the signed-in user's list and handle bulk operations. |
| `resources/leptos/src/pages/auth/` | The login and registration pages each own their props and render function. Both use the form layout in `form.rs`. |
| `resources/leptos/src/pages/todos.rs` | The task page owns its props, task rows, filters, and Leptos view. |
| `resources/leptos/src/components.rs` | Shared Rust builder controls. Styling draws on [shadcn/ui](https://github.com/shadcn-ui/ui/tree/main/apps/v4/registry/new-york-v4/ui). |
| `crates/inertia-leptos/` | A local Rust crate and companion npm package that mount Leptos pages, submit forms through Inertia, and refresh page props. |

The Laravel server imports page names and props from the `app-pages` crate via a local path dependency. The browser compiles that same crate to WebAssembly with its Leptos render functions enabled. On the first visit, `resources/js/leptos.ts` starts Inertia and `resources/leptos/src/lib.rs` maps the page name sent by Laravel to a Rust render function.

### Tests

Run `cargo test --workspace` for the native tests. For Playwright, create a separate PostgreSQL database named `folio_browser_test` on localhost or set `BROWSER_DATABASE_URL` to a dedicated test database. The suite applies migrations there and creates test accounts.

```sh
npm run build
npx playwright install --only-shell chromium
npm run test:browser
```

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

If you discover a security vulnerability within Laravel, please send an e-mail to Taylor Otwell via [taylor@laravel.com](mailto:taylor@laravel.com). All security vulnerabilities will be promptly addressed.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
