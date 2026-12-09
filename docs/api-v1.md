# License API v1

The JSON API that WordPress plugins call to activate and check a license. This is our own v1 design. A compatibility layer for the old License Manager endpoints will come later and reuse the same rules (`src/actions/licensing.rs`).

Base URL: `https://<portal>/api/v1`. All endpoints are `POST`, take a JSON body and return JSON. Send `Content-Type: application/json` and `Accept: application/json`. There is no session, cookie or CSRF token; the license key is the credential.

## Endpoints

| Endpoint | Body | What it does |
| --- | --- | --- |
| `POST /api/v1/licenses/activate` | `license_key`, `product_slug`, `site_url` | Activates the license on the site. Activating a site that is already active is fine and doesn't use another slot. |
| `POST /api/v1/licenses/deactivate` | `license_key`, `site_url` | Removes the site's activation and frees its slot. Works for expired or suspended licenses too, so customers can clean up. |
| `POST /api/v1/licenses/check` | `license_key`, `product_slug`, `site_url` | Says whether the license is valid on this site and records the time of the check (`last_checked_at`). |

### Fields

| Field | Rules |
| --- | --- |
| `license_key` | Required, up to 64 characters. Case doesn't matter (`melon-…` works). |
| `product_slug` | Required, up to 255 characters. Must be the product the license is for. |
| `site_url` | Required, up to 255 characters, must contain a host. Stored and compared normalized: lowercase, no scheme, no `www.`, no trailing slash, query and fragment dropped, path kept. So `https://www.Example.com/` and `example.com` are the same site, and `example.com/blog` is a different one (WordPress in a subfolder). |

### Success response (HTTP 200)

```json
{ "valid": true, "status": "active", "expires_at": "2027-12-31T23:59:59.999999Z", "site_limit": 3, "activations_used": 1, "activated": true }
```

| Field | Meaning |
| --- | --- |
| `valid` | `true` when the license is active and not past its expiry date. |
| `status` | `active`, `suspended`, `expired` or `revoked`. A license past its expiry date reports `expired` whatever its stored status. |
| `expires_at` | ISO 8601 in UTC, or `null` for a lifetime license. |
| `site_limit` | How many sites the license may be active on. |
| `activations_used` | How many sites it is active on now. |
| `activated` | Whether the license is active on the `site_url` you sent (after the call). |

Responses never contain customer names, emails or other customer data.

### Errors

```json
{ "valid": false, "error": "site_limit_reached", "message": "This license is already active on the maximum number of sites." }
```

| `error` | HTTP | When | Endpoints |
| --- | --- | --- | --- |
| `invalid_key` | 404 | No license has this key. | all |
| `product_mismatch` | 403 | The key belongs to another product. | activate, check |
| `expired` | 403 | The license is past its expiry date or marked expired. | activate, check |
| `suspended` | 403 | The license is suspended. | activate, check |
| `revoked` | 403 | The license is revoked. | activate, check |
| `site_limit_reached` | 409 | Every slot is taken by other sites. | activate |
| `not_activated` | 404 | The license isn't active on this site. | check, deactivate |

Checks run in this order: key, product, status, then the site. So a suspended license reports `suspended` even on a site where it isn't activated.

Other responses:

| HTTP | When |
| --- | --- |
| 422 | Missing or malformed input. Laravel's standard validation body: `{"message": "...", "errors": {"field": ["..."]}}`. |
| 429 | Too many requests from this IP address. Limit: `LICENSE_API_RATE_LIMIT` per minute (default 60). The response carries an `X-RateLimit-Remaining` header. |

## Site limit and concurrency

Activation runs in a database transaction that first writes to the license row (`UPDATE licenses SET id = id WHERE id = ?`). On PostgreSQL and MySQL that holds the row lock until the transaction ends; on SQLite it takes the database's single write lock. Concurrent activations of the same license therefore run one after another, each counting the existing activations before inserting. `unique(license_id, site_url)` stops the same site being stored twice.

How it was checked (spike 7.7, `scripts/site-limit-race.sh`): 10 rounds of 30 simultaneous activations for 30 different sites, against a license with `site_limit` 1, through the real HTTP API.

- With the lock, every round on SQLite, MySQL 8.4 and Postgres 17 allowed exactly one activation; the other 29 got `409`. CI runs this on all three databases.
- With the lock removed, MySQL let 4–10 activations through per round and Postgres 3–10, so the test catches a missing lock. SQLite allowed one either way, because it only ever runs one write at a time.

## Real run (9 Dec 2026)

Commands and the responses they actually returned, against `laravel dev` on a Mac with the demo seeder (`laravel migrate:fresh --seed`). License 1 is a lifetime license for `demo-plugin` with a site limit of 1; license 2 expired on 8 Dec; license 3 is suspended.

**1. Activate (lifetime license, site limit 1)**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/activate -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-NDHUW-49547-ERPUP-S7G5T","product_slug":"demo-plugin","site_url":"https://www.example.com/"}'
```

```text
{"valid":true,"status":"active","expires_at":null,"site_limit":1,"activations_used":1,"activated":true}
HTTP 200
```

**2. Activate the same site again (idempotent)**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/activate -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-NDHUW-49547-ERPUP-S7G5T","product_slug":"demo-plugin","site_url":"http://example.com"}'
```

```text
{"valid":true,"status":"active","expires_at":null,"site_limit":1,"activations_used":1,"activated":true}
HTTP 200
```

**3. Check**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/check -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-NDHUW-49547-ERPUP-S7G5T","product_slug":"demo-plugin","site_url":"example.com"}'
```

```text
{"valid":true,"status":"active","expires_at":null,"site_limit":1,"activations_used":1,"activated":true}
HTTP 200
```

**4. Activate a second site (site limit reached)**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/activate -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-NDHUW-49547-ERPUP-S7G5T","product_slug":"demo-plugin","site_url":"https://second.example.com"}'
```

```text
{"valid":false,"error":"site_limit_reached","message":"This license is already active on the maximum number of sites."}
HTTP 409
```

**5. Check a site that isn't activated**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/check -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-NDHUW-49547-ERPUP-S7G5T","product_slug":"demo-plugin","site_url":"https://second.example.com"}'
```

```text
{"valid":false,"error":"not_activated","message":"This license is not active on this site."}
HTTP 404
```

**6. Deactivate**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/deactivate -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-NDHUW-49547-ERPUP-S7G5T","site_url":"https://www.example.com"}'
```

```text
{"valid":true,"status":"active","expires_at":null,"site_limit":1,"activations_used":0,"activated":false}
HTTP 200
```

**7. Expired license**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/activate -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-SMGUK-VHSF2-VR44K-VJ7FZ","product_slug":"demo-add-on","site_url":"https://example.com"}'
```

```text
{"valid":false,"error":"expired","message":"This license has expired."}
HTTP 403
```

**8. Suspended license**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/check -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-NTMAE-HUBBQ-3UPGP-YZ24G","product_slug":"demo-plugin","site_url":"https://example.com"}'
```

```text
{"valid":false,"error":"suspended","message":"This license is suspended."}
HTTP 403
```

**9. Wrong product**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/activate -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-NDHUW-49547-ERPUP-S7G5T","product_slug":"demo-add-on","site_url":"https://example.com"}'
```

```text
{"valid":false,"error":"product_mismatch","message":"This license key is for a different product."}
HTTP 403
```

**10. Unknown key**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/activate -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-AAAAA-BBBBB-CCCCC-DDDDD","product_slug":"demo-plugin","site_url":"https://example.com"}'
```

```text
{"valid":false,"error":"invalid_key","message":"This license key does not exist."}
HTTP 404
```

**11. Missing fields**

```sh
curl -s -X POST http://127.0.0.1:8000/api/v1/licenses/activate -H 'Content-Type: application/json' -H 'Accept: application/json' -d '{"license_key":"MELON-NDHUW-49547-ERPUP-S7G5T"}'
```

```text
{"message":"The product slug field is required. (and 1 more error)","errors":{"product_slug":["The product slug field is required."],"site_url":["The site url field is required."]}}
HTTP 422
```
