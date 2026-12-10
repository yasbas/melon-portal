# 0003: Modules

Date: 2026-12-10

## Decision

The portal is split into modules. Each module is a Rust crate in `modules/`, with its own tables, routes, React pages and tests. Licensing is the first one (`modules/licensing`). Shared models (users, customers, products) live in `modules/core`. The app in the repo root keeps login, the shell pages (welcome, admin dashboard, account) and the frontend build.

## Why

The portal is open source. I want people, me included, to add things like a feedback board, saved replies or coupons without changing the core, and to leave out what they don't need.

## What a module is

A crate with a service provider. The provider registers the module's migrations, routes, settings and console commands. A module may also have:

- React pages in `modules/<name>/resources/js/pages/<name>/...`. Their Inertia names start with the module's name, like `licensing/admin/licenses/Index`.
- Links for the admin menu, listed in its `MODULE` constant.
- Its own tests in `modules/<name>/tests`, run against a small test app with only core and the module.

## How to add a module

1. Put the crate in `modules/<name>` (depend on `melon-core` for users, customers and products).
2. In the root `Cargo.toml`: add the crate as an optional dependency and a feature for it (3 lines).
3. In `src/app.rs`: register its service provider (2 lines).
4. In `src/modules.rs`: add its `MODULE` (2 lines).
5. Optional: call its demo seeder from `database/seeders/mod.rs`.

That's about 7 lines in core files per module. The frontend needs no change for a module inside `modules/`: the page resolver, Vite, TypeScript and Tailwind already look there.

## What I gave up

**Modules are compiled in.** Adding, removing or updating a module means rebuilding the app. There is no WordPress-style "upload a zip and activate". Modules that are compiled in can be switched off with their Cargo feature, which also means a rebuild. Self-hosters either build from source or use a build that already has the modules they want.

**A module's frontend has to live in the repo.** The frontend build only finds pages under `modules/*`. A module published somewhere else (for example on crates.io) would have to be copied into `modules/` to get its pages built.

**Core can't point at modules.** Core models can't have relationships to module tables, because core doesn't know the module exists. Licensing adds `customer.licenses()` as a query instead, which can't be eager-loaded like a real relationship.

## Update 2026-12-10

**AI agents remove the Rust barrier.** I don't write Rust and still built this project with an agent. The same goes for adding a module: anyone with Claude Code or Codex can write one. What's left is the build and deploy step. Someone needs a Rust toolchain or CI to build the app, and keeping a portal up to date with copied-in modules means merging upstream changes.

**Plan for official releases:** ship a ready-made image (Docker) with all official modules compiled in, and let admins switch each module on or off in a setting. Then installing a module is a click, not a build. Only third-party modules would still need a rebuild. The on/off setting is a plan; it isn't built yet (the switch today is a Cargo feature).

## What a third-party module author has to touch today

- Their own crate in `modules/<name>`, using the page naming rule above.
- The ~7 lines in `Cargo.toml`, `src/app.rs` and `src/modules.rs`.
- Nothing else in the frontend.

Known limits found in spike step 7.8:
- `db:seed <name>` can't find a module's seeder, so the app's default seeder has to call it.
- A module's tests can't mark a login page, so the "guests are sent to /login" check stays in the app's tests.
- A module's tests need a tiny root view of their own, because the real one lives in the app.
