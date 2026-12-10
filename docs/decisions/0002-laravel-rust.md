# 0002: Laravel Rust

Date: 2026-12-01

## Decision

Build the portal on Laravel Rust (beta, 0.3.0 at the time of the scaffold), behind a spike with a go/no-go on Sun 20 Dec 2026. If it's a no-go, the fallback is PHP Laravel.

## Why

Laravel Rust is new. Building a real app on it in public, early, has first-mover value for the build-in-public story.

That goes against my own advice. When I tested it with a helpdesk app, my conclusion was to wait for 1.0 before using it for business-critical apps. The portal will become business-critical once WPMelon moves onto it. So I'm not committing blindly: the spike has to pass first.

Go criteria for 20 Dec:

- The app runs.
- Admin and customer login works.
- CI is green.
- A licenses model has tests.
- No agent task left me debugging Rust for more than about an hour.

If any of these fail, I switch to PHP Laravel. Progress and problems go in [`../spike-log.md`](../spike-log.md).

## What I gave up

PHP Laravel is stable and has a huge ecosystem. With the beta I accept breaking changes before 1.0, fewer packages and answers online, and a Rust compile step in every change. If the spike fails, the time spent on it is gone.

## Update 2026-12-09

All five criteria passed on 9 Dec, in about 22 minutes of agent time. That says the criteria were too easy, not that the question is settled. Each step so far was close to an example in the framework docs.

So for 20 Dec I'm adding harder criteria:

- An admin can create a license through a form with validation.
- A plugin can activate and validate a license through a JSON API, with site limits enforced.
- The test suite passes on MySQL or Postgres, not only SQLite.
- I understand what each part of the code does, the tests cover the cases I know from real customers, and an agent can change the code reliably. (Reworded 2026-12-10. I don't write Rust; I build through AI agents, so "I've read the code and would maintain it" was the wrong test. Steps 7.1 to 7.8 are the evidence for the last part.)
- A module with its own tables, routes, React pages and tests can be added as a crate and switched on with one or two lines, without editing core code. (Added 2026-12-10. The portal is open source, and I want people, me included, to add modules like a feedback board, saved replies or coupons.)

The go/no-go date stays Sun 20 Dec. The fallback is still PHP Laravel.

## Update 2026-12-10

A known cost of the Rust choice: self-hosting needs a VPS, a container host or Laravel Cloud. Typical shared hosting only runs PHP per request and can't run a server process that stays up, which is what this app is. PHP Laravel can run on many shared hosts. The hosted version I left open in 0001 would cover people who can't self-host.

Running the app itself is light (see spike step 7.9 for numbers on a 1 GB Linux machine), so it doesn't need a big server. Building it does, which is why releases should ship as a ready-made image.
