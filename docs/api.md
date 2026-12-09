[//]: # ( ---------------------------------------------------------------------- )
[//]: # (+ Authors: 	Ran# <ran.hash@proton.me> )
[//]: # (+ Created: 	2026/11/29 16:33:05.385572 )
[//]: # (+ Revised: 	2026/11/29 22:38:41.732539 )
[//]: # ( ---------------------------------------------------------------------- )

# Orin account service API

JSON over HTTP. Every route but `/healthz` is under `/v1`. Request bodies are JSON
(`Content-Type: application/json`) of at most 16 KiB, except a picture (a PNG of at most 128 KiB) and preferences
(at most 32 KiB). Times are RFC 3339 in UTC.

## Errors

Every error has the same shape, with a `snake_case` code to act on and a sentence to show:

```json
{"error": {"code": "wrong_credentials", "message": "The username or password is wrong."}}
```

| Status | Code | When |
|---|---|---|
| 400 | `bad_request` | The body is JSON but not the expected fields |
| 401 | `missing_token` | The route needs `Authorization: Bearer <token>` and has none |
| 401 | `invalid_token` | The token is unknown, malformed or past its 180 days |
| 401 | `wrong_credentials` | Wrong username, password or recovery code (never says which) |
| 403 | `registration_closed` | The server holds its maximum of accounts |
| 404 | `not_found` | No such route |
| 404 | `no_picture` | The account has no picture |
| 405 | `method_not_allowed` | The route exists, the method doesn't |
| 409 | `username_taken` | Registering a name that exists |
| 412 | `preferences_changed` | `If-Match` names an old revision; the answer carries `current` |
| 415 | `not_png` | A picture that isn't a PNG, or sent without `Content-Type: image/png` |
| 422 | `wrong_size` | A picture that isn't exactly 256 x 256 |
| 422 | `bad_display_name` | Not 1 to 40 characters after trimming, or holding control characters |
| 422 | `not_an_object` | Preferences that aren't a JSON object |
| 428 | `revision_required` | Saving preferences without `If-Match` |
| 413 | `too_large` | The body is over the route's limit |
| 415 | `not_json` | The body isn't `application/json` |
| 422 | `bad_username` | Not 3 to 32 of `a-z 0-9 _ -` starting with a letter (after lower-casing) |
| 422 | `weak_password` | Not 10 to 128 characters, or equal to the username |
| 422 | `bad_device_name` | Not 1 to 64 characters after trimming, or holding control characters |
| 429 | `too_many_attempts` | A rate limit; `Retry-After` says how many seconds to wait |
| 500 | `internal` | A fault on the server (logged) |
| 503 | `busy` | Too many password checks waiting; try again in a moment |
| 503 | `unavailable` | The database doesn't answer |

## Objects

**Account**

```json
{"username": "ran", "display_name": null, "created_at": "2026-11-29T10:00:00Z", "picture_revision": null}
```

`display_name` is `null` until set; show the username then. `picture_revision` is `null` without a picture.

**Session**

```json
{"device_name": "Laptop", "created_at": "…", "last_used_at": "…", "current": true}
```

`last_used_at` is written at most once a day. A session ends 180 days after its last use.

## Routes

### `GET /healthz`

200 with an empty body while the database answers; 503 `unavailable` otherwise.

### `POST /v1/accounts`: register

`{"username", "password", "device_name"}` → 201 `{"token", "recovery_code", "account"}`.

The username is lower-cased. The recovery code is 8 groups of 4 characters (`ABCD-EFGH-…`), shown once: without
email it is the only way back in. Errors: `bad_username`, `weak_password`, `bad_device_name`, `username_taken`,
`registration_closed`, 429 after 5 new accounts from one address in a day.

### `POST /v1/sessions`: sign in

`{"username", "password", "device_name"}` → 201 `{"token", "account"}`.

A wrong password and an unknown username both give 401 `wrong_credentials` after the same work. After 5 failures for
a name, or 20 from an address, in 15 minutes: 429 with `Retry-After`. A success clears the name's failures.

### `DELETE /v1/sessions/current`: sign out

Bearer → 204. The token stops working.

### `GET /v1/sessions`: signed-in devices

Bearer → 200 `{"sessions": [Session, …]}`, oldest first; `current` marks the one asking.

### `DELETE /v1/sessions`: sign out the other devices

Bearer → 204. Every session of the account but this one ends.

### `POST /v1/accounts/recover`: recover with the code

`{"username", "recovery_code", "new_password", "device_name"}` → 200 `{"token", "recovery_code", "account"}`.

The code is read in any case, with or without dashes or spaces. The answer's code replaces the old one, which stops
working; every other session ends. A wrong code, an unknown name or a code that isn't one: 401 `wrong_credentials`,
counted like a failed sign-in. `weak_password` for the new password.

### `GET /v1/account`

Bearer → 200 Account.

### `PUT /v1/account/password`

Bearer, `{"current_password", "new_password"}` → 204; every other session ends. A wrong current password: 401
`wrong_credentials`, counted like a failed sign-in.

### `DELETE /v1/account`

Bearer, `{"password"}` → 204. The account and every row of it are deleted.

### `PATCH /v1/account`: display name

Bearer, `{"display_name": "Ran"}` → 200 Account. `null` clears it, so the username shows again.

### `PUT /v1/account/picture`

Bearer, `Content-Type: image/png`, the PNG as the body: exactly 256 x 256, at most 128 KiB → 200 Account with a new
`picture_revision`. The app crops, resizes and re-encodes the picture; the server only checks it, reading the size
from the header before decoding. Errors: 413 `too_large`, 415 `not_png`, 422 `wrong_size`.

### `GET /v1/account/picture`

Bearer → 200 the PNG, with `ETag: "<picture_revision>"`. `If-None-Match` with that tag → 304. No picture → 404
`no_picture`. Only the account's own sessions can read it.

### `DELETE /v1/account/picture`

Bearer → 204. A later upload gets a higher revision, so a cached copy is never taken as current.

### `GET /v1/preferences`

Bearer → 200 `{"revision": 3, "document": {…}}`; `{"revision": 0, "document": null}` before anything was saved.

### `PUT /v1/preferences`

Bearer, `If-Match: <revision>` (quoted or not), a JSON object of at most 32 KiB → 200 `{"revision": 4}`, one higher.
The server checks only the size and that it is an object, so a new preference in Orin needs no server release.

When another device saved first, 412 with what it saved, so the app can merge without asking again:

```json
{"error": {"code": "preferences_changed", "message": "…"}, "current": {"revision": 4, "document": {…}}}
```

No `If-Match` → 428 `revision_required`; not an object → 422 `not_an_object`; too large → 413 `too_large`.

### `DELETE /v1/preferences`

Bearer → 204. The document becomes `null` and the revision rises.

## Contract files

`contract/*.json` holds one golden request and answer per case. In a request, `<token>` and `<recovery_code>` stand
for a registered account's, `png: [width, height]` sends a PNG of that size and `if_match` the `If-Match` header; in an
answer, `<token>`, `<recovery_code>`, `<timestamp>`, `<etag>` and `<integer>` match any value of that shape. The service's tests replay every file; Orin copies the folder and checks its client against it.
