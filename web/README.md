# WikiRecap website

Laravel for Rust with an Inertia + React + TypeScript + Tailwind frontend. The rules of the whole project are in `../CONTRIBUTING.md`; how the site looks is in `../docs/design.md`, how the UI is built and tested in `../docs/frontend.md`, how its parts connect in `../docs/architecture.md`.

Visitors only read. There are no logins, forms, sessions, queued jobs or events, and no page sets a cookie. The only address that takes something in is `POST /api/import/{month}/{lang}`, for the monthly run (`../docs/architecture.md`, "Access"). Only the watcher sends e-mail.

## Project layout

- `src/app.rs` — Application configuration, migrations, error reports, routing and middleware.
- `src/routes/` — `web.rs` has the routes of the public site, `api.rs` the address the monthly run sends months to. The health check `/up` is in `app.rs`.
- `src/http/handlers/` — Request handlers by resource; what several pages share is in `shared.rs`.
- `src/http/middleware/` — Application middleware.
- `src/models/` — The database models `Month` and `Story`. The other tables have no model (`../docs/architecture.md`, "Stored data").
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands: `month:import`, `month:publish`, `month:hold`, `views:import`, `months:watch`, `months:check`.
- `src/imports.rs` — How a month and its views are stored, for the commands and for the monthly run.
- `src/watch/` — Finds a new month at Wikimedia, starts the monthly run and tells by e-mail how it ended (`../docs/architecture.md`, "The watcher").
- `src/languages.rs` — The one list of languages the site can show.
- `src/stories.rs`, `src/years.rs`, `src/calendar.rs`, `src/pictures.rs`, `src/plain.rs` — Stories after the review, the year, months and years as text, pictures for link previews, pages without scripts.
- `database/migrations/` — Database migrations.
- `resources/js/pages/` — Inertia page components; the rest of the UI is beside them in `resources/js/`.
- `resources/js/generated/` — TypeScript types of what the server sends, made by `ts-rs` from the Rust structs. Never edit them: after a change of a struct `tests/page_types.rs` fails once and writes them again. Add a new page to that test.
- `resources/views/` — HTML around the pages, plain pages, error pages and sitemaps.
- `tests/` — Rust tests (`#[laravel::test]`).
- `e2e/` — Browser tests (Playwright).

## Commands

Everything runs in Docker, never on the host. Run these from the root of the repository; `task --list` shows the rest.

- Start the container and the database: `task web:up`; in a fresh copy then `task web:setup`
- Run the site at http://localhost:8300: `task web:dev`
- All checks, before every commit: `task web:check`
- Browser tests: `task web:browser`
- Say what a check for new months would do, without doing it: `task web:months`
- Migrate the development database: `task web:migrate`
- One Rust test: `docker compose exec -T web cargo test --locked months`
- Format: `docker compose exec -T web cargo fmt` and `docker compose exec -T web npm run check:fix`
- Other app commands: `docker compose exec -T web laravel <command>` (e.g. `route:list`, `list`)

## Conventions

- Read the docs of the installed `laravel-rust` version first. Never guess its APIs from Laravel PHP or other Rust frameworks.
- Look at the files beside yours and follow their patterns. Create new folders sparingly, and group small things of one domain in one file.
- Keep handlers lean, with the standard actions (`index`, `show`, `store` and so on). What does not fit those gets a handler module of its own, not a custom action.
- Clear names, short functions, shallow structure; no layers added in advance. The style of the Rust code is in `../docs/rust.md`, "Style".
- Test what the app does, over HTTP (`app.get`, `app.post`) and with the framework's fakes; test commands and scheduled code directly. Do not test the framework.
