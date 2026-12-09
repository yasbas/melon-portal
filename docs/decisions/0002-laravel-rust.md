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
