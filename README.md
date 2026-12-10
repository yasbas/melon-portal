# Melon Portal

An open-source Laravel app for selling software directly: support tickets and license keys in one place.

I'm building it in public for my own plugin business, [WPMelon](https://wpmelon.com). The goal is to move WPMelon's support and licensing onto it once it works end to end.

## Status

**Admins can create licenses and plugins can activate them; nothing else yet.** Login works, admins can list and create licenses, and there's a JSON API for plugins to activate, check and deactivate a license ([`docs/api-v1.md`](docs/api-v1.md)). The tests pass on SQLite, MySQL and Postgres, licensing is now a separate module that can be left out, and there's a Docker image. Customers don't see their licenses yet, and it only runs locally. I'm running a spike until Sun 20 Dec 2026 to decide whether Laravel Rust can carry the portal (see [`docs/decisions/0002-laravel-rust.md`](docs/decisions/0002-laravel-rust.md)). What works and what breaks goes in [`docs/spike-log.md`](docs/spike-log.md).

## What it is meant to cover

Planned, not built:

- **Helpdesk:** customers open tickets, I answer them, history stays in one place.
- **Licensing:** license keys for plugins, with activation checks from the plugin side.

The scope will get more precise as I build. Each bigger choice gets a short note in [`docs/decisions`](docs/decisions).

## Stack

- [Laravel Rust](https://laravel.com/rust/docs) 0.3.0 (beta, pinned to an exact version)
- Inertia + React + TypeScript + Tailwind
- A Docker image (`Dockerfile`) that runs in well under 1 GB of memory; see the spike log for measurements.
- Split into modules: `modules/core` (users, customers, products) and `modules/licensing`. See [`docs/decisions/0003-modules.md`](docs/decisions/0003-modules.md).
- SQLite for local development. CI runs every test on SQLite, MySQL 8.4 and Postgres 17. The production database isn't decided yet; the spike log has a recommendation.

## Run it locally

You need Rust 1.99 or later, Node.js 22.18+ or 24.11+ (what the frontend tooling asks for) and the `laravel` CLI.

```sh
git clone https://github.com/yasbas/melon-portal.git
cd melon-portal
cp .env.example .env
npm ci
laravel key:generate
laravel migrate
laravel user:create-admin
laravel dev
```

`laravel user:create-admin` asks for a name, an email and a password (you can pass `--name` and `--email`). The password is always asked for, so run it in a terminal. There is no public sign-up: customer accounts will come from purchases later.

To fill your local database with demo data (a customer login `customer@example.com` / `password`, two products and three licenses: one lifetime, one expired, one suspended), run:

```sh
laravel db:seed
```

or start over with `laravel migrate:fresh --seed`, which deletes everything in the local database first, including your admin. The demo seeders refuse to run when `APP_ENV=production`.

Then open http://127.0.0.1:8000/login. Run the checks with:

```sh
cargo test --workspace
npm run check
```

To build without the licensing module: `cargo build --no-default-features`.

## Run it with Docker

The `Dockerfile` builds the frontend and the app, and makes a small image with only what the app needs to run. Building it takes a few minutes; running it doesn't need Rust or Node.

```sh
docker build -t melon-portal .

# A key for encrypting sessions and cookies. Generate it once and keep it.
docker run --rm melon-portal /app/melon-portal key:generate --show

docker run -d --name melon-portal -p 8000:8000 \
  -e APP_KEY=base64:... \
  -e APP_URL=http://localhost:8000 \
  -v melon-data:/app/storage/app \
  melon-portal

docker exec melon-portal /app/melon-portal migrate --force
docker exec -it melon-portal /app/melon-portal user:create-admin
```

Settings, passed with `-e`:

| Variable | Default in the image | Notes |
| --- | --- | --- |
| `APP_KEY` | none | Required. From `key:generate --show`. |
| `APP_URL` | none | The address people use. The app only answers requests for this host. |
| `DB_CONNECTION` | `sqlite` | `sqlite`, `mysql` or `postgres`. |
| `DATABASE_URL` | `sqlite://storage/app/database.sqlite?mode=rwc` | For example `postgres://user:pass@db:5432/portal`. With SQLite, keep `/app/storage/app` on a volume. |
| `SERVER_PORT` | `8000` | The app listens on all interfaces inside the container. |
| `APP_ENV` / `APP_DEBUG` | `production` / `false` | |

The health check is `GET /up`, which answers `200` once the app has started. The image has no `curl`, so point your host's or load balancer's health check at it from outside the container.


## Built with AI agents

A lot of the code will be written with AI coding agents. I log which agent did what, what it cost and what I had to fix in [`docs/agent-log.md`](docs/agent-log.md).

## Follow along

- X: [@yasbas](https://x.com/yasbas)
- YouTube: [@YasBuilds](https://www.youtube.com/@YasBuilds)
- Notes: [yasg.dev](https://yasg.dev)

## License

AGPL-3.0. See [LICENSE](LICENSE).
