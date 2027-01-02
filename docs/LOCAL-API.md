# Twitch Miner's local API (for app version 2.6.0)

This is the same API the app's own dashboard uses, documented for scripts and
other apps. It has no version header: a new release may add fields or routes,
never remove or repurpose one without saying so in its release notes. The
version above is the release this page comes with, written when it is
published.

Base URL: wherever the dashboard answers. That is `http://<server>:8080` by default
for the Docker image and the systemd binary (`HOST` / `PORT`), your
`MINER_PUBLIC_URL` behind a reverse proxy. The desktop app answers on a port
of its own (`http://127.0.0.1:8090` by default, the addresses shown in
**App settings › Security & proxy › Local API**), and on the **App settings › Security & proxy › Remote access**
address while that is on.

On the desktop app's own port, only a token signs in (below): the dashboard's
password and its session cookie are refused there. It listens on
`127.0.0.1` for **This computer**, on every network address of the computer
for **The local network**, where it answers only a device of the local
network (a private, link-local or Tailscale address): any other address is
refused with `403 PROXY_NOT_LOCAL`.

The local API answers only while its switch, **App settings › Security & proxy › Local API ›
Local API**, is on, as it is by default. Off, every token is refused as an
unknown route would be (`404 NOT_FOUND`, on every route), its open streams
end and the desktop app closes its port; the dashboard's own sign-in keeps
working. A server's dashboard switches it with
[`POST /api/local-api/switch`](#post-apilocal-apiswitch), the desktop app's
window with its own port controls.

## Authentication

Every request needs one of:

- **The dashboard's own sign-in**, which always counts as **admin** (every
  permission below):
  - its password (chosen at the first visit, or `MINER_PASSWORD`), as the session cookie the sign-in form
    sets (`POST /api/auth`) or as `Authorization: Bearer <password>`;
  - the trusted proxy header (`MINER_AUTH_HEADER`, single sign-on behind a
    reverse proxy) or the Home Assistant app's ingress sign-in: both keep
    working exactly as in 1.x, nothing to migrate.
- **A local API token**: `Authorization: Bearer mkt_…`, created in
  **App settings › Security & proxy › Local API**. Unlimited tokens, each with its own name,
  permissions, expiry (never, 30 days, 90 days, 1 year) and optional IP
  allowlist (addresses or CIDR ranges, IPv4 or IPv6; empty allows any
  address). A token's secret is shown once, at creation: only a keyed hash of
  it is stored, so losing it means creating a new one.

A request with no valid credential gets `401 UNAUTHORIZED`, whatever the
reason (unknown, revoked, expired, or sent from an address outside the
token's allowlist): the answer never tells a guess apart from a real token.
A real token lacking the permission a route or command needs gets
`403 MISSING_PERMISSION` instead. Wrong bearer values are rate-limited like
wrong passwords (five in a row lock that address out for 30 seconds, `429`
with `Retry-After`), but counted separately: a script with a stale token
never locks the owner out of the dashboard.

Tokens and webhooks are the app's own: only the desktop app's window and the
dashboard's own sign-in (above) list, create, change, test or revoke them. A
token gets `403 APP_ONLY` on every route of [Tokens](#get-apilocal-apitokens) and
[Webhooks](#get-apilocal-apiwebhooks), whatever its permissions, `admin` included,
so a stolen token can neither mint itself a successor, revoke yours, nor
send the events to an address of its own. The one exception: a token may
revoke itself (`POST /api/local-api/tokens/revoke-self`). [Moving accounts](#post-apiaccounts-fileexport)
through a file is the app's own too: no token reads or writes an account's sign-in that way.

The address checked against an allowlist is the client's own: the
connecting address, or behind a reverse proxy with `MINER_PUBLIC_URL` the
one the proxy forwards in `X-Forwarded-For` (`MINER_TRUSTED_HOPS`).

## Errors

Every refusal is JSON (`Content-Type: application/json`) with exactly one
field, a stable code, the same on every route:

```json
{ "code": "MISSING_PERMISSION" }
```

Build on the code and the HTTP status, never on a message: there is none, and
no other field is ever added. What a client needs beyond the code comes in
headers: `Retry-After` (seconds) on a `429`. An unknown route, a known one
asked with another method, and any route asked with a token while the local
API is off, answer `404 NOT_FOUND`; a body or a query this API
cannot read (not JSON, too large, another shape, an extra key), and a
websocket route asked without its upgrade, `400 INVALID_REQUEST`. A failure
of the app itself answers its own code with a `5xx` status, never `502` or
`504` (a reverse proxy puts its own page there): an outside service that
fails answers `424`. Every code is a value of `ErrorApiMessage` in
`ui/src/lib/bindings/`.

A success is the resource itself, never wrapped (`{ data }`, `{ ok }`,
`{ status }` around it): a JSON object named by its route, or `204` without
a body when there is nothing to say, never `{}`.

## Permissions

| Permission | Allows |
|---|---|
| `accounts:read` | The whole app state (`GET /api/snapshot`), badges, those an account has on a channel (`GET /api/channels/badges`), the live event stream |
| `accounts:write` | Add accounts, refresh, pause, reorder, change an account's settings (turning on or changing its bets, turning on its community goals, channel points farming over any of them, or the DropsAlerts reward redeemed by itself also needs `points:write`, its auto-claim `drops:write`), read the Steam accounts again (`READ_STEAM_LINKS`, `REFRESH_STEAM_LINK`); needed by every `POST /api/command` |
| `accounts:delete` | Remove an account (`REMOVE_ACCOUNT`) |
| `drops:read` | The Drops catalogue, channel lookups and search |
| `drops:write` | Claim a Drop (`CLAIM_DROP`), turn an account's auto-claim on |
| `points:read` | Channel points statistics and curves, channel points spam balances |
| `points:write` | Spend channel points: channel points spam bursts and channels, turn an account's bets on or change them while on, bet again on a channel its loss limit stopped (`RESUME_BETTING`), turn its community goals on, turn channel points farming on over any of them, turn on the DropsAlerts reward redeemed by itself |
| `points:redeem` | Redeem DropsAlerts' Premium reward by hand (`POST /api/support/redeem`): in no preset but the admin's, tick it yourself |
| `points:delete` | Reserved |
| `settings:read` | Check for updates, preview the notifications, read how the dashboard's pages were left |
| `settings:write` | Change the global settings (`SET_GLOBAL_SETTINGS`) except where the miner connects or sends to (below), sign in to or out of ttv-alerts.com (`CANCEL_ACCOUNT_SIGN_IN`, `SIGN_OUT_ACCOUNT`), your own Steam Web API key (`SET_STEAM_KEY`), unlinking a Steam account on ttv-alerts.com (`UNLINK_STEAM_LINK`) and keeping how the dashboard's pages were left |
| `logs:read` | The journal and its export, technical logs, the request log |
| `admin` | Everything above, plus the proxies and notification targets (changing them, testing them), turning the auto-lock off or lengthening it, unlocking the desktop app (`UNLOCK`) and the dashboard's WebSocket. Never the tokens nor the webhooks: only the app itself manages them (below) |

A token without `settings:write` gets the snapshot (route and live stream)
with the credentials it holds blank: the proxies (global, per account and
for ttv-alerts.com), the Discord and webhook notification addresses, the
webhook notification's `Authorization`, the Telegram bot token and chat, the ntfy
server, topic and token, the
Steam Web API key and SteamID, and a pending ttv-alerts.com sign-in code.
A token that may change the settings
may read them, but changing one (the
global, an account's or the ttv-alerts.com proxy, the Discord, Telegram, ntfy
or webhook notification target) or testing a proxy or a notification needs
`admin`: each points the miner at an address of the caller's
choice, the local network included. On a server with `MINER_PUBLIC_URL`, the
notification webhook and the ntfy server reach the local network only with their
own `allow_local` on; otherwise saving or testing it answers
`WEBHOOK_LOCAL_ADDRESS`. Without `settings:write`, an account's
hidden proxy is kept as stored.

Likewise, a token without `accounts:write` gets no pending Twitch sign-in code
nor token import in its snapshot: only a token that may add accounts sees
the code another person is about to approve.

An account's `settings.sync_account` (“Sync with Twitch Alerts”) decides
whether it sends its hourly stats and its live status (its state, every
channel it watches, the campaign farmed for Drops with each drop's progress,
its problems and the next campaigns in its queue) to
ttv-alerts.com, every 15 minutes, while the app is signed in; signed
out, nothing is sent. It is on by default for new accounts (and for an
account carried over from 1.x); an account switched off before stays off.
Changing it is an account settings change (`SET_ACCOUNT_SETTINGS`,
`accounts:write`).
The ttv-alerts.com proxy (`account_proxy` in the global settings)
carries every request to that site: catalogue, badges, sign-in, stats and
live status.

The app password itself (`SET_PASSPHRASE`) and locking the app (`LOCK`) are
never available through this API (`501 NOT_SUPPORTED`): only the desktop
app's own window manages them. While the app password locks the desktop app,
a client gets the lock screen's reduced snapshot (route and live streams) and
may only send `UNLOCK` or `CANCEL_LOGIN`; anything else answers
`VAULT_LOCKED`.

In a request body, a permission is written in capitals with an underscore
(`ACCOUNTS_READ` for `accounts:read`).

**Presets**, offered when creating a token instead of picking permissions one
by one:

| Preset | Grants |
|---|---|
| `READ_ONLY` | Every `*:read` permission |
| `CONTROL` | Every `*:read` and `*:write` permission |
| `ADMIN` | `admin` |

## Routes

Every route the server answers, method by method. The list is the route
table itself (`ApiRoute` in `miner-core`, `RoutesApi` in the bindings):
this section names each `METHOD /path` of the table and nothing else,
and each route answers its own methods and nothing else, so a route cannot
be added, removed or given another method without this list following.

Paths are lowercase words joined by `-`, query parameters and JSON keys are
`snake_case`, values of a fixed set are `SCREAMING_SNAKE_CASE`. A `GET` reads
and changes nothing, takes its parameters as a query string (a list is one
key, its items joined by commas: `?account_ids=1,2`) and answers `200`; a
`POST` acts, takes a JSON body (`Content-Type: application/json`) and
answers `200` with what it made, `201` with a resource it created, `202`
with work that goes on in the background, or `204` without a body. Every
shape is a TypeScript type under `ui/src/lib/bindings/`, generated from the
same Rust types the server answers with.

Every route may also answer the refusals of [Authentication](#authentication)
and [Errors](#errors), which are not repeated below: `401 UNAUTHORIZED`,
`429 TOO_MANY_ATTEMPTS`, `403 MISSING_PERMISSION` or `403 APP_ONLY`,
`404 NOT_FOUND` while the local API is off (a token), `423 VAULT_LOCKED`
while the app password locks the desktop app, `400 INVALID_REQUEST` for a
query or body it cannot read, and a `5xx` failure of the app itself
(`STORAGE_ERROR`, `UNKNOWN_ERROR`). A route that reaches Twitch or
ttv-alerts.com may answer `424` with what failed there (`NETWORK_ERROR`,
`TWITCH_UNAVAILABLE`, `TWITCH_REJECTED`, `INVALID_RESPONSE`,
`ACCOUNT_UNREACHABLE`, `ACCOUNT_REFUSED`). **Errors** below lists what a route
answers beyond those.

The examples use `curl` and `jq`, with `$TOKEN` holding a token's secret and
the server at `http://127.0.0.1:8080`.

Not in this API, on purpose: what only the desktop window does on its own
computer (closing or hiding the window, quitting, opening a folder, a link or
a file save dialog, starting with the computer, opening its own local API
port, downloading and installing an update, Remote access itself) and the
app password (below). The desktop window reaches the same actions as these
routes through its own commands, listed for developers in
[`INTERNAL-API.md`](INTERNAL-API.md).

### Signing in and the app

#### `GET /api/health`

- **Permission:** none; answered outside the sign-in, for Docker's health check
- **Takes:** nothing
- **Answers:** `204` while the server runs
- **Errors:** none

#### `GET /api/auth`

- **Permission:** none: it tells whether this request is signed in
- **Takes:** nothing
- **Answers:** `200` `AuthResponseType`: how the request signed in and what it may do
  - `permissions`: `ADMIN` for the dashboard's own sign-in, a token's own list
  - `password.origin`: where the password comes from: `TO_CHOOSE` until the first visitor chooses it,
    `CHOSEN`, `GIVEN` by `MINER_PASSWORD`, `GIVEN_OVER_CHOSEN` when that replaces a chosen one
  - `password.min_chars`: the shortest password it takes
  - `password.file`: the file that asks for a new password, once created in the data folder
  - `password.resets`: whether that file is there; choosing a password then revokes every token
- **Errors:** `404 NOT_FOUND` for a token while the local API is off

```json
{ "auth": { "authorized": true, "public": false, "via_header": false, "header_user": null, "header_name": null, "ingress_trust": false, "permissions": ["ACCOUNTS_READ", "DROPS_READ"], "password": { "origin": "CHOSEN", "min_chars": 12, "file": "choose-password", "resets": false } } }
```

#### `POST /api/auth`

- **Permission:** none: the dashboard's sign-in form
- **Body:** `DashboardLoginRequestType`: `{ "password": "…" }`
- **Answers:** `204`, with the session cookie
- **Errors:** `401 WRONG_PASSWORD`; a token's server (the desktop app's own port) answers
  `401 UNAUTHORIZED`

#### `POST /api/auth/choose-password`

- **Permission:** none: the page a server without a password opens on. Until it is chosen, every
  other route but `GET /api/health` and `GET /api/auth` answers `403 PASSWORD_NOT_CHOSEN`,
  whatever the credential
- **Body:** `DashboardLoginRequestType`: `{ "password": "…" }`
- **Answers:** `204`, with the session cookie, to the first one only. Asked for by the file
  `choose-password`, the choice also revokes every token
- **Errors:** `409 PASSWORD_ALREADY_CHOSEN`, also when `MINER_PASSWORD` sets it;
  `422 PASSWORD_TOO_WEAK` under 12 characters or for an example value

#### `POST /api/auth/change-password`

- **Permission:** the dashboard's own sign-in only (`403 APP_ONLY` for a token)
- **Body:** `ChangePasswordRequestType`: `{ "current": "…", "next": "…" }`
- **Answers:** `204`: every other dashboard session ends, the tokens stay
- **Errors:** `401 WRONG_PASSWORD`, `422 PASSWORD_TOO_WEAK`, `501 NOT_SUPPORTED` when
  `MINER_PASSWORD` sets it

#### `DELETE /api/auth`

- **Permission:** any valid credential
- **Takes:** nothing
- **Answers:** `204`: a cookie session ends and its cookie is cleared; a token ends only its own
  open streams, the token itself staying valid
- **Errors:** none of its own

#### `POST /api/activity`

- **Permission:** `admin`
- **Takes:** nothing
- **Answers:** `204`: counts as activity for the auto-lock's idle limit, as the dashboard does
  while it is in use
- **Errors:** none of its own

#### `GET /api/app`

- **Permission:** `admin`
- **Takes:** nothing
- **Answers:** `200` `AppInfoResponseType`: the app's name, version and system, with its data and
  log folders on the machine it runs on
- **Errors:** none of its own

```json
{ "app": { "name": "Twitch Miner", "version": "2.0.0", "platform": "linux x86_64", "data_dir": "/data", "logs_dir": "/data/logs" } }
```

### State and commands

#### `GET /api/snapshot`

- **Permission:** `accounts:read`
- **Takes:** nothing
- **Answers:** `200` `SnapshotResponseType`: the whole app state, accounts, campaigns, settings,
  the ttv-alerts.com connection (`site_account`) and the vault status; what a token may not
  see is blank (see [Permissions](#permissions))
- **Errors:** none of its own

```json
{ "snapshot": { "version": "2.0.0", "accounts": [{ "id": "123456789", "login": "someone", "status": "MINING", "…": "…" }], "settings": { "…": "…" }, "site_account": { "…": "…" }, "…": "…" } }
```

#### `POST /api/command`

- **Permission:** `accounts:write`, plus the command's own ([Commands](#commands-post-apicommand))
- **Body:** `CommandType`: one command, `{ "command": "<NAME>", …its fields }`
- **Answers:** `204` once done, `202` `{ "pending": true }` when its effect is still to come
- **Errors:** each command's own, listed with it: `404 UNKNOWN_ACCOUNT` for an account id the
  app does not have, `422` for a value it refuses, `501 NOT_SUPPORTED` for what only the
  desktop window does

```bash
curl -s -X POST -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"command":"REFRESH_ACCOUNT","account_id":"123456789"}' http://127.0.0.1:8080/api/command
```

#### `GET /api/local-api/events`

- **Permission:** `accounts:read`
- **Takes:** nothing
- **Answers:** `200`, a [Server-Sent Events](https://html.spec.whatwg.org/multipage/server-sent-events.html)
  stream (`text/event-stream`): one `snapshot` event with the whole state as soon as it
  connects and again on every change, and one event per journal entry as it happens
  (`event: <EVENT_KIND>`, `data: <the event as JSON>`). It ends with the session or token
  that opened it (sign-out, revocation, expiry, the local API turned off)
- **Errors:** `404 NOT_FOUND` for every caller while the local API is off

The live journal comes with `accounts:read`, while the journal's history
(`GET /api/history`) asks for `logs:read`: a token that may watch the
accounts sees what happens to them from now on, not what happened before.
Without `logs:read`, the snapshot's `recent_events` is empty too, over HTTP
and here.

```bash
curl -N -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8080/api/local-api/events
```

```text
event: snapshot
data: {"type":"SNAPSHOT","snapshot":{"version":"2.0.0","accounts":[…]}}

event: POINTS_EARNED
data: {"id":4211,"at":"2026-12-12T10:00:00Z","account_id":"123456789","account_login":"someone","kind":"POINTS_EARNED","category":"POINTS","title":"+50 points","context":{…}}
```

#### `GET /api/events`

- **Permission:** `admin`
- **Takes:** a WebSocket upgrade
- **Answers:** `101`, the dashboard's own live channel (`ServerMessageType` messages); scripts
  use `GET /api/local-api/events` instead, whose shape does not change with the dashboard
- **Errors:** `400 INVALID_REQUEST` without the upgrade; `403 CROSS_SITE_REQUEST` from
  another site's page

### Adding accounts

Both ways need `accounts:write`. A new account starts with its farming off,
like one added in the dashboard: turn it on with `SET_ACCOUNT_MINING_ENABLED`
once it shows up in the snapshot.

#### `POST /api/login-flow`

- **Permission:** `accounts:write`
- **Takes:** nothing
- **Answers:** `202` `LoginFlowResponseType`: the Twitch TV code to approve, followed in the
  snapshot's `login` (below); a new one replaces a pending one
- **Errors:** none of its own

```json
{ "login": { "flow_id": "9c1f04ab6e27d3f5", "user_code": "ABCDEFGH", "verification_uri": "https://www.twitch.tv/activate?device-code=ABCDEFGH", "issued_at": "2026-12-12T10:00:00Z", "expires_at": "2026-12-12T10:30:00Z", "status": "PENDING" } }
```

#### `POST /api/login-flow/check-token`

- **Permission:** `accounts:write`
- **Body:** `CheckPastedTokenRequestType`: `{ "token": "oauth:…" }`
- **Answers:** `200` `CheckPastedTokenResponseType`: who it is, whether it is already added,
  which Twitch client issued it (`persona`), whether it carries the scopes the miner needs
- **Errors:** `422 INVALID_TOKEN`

```json
{ "check": { "login": "someone", "display_name": "Someone", "already_added": false, "persona": "TV", "scopes_ok": true } }
```

#### `POST /api/login-flow/import-tokens`

- **Permission:** `accounts:write`; a proxy for the new accounts, or `apply_existing_settings`,
  `admin`
- **Body:** `ImportTokensRequestType`: `{ "tokens": […], "settings": { "proxy": "" }, "apply_existing_settings": false }`,
  at most 50 tokens of 256 characters
- **Answers:** `202` `ImportTokensResponseType`: the import, each line `PENDING`, followed in the
  snapshot's `import` (below)
- **Errors:** `400 INVALID_REQUEST` past 50 tokens

```json
{ "import": { "flow_id": "4d0e8a71b25c96f3", "lines": [{ "status": "PENDING" }], "status": "RUNNING" } }
```

#### `POST /api/accounts-file/export`

- **Permission:** the dashboard's own sign-in only (`403 APP_ONLY` for a token): no token, `admin`
  included, ever reads an account's sign-in
- **Body:** `ExportAccountsRequestType`: the `accounts` with their settings, the `account_ids` to
  export, the `password` that protects the file (`null` for none), and `current_password`, the
  dashboard's own, asked again unless a trusted header or Home Assistant signs you in
- **Answers:** `200` `ExportAccountsResponseType`: the `content` of the file
- **Errors:** `401 WRONG_PASSWORD`, `400 INVALID_REQUEST` for a file password under
  12 characters, `404 UNKNOWN_ACCOUNT`, `422 PROXY_UNREADABLE`

```json
{ "content": "{\n  \"kind\": \"twitch-miner/account-settings\",\n  \"version\": 3, …" }
```

#### `POST /api/accounts-file/open`

- **Permission:** the dashboard's own sign-in only (`403 APP_ONLY` for a token)
- **Body:** `OpenAccountsFileRequestType`: the `content` of the file, 8 MiB at most, and its
  `password` or `null`
- **Answers:** `200` `AccountsFileOpeningType`: `OPENED` with the accounts found, their settings and
  whether each has a proxy, never a sign-in nor a proxy's address; or `REFUSED` with its `problem`:
  `PASSWORD_REQUIRED`, `WRONG_PASSWORD`, `DAMAGED`, `NEWER`, `NOT_OURS`, `NOT_JSON`, `TOO_LARGE`
- **Errors:** none of its own

```json
{ "status": "REFUSED", "problem": "PASSWORD_REQUIRED" }
```

#### `POST /api/accounts-file/import`

- **Permission:** the dashboard's own sign-in only (`403 APP_ONLY` for a token)
- **Body:** `ImportAccountsRequestType`: the same `content` and `password`, and the `accounts` to
  take from it, each with its `id` and, for one that is new, its `settings`
- **Answers:** `202` `ImportTokensResponseType`: the import, followed in the snapshot's `import` as
  for a list of tokens (below). A new account whose sign-in has ended is added all the same, and its
  line reads `SIGN_IN_AGAIN`
- **Errors:** `400 INVALID_REQUEST` for a file that cannot be opened, `404 UNKNOWN_ACCOUNT` for an
  account the file does not hold

```json
{ "import": { "flow_id": "4d0e8a71b25c96f3", "lines": [{ "status": "PENDING" }], "status": "RUNNING" } }
```

#### Step by step

**With the Twitch TV code** (the device sign-in the dashboard's “Add
account » shows). Start it:

```bash
curl -s -X POST -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8080/api/login-flow
```

```json
{
  "login": {
    "flow_id": "9c1f04ab6e27d3f5",
    "user_code": "ABCDEFGH",
    "verification_uri": "https://www.twitch.tv/activate?device-code=ABCDEFGH",
    "issued_at": "2026-12-12T10:00:00Z",
    "expires_at": "2026-12-12T10:30:00Z",
    "status": "PENDING"
  }
}
```

Open `verification_uri` (the code is already in it), or type `user_code` at
`https://www.twitch.tv/activate`, signed in to Twitch as the account to add,
and approve. Starting a new sign-in replaces a pending one; `CANCEL_LOGIN`
drops it. Then follow `login` in the snapshot until it leaves `PENDING`:
`COMPLETED` with the `account_id` (`refreshed` is `true` when that account
was already listed: its sign-in was refreshed, nothing was added), `EXPIRED`
once `expires_at` passed, or `FAILED` with its `problem` (an error code):

```bash
while :; do
  login=$(curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8080/api/snapshot | jq -c '.snapshot.login')
  status=$(jq -r '.status' <<< "$login")
  [ "$status" != PENDING ] && break
  sleep 3
done
echo "$login"   # {"flow_id":"9c1f04ab6e27d3f5",…,"status":"COMPLETED","account_id":"123456789","refreshed":false}
```

The same `login` comes in every `snapshot` event of
`GET /api/local-api/events`, for a script that would rather listen than poll.

**With a pasted token** (a Twitch OAuth token, `oauth:` prefix or not).
Check one first, if you like: who it is, whether it is already added,
which Twitch client issued it (`persona`) and whether it carries the scopes
the miner needs (`scopes_ok`):

```bash
curl -s -X POST -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"token":"oauth:abcdef0123456789abcdef0123456789"}' \
  http://127.0.0.1:8080/api/login-flow/check-token
```

```json
{ "check": { "login": "someone", "display_name": "Someone", "avatar_url": "https://…", "already_added": false, "persona": "TV", "scopes_ok": true } }
```

Then import one or more: `settings.proxy` is the proxy for the new accounts
(empty for none, `admin` to set one), and `apply_existing_settings` also
applies it to accounts already added (`admin`):

```bash
curl -s -X POST -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"tokens":["oauth:abcdef0123456789abcdef0123456789"],"settings":{"proxy":""},"apply_existing_settings":false}' \
  http://127.0.0.1:8080/api/login-flow/import-tokens
```

```json
{ "import": { "flow_id": "4d0e8a71b25c96f3", "lines": [{ "status": "PENDING" }], "status": "RUNNING" } }
```

The import runs in the background, one line per token in the order given:
follow `import` in the snapshot until its `status` is `COMPLETED` (or
`CANCELLED` after `CANCEL_IMPORT_TOKENS`), each line then `IMPORTED` with
its `account_id` (and `refreshed`, `true` for an account already listed whose
sign-in it refreshed) or `FAILED` with its `problem`. `DISMISS_IMPORT_TOKENS`
clears it from the snapshot.

```bash
until [ "$(curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8080/api/snapshot | jq -r '.snapshot.import.status')" != RUNNING ]; do sleep 2; done
curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8080/api/snapshot | jq -c '.snapshot.import.lines'
# [{"status":"IMPORTED","account_id":"123456789","refreshed":false}]
```

### Drops, channels and badges

#### `GET /api/catalog`

- **Permission:** `drops:read`
- **Takes:** nothing
- **Answers:** `200` `CatalogResponseType`: every Drops campaign the app knows, as last read
- **Errors:** none of its own

```json
{ "campaigns": [{ "id": "a1b2c3", "name": "Spring campaign", "category": { "id": "515025", "name": "Overwatch 2", "slug": "overwatch-2" }, "…": "…" }] }
```

#### `GET /api/channel`

- **Permission:** `drops:read`
- **Query:** `ChannelQueryType`: `login`
- **Answers:** `200` `ChannelResponseType`: the channel as Twitch shows it now
- **Errors:** `404 UNKNOWN_CHANNEL`

```json
{ "channel": { "id": "71092938", "login": "playoverwatch", "display_name": "PlayOverwatch", "live": true, "viewers": 1200, "title": "OWCS Finals", "drops_enabled": true } }
```

#### `POST /api/channels/lookup`

- **Permission:** `drops:read`
- **Body:** `ChannelsLookupRequestType`: `{ "logins": […] }`, at most 500
- **Answers:** `200` `ChannelsLookupResponseType`: the channels found, the logins Twitch does not
  know (`missing`) and those it could not check this time (`unchecked`)
- **Errors:** `400 INVALID_REQUEST` past 500 logins

```json
{ "channels": [{ "id": "71092938", "login": "playoverwatch", "display_name": "PlayOverwatch", "live": false, "drops_enabled": false }], "missing": ["nobody_here"], "unchecked": [] }
```

#### `GET /api/channels/badges`

- **Permission:** `accounts:read`
- **Query:** `ChannelBadgesQueryType`: `account_id`, `login`
- **Answers:** `200` `ChannelBadgesResponseType`: the channel's badges outside its events
  (`SUBSCRIBER` with its `tier` and `months`, `BITS` with its `bits`, `OTHER`), `held` on the ones
  the account has, the rankings the channel runs (`gift_leaders`, `bits_leaders`), and `given`, what
  the account gave the channel in all: `bits`, `months` subscribed and `gifts`, each absent when
  Twitch does not say. The badges can be seen and used only on that channel and are never farmed. One
  request to Twitch per call
- **Errors:** `404 UNKNOWN_ACCOUNT`, `404 UNKNOWN_CHANNEL`

```json
{
  "badges": [
    {
      "badge": {
        "set_id": "subscriber",
        "version": "3",
        "title": "3-Month Subscriber",
        "image_url": "https://static-cdn.jtvnw.net/badges/v1/…/1"
      },
      "held": true,
      "kind": "SUBSCRIBER",
      "tier": 1,
      "months": 3
    }
  ],
  "gift_leaders": { "period": "MONTH", "held": false },
  "given": { "bits": 240, "months": 5, "gifts": 3 }
}
```

#### `POST /api/channels/banners`

- **Permission:** `drops:read`
- **Body:** `ChannelBannersRequestType`: `{ "logins": […] }`, at most 500
- **Answers:** `200` `ChannelBannersResponseType`: each channel's banner picture, by login
- **Errors:** `400 INVALID_REQUEST` past 500 logins

```json
{ "banners": { "playoverwatch": "https://static-cdn.jtvnw.net/jtv_user_pictures/banner.png" } }
```

#### `GET /api/search`

- **Permission:** `drops:read`
- **Query:** `SearchQueryType`: `query`; one letter suggests nothing
- **Answers:** `200` `SearchResponseType`: matching categories and channels
- **Errors:** none of its own

```json
{ "categories": [{ "id": "515025", "name": "Overwatch 2", "slug": "overwatch-2" }], "channels": [{ "login": "playoverwatch", "display_name": "PlayOverwatch", "live": true, "verified": true }] }
```

#### `GET /api/follows`

- **Permission:** `drops:read`
- **Query:** `FollowsQueryType`: `account_id`
- **Answers:** `200` `FollowsResponseType`: the channels the account follows, at most 1,000
- **Errors:** `404 UNKNOWN_ACCOUNT`

```json
{ "channels": [{ "id": "71092938", "login": "playoverwatch", "display_name": "PlayOverwatch", "live": false, "drops_enabled": false }] }
```

#### `GET /api/badges`

- **Permission:** `accounts:read`
- **Takes:** nothing
- **Answers:** `200` `BadgesResponseType`: Twitch's global badges, with how each is earned
- **Errors:** none of its own

```json
{ "badges": [{ "set_id": "glitchcon2020", "version_id": "1", "title": "GlitchCon 2020", "description": "Earned for watching Glitchcon 2020", "image_url": "https://static-cdn.jtvnw.net/badges/v1/…/3" }] }
```

#### `POST /api/badges/refresh`

- **Permission:** `accounts:write`
- **Takes:** nothing
- **Answers:** `200` `RefreshResponseType`: the badges read again now, and how many
- **Errors:** none of its own

```json
{ "refresh": { "count": 412 } }
```

#### `GET /api/steam/library`

- **Permission:** `drops:read`
- **Takes:** nothing
- **Answers:** `200` `SteamLibraryResponseType`: every game of each Steam account the app reads,
  as last read, with the Twitch game each maps to when known (the snapshot's
  `steam.links[].twitch_games` holds only the mapped ones)
- **Errors:** none of its own

```json
{ "links": [{ "steam_id": "76561198000000000", "games": [{ "app_id": 570, "name": "Dota 2", "playtime_minutes": 600, "twitch_game_id": "29595", "twitch_game_name": "Dota 2" }] }] }
```

### Journal, statistics and logs

#### `GET /api/history`

- **Permission:** `logs:read`
- **Query:** `HistoryQueryType`: `account_ids`, `category` (`EventCategory`), `kinds`
  (`EventKind`s), `before_id` (the page before this id), `limit` (1 to 500, 100 by default)
- **Answers:** `200` `HistoryResponseType`: the journal, newest first, and the next page's
  `next_before_id` while there is one. `context.points_name` is what the channel calls its
  channel points (“Kappas”), on a chest, a bet or a goal, when the channel named them
- **Errors:** none of its own

```json
{ "events": [{ "id": 4211, "at": "2026-12-12T10:00:00Z", "account_id": "123456789", "account_login": "someone", "kind": "POINTS_EARNED", "category": "POINTS", "title": "+50 points", "context": { "channel": "playoverwatch" } }], "next_before_id": 4211 }
```

#### `GET /api/history/predictions`

- **Permission:** `logs:read`
- **Query:** `HistoryPredictionsQueryType`: `account_ids`, `before_at` and `before_row` (the page
  after the one whose `next` gave them, always both), `limit` (1 to 500, 100 by default)
- **Answers:** `200` `HistoryPredictionsResponseType`: the predictions recorded without a bet from
  the account, newest first by their end, or by the close of their vote while their result is not
  known (`awaiting`), with each side's channel points and bettors, the winner,
  and why no bet was placed (`skip`) when the miner had to decide, with that reason's numbers when
  it has any (`balance`, `count` of bettors, `required`); then `next` while there is another page.
  Only accounts with “Prediction history” on have any, for every channel but those whose
  `record_predictions` is off. The “no bet” event of the same prediction
  names it (`context.prediction_id` in `GET /api/history`)
- **Errors:** `400` `INVALID_REQUEST` when `before_at` comes without `before_row`, or the reverse

```json
{ "predictions": [{ "id": "4f1c", "row": 812, "account_id": "123456789", "account_login": "someone", "channel": "playoverwatch", "title": "Will they win?", "created_at": "2026-12-12T09:54:00Z", "ended_at": "2026-12-12T10:00:00Z", "canceled": false, "awaiting": false, "skip": "PREDICTIONS_OFF", "outcomes": [{ "title": "Yes", "points": 42300, "users": 210, "winner": true }, { "title": "No", "points": 14100, "users": 96, "winner": false }] }], "next": { "before_at": "2026-12-12T10:00:00Z", "before_row": 812 } }
```

#### `GET /api/history/export`

- **Permission:** `logs:read`
- **Query:** `HistoryExportQueryType`: `account_ids`
- **Answers:** `200` `HistoryExportResponseType`: the journal as CSV (UTF-8 with a BOM, CRLF line
  ends), its count per mining type, and whether it stopped at 10,000 rows
- **Errors:** none of its own

```json
{ "csv": "\ufeffid,date,…\r\n4211,2026-12-12T10:00:00Z,…\r\n", "counts": [{ "category": "POINTS", "count": 1 }], "truncated": false }
```

#### `GET /api/history/stats`

- **Permission:** `points:read`
- **Query:** `HistoryStatsQueryType`: `since`, `until` (RFC 3339, at most 400 days apart),
  `day_boundaries` (the viewer's midnights in that span), `account_ids`
- **Answers:** `200` `HistoryStatsResponseType`: the statistics page's tiles and charts
- **Errors:** `400 INVALID_REQUEST` for a span past 400 days or unordered boundaries

```json
{ "points_by_day": [{ "day_start": "2026-12-12T00:00:00Z", "reason": "WATCH", "points": 1200, "channels": [], "channel_count": 3 }], "drops_by_category": [], "top_streamers_by_points": [], "points_total": 1200, "drops_claimed_total": 0, "minutes_watched_total": 240, "predictions_won_total": 0 }
```

#### `GET /api/history/curve`

- **Permission:** `points:read`
- **Query:** `HistoryCurveQueryType`: `account_id`, `channel`, `since`, `until`
- **Answers:** `200` `HistoryCurveResponseType`: the channel's points events in that span, for its
  balance curve
- **Errors:** none of its own

```json
{ "events": [], "since": "2026-12-01T00:00:00Z", "until": "2026-12-12T00:00:00Z" }
```

#### `GET /api/bets`

- **Permission:** `logs:read`
- **Query:** `StrategyHistoryQueryType`: `account_id`, `real` (the bets with real channel points, or
  those with virtual ones: never both), `strategy_id`, `channel`, `since`, `shown` (`ALL`, `WON`,
  `LOST`, `REFUNDED`, or `UNBET` for the predictions let go), `before_at`, `before_strategy` and
  `before_prediction` (the `at`, `strategy_id` and `prediction_id` of the last bet of the page before,
  always all three), `limit` (1 to 500, 100 by default)
- **Answers:** `200` `StrategyHistoryResponseType`: the bets, newest first, the `totals` of the whole
  choice whatever `shown` says, its `skips` (how many predictions each strategy let go for each
  reason, the most frequent first), the `channels` bet on, and whether there are `more`. A bet paid back
  is in `refunded` alone, never in `won`, `lost`, `staked` nor `net`. `state` is `OPEN`, `WON`, `LOST`,
  `REFUNDED`, `UNKNOWN` (its result never came) or `UNBET`, with `no_bet` saying why. `settings_version` says which
  of its strategy's settings decided it: the JSON of `GET /api/bets/export` holds them
- **Errors:** `400` `INVALID_REQUEST` when only some of the three `before_…` are given

```json
{ "bets": [{ "strategy_id": "5f0c", "prediction_id": "4f1c", "channel": "someone", "at": "2026-12-12T10:00:00Z", "title": "Will they win?", "pick": "Yes", "odds": 1.62, "stake": 500, "state": "WON", "net": 310, "settings_version": 1 }], "totals": { "bets": 1, "won": 1, "lost": 0, "refunded": 0, "unbet": 0, "staked": 500, "net": 310 }, "skips": [], "channels": ["someone"], "more": false }
```

#### `GET /api/bets/export`

- **Permission:** `points:read`
- **Query:** `BetsExportQueryType`: `format` (`CSV` or `JSON`), then the choices of `GET /api/bets`
- **Answers:** `200` `BetsExportResponseType`: the file's `content`, how many `bets` it holds, and
  whether it stopped at its limit (`truncated`). The CSV starts with a byte order mark. The JSON is
  `{ "strategies": […], "bets": […] }`. Each strategy has its `strategy_id`, its name (`strategy`), its
  `starting_balance` (virtual ones only), its `skips` by reason, whatever `shown` says, and its
  `settings` by `version`: `since` is when that version first decided, to bet or not. A bet names its
  version in `settings_version`. A bet of before 2.6.0 has no `settings_version`
- **Errors:** `404 UNKNOWN_ACCOUNT`

```json
{ "content": "\ufeffDate,Account,Channel,Strategy,Strategy ID,…\r\n", "bets": 1, "truncated": false }
```

#### `GET /api/predictions/export`

- **Permission:** `points:read`
- **Query:** `PredictionExportQueryType`: `format` (`CSV` or `JSON`), `account_ids`, `channels`,
  `since`, `until`
- **Answers:** `200` `PredictionExportResponseType`: the prediction history, how many rows, and
  whether it stopped at its limit
- **Errors:** none of its own

With `prediction_details` on, each prediction of the JSON holds `details`: `category`, `planned_at`,
`decided_at`, `closes_at`, `settings` (the `PredictionSettingsType` it was decided with), `checks`
(`check`: `BALANCE`, `BETTORS`, `FILTER` or `ODDS_AFTER_BET`, with `value`, `wanted` and `passed`),
`balance_before`, `balance_after` and `snapshots` (`at`, and for each outcome its `points`, `users`,
`largest_bet` and `odds`). The CSV then has seven more columns: Category, Planned bet time, Decision
time, Planned closing, Balance before, Balance after, Largest bet.

```json
{ "content": "date,account,channel,…\r\n", "predictions": 0, "truncated": false }
```

#### `GET /api/logs`

- **Permission:** `logs:read`
- **Query:** `LogsQueryType`: `account_ids`, `levels` (`LogLevel`s), `before_id`, `limit`
  (1 to 100)
- **Answers:** `200` `LogsResponseType`: the technical log lines kept in memory, newest first
- **Errors:** none of its own

```json
{ "lines": [{ "id": 981, "at": "2026-12-12T10:00:00Z", "level": "INFO", "target": "miner_core::miner", "account": "someone", "text": "watching playoverwatch" }], "next_before_id": 981 }
```

#### `GET /api/logs/files`

- **Permission:** app only
- **Takes:** nothing
- **Answers:** `200` `LogFilesResponseType`: the log files on the machine the server runs on,
  newest first
- **Errors:** none of its own

```json
{ "files": [{ "name": "twitch-miner.2026-12-12.log", "size": 48213, "modified": "2026-12-12T10:00:00Z" }] }
```

#### `GET /api/logs/file`

- **Permission:** app only
- **Query:** `LogFileQueryType`: `name`, one the list holds
- **Answers:** `200`, the file itself as a download (`text/plain`)
- **Errors:** `404 NOT_FOUND` for a name the list does not hold

```text
2026-12-12T10:00:00Z  INFO miner_core::miner: watching playoverwatch
```

#### `GET /api/requests`

- **Permission:** `logs:read`
- **Query:** `RequestsQueryType`: `account_ids`, `kinds` (`RequestKind`s), `errors_only`,
  `before_live_id`, `before_stored_id`, `limit` (1 to 500)
- **Answers:** `200` `RequestsResponseType`: the requests the app sent, newest first, those of this
  run and those stored before it
- **Errors:** none of its own

```json
{ "requests": [{ "id": 77, "source": "LIVE", "at": "2026-12-12T10:00:00Z", "kind": "GQL", "method": "POST", "target": "SearchTray_SearchSuggestions", "outcome": "OK", "status": 200, "duration_ms": 120 }], "next_live_id": 77 }
```

### Channel points spam

#### `GET /api/spam/channel`

- **Permission:** `points:read`
- **Query:** `SpamChannelQueryType`: `account_id`, `login`
- **Answers:** `200` `SpamChannelResponseType`: the account's balance there and the channel's
  rewards
- **Errors:** `404 UNKNOWN_ACCOUNT`, `404 UNKNOWN_CHANNEL`

```json
{ "channel": { "login": "playoverwatch", "balance": { "balance": 12340, "changed_at": "2026-12-12T10:00:00Z" }, "rewards": [{ "id": "r1", "title": "Hydrate", "cost": 500, "image_url": "https://static-cdn.jtvnw.net/custom-reward-images/…", "is_enabled": true, "is_paused": false, "is_in_stock": true, "is_user_input_required": false }] } }
```

#### `GET /api/spam/balance`

- **Permission:** `points:read`
- **Query:** `SpamChannelQueryType`: `account_id`, `login`
- **Answers:** `200` `SpamBalanceResponseType`: the account's balance on that channel now
- **Errors:** `404 UNKNOWN_ACCOUNT`, `404 UNKNOWN_CHANNEL`

```json
{ "balance": { "balance": 12340, "changed_at": "2026-12-12T10:00:00Z" } }
```

#### `POST /api/spam/redeem`

- **Permission:** `points:write`
- **Body:** `RedeemRequestType`: `account_id`, `login`, `burst_id` (letters, digits and dashes,
  used once: an id sent again is refused, even after its burst ended), `reward_id`, `count`,
  `cost` (the reward's unit cost agreed to), `text` for a reward that asks for one
- **Answers:** `202` `RedeemResponseType`: the burst runs in the background, its progress in the
  live channel; `CANCEL_BURST` stops it
- **Errors:** `404 UNKNOWN_ACCOUNT`, `404 UNKNOWN_REWARD`, `409 REWARD_NOT_REDEEMABLE`,
  `409 REWARD_PRICE_RAISED` (nothing is spent), `409 BURST_RUNNING`

```json
{ "burst_id": "my-burst-1" }
```

#### `GET /api/support/reward`

- **Permission:** `points:read`
- **Query:** `account_id`
- **Answers:** `200` `SupportRewardResponseType`: DropsAlerts' Premium reward read from Twitch now,
  its `cost`, the account's `balance` there, and `blocked` with Twitch's own code when it cannot be
  redeemed now (`NOT_ENOUGH_POINTS`, `PAUSED`, `OUT_OF_STOCK`, `GLOBAL_COOLDOWN`, `DISABLED`; ours,
  `NO_REWARD`, when the channel no longer lists it, and `CHANNEL_EXCLUDED`, when the account
  excludes DropsAlerts)
- **Errors:** `404 UNKNOWN_ACCOUNT`

```json
{ "reward": { "cost": 30000, "balance": 34210 } }
```

#### `POST /api/support/redeem`

- **Permission:** `points:redeem`, which only the admin preset holds
- **Body:** `SupportRedeemRequestType`: `account_id`, and the `cost` and `balance` agreed to, as
  the route above gave them
- **Answers:** `200` `SupportRedeemResponseType`, once Twitch answered, with the `reward` as it is
  after: `outcome` is `REDEEMED`, `REFUSED` (`reward.blocked` says why, nothing is spent),
  `CHANGED` (the cost went up or the balance down since: nothing is sent, agree to the new numbers)
  or `UNKNOWN` (Twitch's answer was lost and the balance does not show it paid). Never sent twice:
  after `UNKNOWN`, read the balance before trying again
- **Errors:** `404 UNKNOWN_ACCOUNT`

```json
{ "outcome": "REDEEMED", "reward": { "cost": 30000, "balance": 4210, "blocked": "NOT_ENOUGH_POINTS" } }
```

### Settings helpers

#### `POST /api/updates/check`

- **Permission:** `settings:read`
- **Takes:** nothing
- **Answers:** `200` `UpdateCheckResponseType`: the newer version and its notes, `available` absent
  when there is none
- **Errors:** none of its own

```json
{ "check": { "available": { "version": "2.0.1", "notes": [{ "version": "2.0.1", "…": "…" }] } } }
```

#### `POST /api/notifications/preview`

- **Permission:** `settings:read`
- **Body:** `NotificationPreviewRequestType`: the `format` to show (not saved), the `language`,
  `identity` (messages under each account's name), `samples` to fill them with
- **Answers:** `200` `NotificationPreviewResponseType`: every notification as Discord, Telegram
  and ntfy would show it, and what is wrong with each event's own line
- **Errors:** none of its own

```json
{ "previews": [{ "event": "drop_claimed", "variables": ["account", "reward"], "default_template": "🎁 **%account%** got [%reward%](%link%)", "previews": [{ "username": "Twitch Miner", "app_name": "Twitch Miner", "discord": { "…": "…" }, "telegram": { "text": "…" } }] }] }
```

#### `POST /api/notifications/test`

- **Permission:** `admin`
- **Body:** `NotificationTestRequestType`: the target to try, as the settings page holds it
  (`DISCORD`, `TELEGRAM`, `NTFY` or `WEBHOOK` with its fields), saved or not
- **Answers:** `200` `NotificationTestType`: the target, with the `problem` it met
- **Errors:** `422 WEBHOOK_LOCAL_ADDRESS` (see [Permissions](#permissions))

```json
{ "target": "DISCORD" }
```

#### `POST /api/notifications/summary/preview`

- **Permission:** app only
- **Body:** `SummaryPreviewRequestType`: the `format` and the `style` to show (not saved), the
  `language`, the `time_zone` its date is read in (an IANA zone), `per_account`, `virtual_bets` and
  `virtual_picks`, as in `SummarySettingsType`. With `per_account`, the first account with something
  to tell is shown
- **Answers:** `200` `NotificationPreviewType`: the day's summary as Discord and Telegram would show
  it, of the last 24 hours, or of a made-up day when nothing happened in them. Its picture is a
  `data:` address
- **Errors:** `400 INVALID_REQUEST` for an unknown zone

```json
{ "username": "Twitch Miner", "app_name": "Twitch Miner", "discord": { "title": "Summary of the day", "image": { "url": "data:image/png;base64,…" }, "…": "…" }, "telegram": { "photo": "data:image/png;base64,…", "text": "…" } }
```

#### `POST /api/notifications/summary/test`

- **Permission:** `admin`
- **Body:** `SummaryTestRequestType`: the `summary` to send, as above, and the `target` to try, as
  `POST /api/notifications/test` takes it
- **Answers:** `200` `NotificationTestType`: the target, with the `problem` it met
- **Errors:** as `POST /api/notifications/test`

```json
{ "target": "TELEGRAM" }
```

#### `POST /api/proxy/test`

- **Permission:** `admin`
- **Body:** `ProxyTestRequestType`: `url`, `target` (`TWITCH` for a Twitch proxy, `ACCOUNT` for
  the ttv-alerts.com one)
- **Answers:** `200` `ProxyTestResponseType`: the time a request through it took
- **Errors:** `422 INVALID_PROXY`; `424` when the proxy does not reach the target

```json
{ "latency_ms": 180 }
```

#### `POST /api/site-account/sign-in`

- **Permission:** `settings:write`
- **Takes:** nothing
- **Answers:** `200` `AccountSignInResponseType`: a device code to approve on ttv-alerts.com,
  followed in the snapshot's `site_account`; `CANCEL_ACCOUNT_SIGN_IN` drops it
- **Errors:** none of its own

```json
{ "sign_in": { "status": "WAITING", "user_code": "BCDF-GHJK", "verification_uri": "https://ttv-alerts.com/activate", "expires_at": "2026-12-12T10:10:00Z" } }
```

#### `GET /api/view-state`

- **Permission:** `settings:read`
- **Takes:** nothing
- **Answers:** `200` `ViewStateType`: how each page of the dashboard was left, once for the whole
  app, whichever browser or computer left it. `views` names each page (`CATALOGUE`,
  `ACCOUNT_DROPS`…) or a page for one account (`ACCOUNT_DROPS/<account id>`), each with the
  address parameters it showed (its tabs, view, sort and filters, as in its own address) and, for a
  settings page, its last `section`. The search text is never kept
- **Errors:** none of its own

```json
{ "views": { "CATALOGUE": { "kind": ["badges"], "view": ["cards"], "status": ["upcoming"] }, "ACCOUNT_DROPS/12345": { "claimed-sort": ["category"] }, "SETTINGS": { "section": ["notifications"] } } }
```

#### `POST /api/view-state/update`

- **Permission:** `settings:write`
- **Body:** `ViewStateUpdateType`: `views`, each page named replaced whole by its new parameters,
  `null` or `{}` to forget it; the pages not named stay as they are
- **Answers:** `204` once kept
- **Errors:** `400 INVALID_REQUEST` for a page or parameter name empty or over 96 characters, a
  value over 160, more than 24 parameters on a page, 128 values on a parameter or 512 pages in all

```json
{ "views": { "CATALOGUE": { "kind": ["drops"], "view": ["timeline"] }, "STATS": null } }
```

### Commands (`POST /api/command`)

The body is one command: `{ "command": "<NAME>", …its fields }`, every field
required unless marked optional (an unknown or missing field is refused with
`INVALID_REQUEST`). Answers `204` once done, `202` when its effect is still
to come (`CLAIM_DROP`). The type is `CommandType` in
the bindings.

| Command | Fields | Permission | Does |
|---|---|---|---|
| `CANCEL_LOGIN` | — | `accounts:write` | Cancel the pending Twitch device sign-in; also allowed while the app is locked |
| `CANCEL_IMPORT_TOKENS` | — | `accounts:write` | Stop a token import still checking its lines |
| `DISMISS_IMPORT_TOKENS` | — | `accounts:write` | Clear the token import from the snapshot, running or done |
| `REMOVE_ACCOUNT` | `account_id`, `revoke_token` (boolean) | `accounts:delete` | Remove an account; `revoke_token` also revokes an imported token on Twitch (a device-code account's token is always revoked) |
| `SET_ACCOUNT_SETTINGS` | `account_id`, `settings` (`AccountSettingsType`, below) | `accounts:write`; changing `proxy`: `admin` | Replace an account's settings, every field given: `422 OWN_CHANNEL` when `channel_points.streamers` adds the account's own channel |
| `SET_ACCOUNT_NICKNAME` | `account_id`, `nickname` (30 characters at most; empty or `null`: none) | `accounts:write` | The name the app and its notifications give an account instead of its Twitch one. The snapshot, the journal's events and the webhooks keep Twitch's name (`display_name`, `account_name`) and give the nickname beside it (`nickname`, `account_nickname`), absent when there is none |
| `SET_ACCOUNT_AVATAR` | `account_id`, `seed` (32 lowercase hexadecimal characters, drawn at random by the app; `null`: none) | `accounts:write` | The picture the app and its notifications show for an account instead of its Twitch one, drawn from that seed. The snapshot, the journal's events and the webhooks keep Twitch's picture (`avatar_url`, `account_avatar`) and give the chosen one beside it (`chosen_avatar`, `account_chosen_avatar`): its `seed` and its `image`, an SVG in a `data:` address. Absent when there is none |
| `REORDER_ACCOUNTS` | `account_ids` (every account id, in the new order) | `accounts:write` | Reorder the accounts |
| `SET_GLOBAL_SETTINGS` | `settings` (`GlobalSettingsType`, below) | `settings:write`; some fields `admin` (below) | Replace the global settings, every field given |
| `REFRESH_ACCOUNT` | `account_id` | `accounts:write` | Read the account again now, as at start: its name, login and picture, its inventory while it farms Drops or badges, its badge collection while it farms badges, the channels it follows, the creator badges' events while it farms them, and its channels |
| `REFRESH_INVENTORY` | `account_id` | `accounts:write` | Read the account's inventory now, with its badge collection whatever it farms, and answer once read: `429 ACTION_RATE_LIMITED` until the account's `next_inventory_refresh_at`, a minute after the last read |
| `SYNC_FOLLOWS` | `account_id` | `accounts:write` | Read the followed channels now for `channel_points.follow_sync`, and answer once read: what came of it is the account's `follow_sync` in the snapshot. `429 ACTION_RATE_LIMITED` within 10 seconds of the last read |
| `CLAIM_DROP` | `account_id`, `drop_instance_id` | `drops:write` | Claim a finished Drop. `202` when Twitch took the claim and its inventory does not show the Drop yet: the snapshot and the journal tell once it arrived, or that it did not |
| `SET_PASSPHRASE` | `current`, `next` (string or `null`) | — | `501 NOT_SUPPORTED`: the desktop window's own |
| `UNLOCK` | `passphrase` | `admin` | Unlock the desktop app with its password; allowed while locked |
| `LOCK` | — | — | `501 NOT_SUPPORTED`: the desktop window's own |
| `ADD_SPAM_CHANNEL` | `account_id`, `login` | `points:write` | Add a channel to the account's channel points spam list |
| `FORGET_SPAM_CHANNEL` | `account_id`, `login` | `points:write` | Take a channel off that list |
| `CANCEL_BURST` | `burst_id` | `points:write` | Stop a channel points spam burst (`POST /api/spam/redeem` answers its id) |
| `DISMISS_STAR_PROMPT` | — | `accounts:write` | Hide the “star the project” prompt |
| `DISMISS_WHATS_NEW` | — | `accounts:write` | Hide the “what's new” notice of this version |
| `PAUSE_ACCOUNT` | `account_id`, `until` (optional RFC 3339 time) | `accounts:write` | Pause the account until that time; without `until`, end its timed pause |
| `PAUSE_ALL_ACCOUNTS` | `until` (optional RFC 3339 time) | `accounts:write` | The same for every account |
| `SET_ACCOUNT_MINING_ENABLED` | `account_id`, `enabled` (boolean) | `accounts:write` | Turn the account's farming on or off, nothing else of its settings |
| `DISMISS_NOTICE` | `account_id`, `notice` (`NoticeKey`) | `accounts:write` | Close one of the dashboard's tips for that account for good: it joins its `dismissed_notices` |
| `RESUME_BETTING` | `account_id`, `login` | `points:write` | Bet again on a channel its loss limit stopped: what it lost counts from 0 |
| `CHANGE_CHANNEL` | `account_id`, `channel_id` | `accounts:write` | Leave a channel being watched for `limits.channel_break_minutes` (30): another one takes its place. Answers `409 NO_OTHER_CHANNEL` when none can (`slots[].replaceable` is `false`). Asked again for a channel already left, it changes nothing |
| `RESTART_VIRTUAL_STRATEGY` | `account_id`, `strategy_id` | `accounts:write` | Bring a strategy back to its starting balance on every channel and forget its virtual bets; the real ones stay |
| `CANCEL_ACCOUNT_SIGN_IN` | — | `settings:write` | Cancel the pending ttv-alerts.com sign-in |
| `SIGN_OUT_ACCOUNT` | — | `settings:write` | Sign out of ttv-alerts.com, revoking the sign-in there too |
| `SET_MINER_NAME` | `name` (`string` or `null`) | `settings:write` | This installation's name on ttv-alerts.com: 1 to 40 characters once trimmed, no control character; `null` or blank goes back to the default ttv-alerts.com gives it. Sent with the next live status |
| `SET_STEAM_KEY` | `api_key`, `steam_id` (both empty to remove them) | `settings:write` | Read one more Steam library with your own Steam Web API key and SteamID64 |
| `READ_STEAM_LINKS` | — | `accounts:write` | Read ttv-alerts.com's list of linked Steam accounts now (one just linked there joins); answers once read |
| `REFRESH_STEAM_LINK` | `steam_id` | `accounts:write` | Read that Steam account again now: ttv-alerts.com reads Steam again (at most once every 15 minutes, else its last read is taken), your own key's is read with the key; answers once read |
| `UNLINK_STEAM_LINK` | `steam_id` | `settings:write` | Unlink that Steam account on ttv-alerts.com; every account's `steam_links` lets it go, with a `STEAM_LINK_GONE` journal line |

### The local API itself (app only)

Only the desktop app's window and the dashboard's own sign-in switch the
local API, and list, create, change, test or revoke its tokens and webhooks:
a token gets `403 APP_ONLY` on every route below, whatever it holds, `admin`
included, so a stolen token can neither mint itself a successor, revoke
yours, nor send the events to an address of its own. The one exception: a
token may revoke itself (`POST /api/local-api/tokens/revoke-self`).

#### `POST /api/local-api/switch`

- **Permission:** app only
- **Body:** `LocalApiSwitchRequestType`: `{ "enabled": false }`
- **Answers:** `204` once saved in the global settings' `local_api.enabled`. Off, every token is
  refused at once as an unknown route would be, `404 NOT_FOUND` on every route `GET /api/auth`
  included, and its open streams end; the dashboard's own sign-in keeps working, but for
  `GET /api/local-api/events`, gone for every caller. The tokens themselves stay, and work again
  once it is back on
- **Errors:** `501 NOT_SUPPORTED` on the desktop app, whose window opens and closes its own port
  instead

#### `GET /api/local-api/tokens`

- **Permission:** app only
- **Takes:** nothing
- **Answers:** `200` `LocalApiTokensResponseType`: every token, never its secret
- **Errors:** none of its own

```json
{ "tokens": [{ "id": "b7e2c4f09a13d685", "name": "home automation", "permissions": ["ACCOUNTS_READ", "DROPS_READ", "POINTS_READ", "SETTINGS_READ", "LOGS_READ"], "preset": "READ_ONLY", "allowlist": [], "created_at": "2026-12-01T09:00:00Z", "last_used_at": "2026-12-12T10:00:00Z" }] }
```

#### `POST /api/local-api/tokens`

- **Permission:** app only
- **Body:** `CreateLocalApiTokenRequestType`: `name`, a `preset` or at least one entry in
  `permissions`, `allowlist` (addresses or CIDR ranges, empty for any), `expiry` (`NEVER`,
  `THIRTY_DAYS`, `NINETY_DAYS` or `ONE_YEAR`)
- **Answers:** `201` `CreateLocalApiTokenResponseType`: the token and its secret, shown this once
- **Errors:** none of its own

```json
{ "secret": "mkt_3f9a…", "token": { "id": "b7e2c4f09a13d685", "name": "home automation", "permissions": ["ACCOUNTS_READ"], "preset": "READ_ONLY", "allowlist": [], "created_at": "2026-12-12T10:00:00Z" } }
```

#### `POST /api/local-api/tokens/revoke`

- **Permission:** app only
- **Body:** `LocalApiTokenIdRequestType`: `{ "id": "…" }`
- **Answers:** `204`; the token's open streams end at once
- **Errors:** `400 INVALID_REQUEST` for an unknown id

#### `POST /api/local-api/tokens/revoke-self`

- **Permission:** the token itself, whatever its permissions
- **Takes:** nothing
- **Answers:** `200` `RevokedLocalApiTokenResponseType`: the token revoked, as the list shows it;
  its open streams end, and its next call gets `401 UNAUTHORIZED`
- **Errors:** `400 INVALID_REQUEST` for the dashboard's own sign-in, which has no token

```bash
curl -s -X POST -H "Authorization: Bearer $TOKEN" http://127.0.0.1:8080/api/local-api/tokens/revoke-self
```

```json
{ "revoked": { "id": "b7e2c4f09a13d685", "name": "home automation", "permissions": ["ACCOUNTS_READ", "DROPS_READ", "POINTS_READ", "SETTINGS_READ", "LOGS_READ"], "preset": "READ_ONLY", "allowlist": [], "created_at": "2026-12-01T09:00:00Z", "last_used_at": "2026-12-12T10:00:00Z" } }
```

#### `GET /api/local-api/webhooks`

- **Permission:** app only
- **Takes:** nothing
- **Answers:** `200` `WebhooksResponseType`: every webhook, never its secret
- **Errors:** none of its own

```json
{ "webhooks": [{ "id": "c41d9e02b7a6f358", "url": "https://example.com/hooks/miner", "events": ["DROP_CLAIMED"], "enabled": true, "allow_private": false, "created_at": "2026-12-12T10:00:00Z" }] }
```

#### `POST /api/local-api/webhooks`

- **Permission:** app only
- **Body:** `CreateWebhookRequestType`: `url`, `events` (empty for every event, otherwise event
  names such as `DROP_CLAIMED`; an unknown name is refused), `allow_private`
- **Answers:** `201` `CreateWebhookResponseType`: the webhook and its `whsec_…` signing secret,
  shown this once
- **Errors:** `400 INVALID_REQUEST` for an address or an event name it refuses

```json
{ "secret": "whsec_Zm9v…", "webhook": { "id": "c41d9e02b7a6f358", "url": "https://example.com/hooks/miner", "events": ["DROP_CLAIMED"], "enabled": true, "allow_private": false, "created_at": "2026-12-12T10:00:00Z" } }
```

#### `POST /api/local-api/webhooks/update`

- **Permission:** app only
- **Body:** `UpdateWebhookRequestType`: `id`, then any of `url`, `events`, `enabled`
- **Answers:** `204`; its retries stop and what it still had queued is dropped
- **Errors:** `400 INVALID_REQUEST` for an unknown id

#### `POST /api/local-api/webhooks/delete`

- **Permission:** app only
- **Body:** `WebhookIdRequestType`: `{ "id": "…" }`
- **Answers:** `204`
- **Errors:** `400 INVALID_REQUEST` for an unknown id

#### `POST /api/local-api/webhooks/regenerate-secret`

- **Permission:** app only
- **Body:** `WebhookIdRequestType`: `{ "id": "…" }`
- **Answers:** `200` `RegenerateWebhookSecretResponseType`: a fresh secret, shown this once; the
  old one stops matching at once
- **Errors:** `400 INVALID_REQUEST` for an unknown id

```json
{ "secret": "whsec_YmFy…" }
```

#### `POST /api/local-api/webhooks/test`

- **Permission:** app only
- **Body:** `WebhookIdRequestType`: `{ "id": "…" }`
- **Answers:** `200` `WebhookDeliveryType`: a `TEST` event sent now, once and without retrying,
  and how it went
- **Errors:** `400 INVALID_REQUEST` for an unknown id

```json
{ "at": "2026-12-12T10:00:00Z", "event": "TEST", "outcome": "DELIVERED", "attempts": 1 }
```

#### `GET /api/local-api/webhooks/deliveries`

- **Permission:** app only
- **Query:** `WebhookIdRequestType`: `id`
- **Answers:** `200` `WebhookDeliveriesResponseType`: the last 20 deliveries of that webhook since
  the app started, newest first
- **Errors:** none of its own

```json
{ "deliveries": [{ "at": "2026-12-12T10:00:00Z", "event": "DROP_CLAIMED", "outcome": "FAILED", "attempts": 6, "detail": "HTTP 500" }] }
```

#### What a webhook receives

Outgoing events, one HTTP `POST` per delivery, signed per
[Standard Webhooks](https://www.standardwebhooks.com): `webhook-id`,
`webhook-timestamp` and `webhook-signature` headers, the signature being
`v1,<base64 HMAC-SHA256 of "<id>.<timestamp>.<body>">` keyed with the
`whsec_…` secret (shown once, at creation or regeneration). A receiver checks
the signature and refuses a timestamp more than five minutes away. The body is
`{ "type": "<EVENT_KIND>", "timestamp": "…", "data": { …the journal event… } }`.

Retried with exponential backoff (6 attempts, 5 seconds doubling up to
5 minutes) on a timeout, a connection failure or a `5xx`/`429`/`408` answer;
any other `4xx` is final. Never sent to a private, loopback or link-local
address (checked again on every connection, so a DNS answer that changes
cannot reach one either) unless `allow_private` is set. Secrets are sealed in
the vault like the Twitch sessions: while the app password locks the app, no
webhook is sent. The address itself is sealed with the settings key, like
the notification targets: a copied database does not reveal it.

Each webhook gets its events in order, one delivery at a time, apart from
the others: a receiver that is down holds back neither another webhook nor
the app. Up to 64 events wait for it while it retries; past that, a new
event is dropped and shows in its deliveries as failed. Changing, disabling,
deleting a webhook or regenerating its secret, and locking the app, stop its
retries at once and drop what it still had queued (shown as cancelled).

The event names are the journal's own kinds: `INFO`, `ERROR`,
`WATCH_STARTED`, `WATCH_STOPPED`, `DROP_PROGRESS`, `DROP_CLAIMED`,
`CAMPAIGN_FINISHED`, `DROP_READY`, `CAMPAIGN_READY`, `CAMPAIGN_SET_ASIDE`, `CAMPAIGN_RETRIED`,
`POINTS_EARNED`, `POINTS_SPENT`, `BONUS_CLAIMED`, `PREDICTION_PLACED`,
`PREDICTION_SKIPPED`, `PREDICTION_RESULT`, `BETTING_STOPPED`, `STREAM_ONLINE`, `STREAM_OFFLINE`, `RAID_JOINED`,
`MOMENT_CLAIMED`, `STREAK_RECOVERED`, `GOAL_CONTRIBUTED`, `CHAT_MENTION`,
`SESSION_EXPIRED`, `LOGIN_COMPLETED`, `LOGIN_REFRESHED`, `UPDATE_AVAILABLE`, `VERSION_UPDATED`,
`REWARD_REDEEMED`, `PAUSED`, `RESUMED`, `MILESTONE_REACHED`,
`OWNED_CAMPAIGN_UNFINISHABLE`, `DROP_UNLINKED`, `CAMPAIGN_UNLINKED`,
`SUPPORT_REDEEMED`, `SUPPORT_REDEEM_REFUSED`, `STEAM_LINK_GONE`, `STEAM_LINK_TAKEN`,
`CREATOR_BADGE_OBTAINED`, `CREATOR_BADGE_READY`, `CREATOR_BADGE_LOST`.

`PREDICTION_RESULT` tells how a bet ended in `context.bet_result` (`WIN`,
`LOSE`, `REFUND`). Without it, no result ever came for a bet on a channel
with a loss limit: its stake (`context.staked`) counts as lost.

A Twitch quest is of the `BADGES` mining type whether it gives a badge or not. One that gives none,
a game item for example, also has `context.badgeless_quest` `true` on its events, and
`slots[].badgeless_quest` `true` in the snapshot while a channel is watched for it. The field is
absent for everything else, and from the lines older versions wrote in the journal.

A creator badge, given by a channel during its own event, can be seen and used
only on that channel, not on all of Twitch: it is not one of `owned_badges`.
Every event about one has `context.creator_badge` `true`, with the channel in
`context.channel` and `context.channel_name`, and no category; its watch, its
progress and a campaign set aside are the same kinds as any campaign's. Three
kinds are its own, the badge in `context.badge` and its picture in
`context.reward`: `CREATOR_BADGE_OBTAINED`; `CREATOR_BADGE_READY`, instead of
`DROP_READY` or `CAMPAIGN_READY` and with the same `ends_at` and `reminder`;
and `CREATOR_BADGE_LOST`, when the event ended first, with the minutes watched
(`current`, `required`), equal when the badge only waited to be claimed.

`DROP_READY` is the journal line of an account that does not claim its Drops
by itself (`drops.auto_claim` off): a Drop waits to be claimed, or, with
`context.reminder` `true`, is still not claimed 24 hours before its campaign
ends. `context` names the Drop (`drop_name`, `campaign_name`), or counts them
(`count`) when several became ready at once, with `ends_at`, the end of the
campaign. With `notifications.drop_ready` set to `CAMPAIGN`, `CAMPAIGN_READY`
comes instead, once nothing is left to watch in the campaign. Neither comes
twice for the same Drop.

`CAMPAIGN_UNLINKED` is the journal line an account gets once per campaign
when an active campaign of one of its priority categories or of a game its
Steam library owns is not farmed because its publisher account is not linked
(the “Unlinked categories” row is off): `context.farm_row` names the row
that makes it the user's own (`PRIORITY_CATEGORIES` or `STEAM_GAMES`), with
`campaign_name` and `category`.

`STEAM_LINK_GONE` is the journal line an account gets when a Steam account
its `steam_links` named is no longer linked on ttv-alerts.com (unlinked
there or from the app): the app lets it go from that account, and
`context.steam_account` names it (its Steam name, else its SteamID64).

`STEAM_LINK_TAKEN` is the journal line an account gets when it had chosen
no Steam account and the app reads only one: that account takes it, so its
“Owned Steam games” row works at once, and `context.steam_account` names it.

An `ERROR` event a reader may act on names its cause in `context.error_code`, an
error code: `INTEGRITY_CHECK_FAILED` when Twitch refused a Drop claim over an
integrity check the account cannot pass (sign it in again with the device
code). Each account of the snapshot names where its live updates come from in
`live_transport`: `HERMES`, or `PUBSUB` while Hermes fails (absent while the
account has no live connection). `live_updates_state` is `ON`, `CONNECTING`
while one of its connections is down, or `OFF` while the account farms
nothing; `live_updated_channels` counts the channels Twitch sends live updates
for, of the `live_update_channels` asking for them.

### The farm order (snapshot)

Each account of the snapshot carries its farm order as the dashboard shows
it, built from its `farm` settings (below):

- `queue`: the campaigns farmed, in order (`QueueItemType`). `reason` is
  `ORDERED` for a campaign placed by hand, else the `FarmRowKind` of the row
  that took it. `farmed_for`, on a campaign giving both Drops and a badge
  only, says which side is farmed: `BOTH`, `DROPS` or `BADGES` (`FarmedFor`),
  the other one being turned off or excluded, or, for `BADGES`, its Drops
  kept out by the `UNLINKED` row (below).
  `drops_unlinked`, present and `true` only on such a campaign farmed for
  its badge, says its Drops wait for the `UNLINKED` row alone: its publisher
  account is not linked while the Drops side is otherwise open (`Farm Drops`
  on, no exclusion).
  `rescued`, present and `true` only on a campaign that would be missed by
  waiting its turn (`farm.rescue_ending`), says it goes first for that; `blocked`
  is then `RESCUE_FIRST` on the ones it passes. `followed_channel`, present and `true`
  only on the campaign farmed, says its channel was taken for being one the account
  follows (`drops.followed_first`). `blocked` says why a queued campaign is not
  watched now (`QueueBlock`): among them `NO_LIVE_CHANNEL`, and `EXCLUDED_CHANNELS`
  when its only live channels are excluded.
- `slots[].replaceable`: `CHANGE_CHANNEL` can leave this channel, its place would
  not stay empty: another one takes it, for a Drop or for channel points.
- `other_campaigns`: the campaigns this account sees that the catalogue does
  not list. A channel's badge event (`kind` `CREATOR_BADGE`) is one of them
  while `farm.masters.creator_badges` is on, with no category and with
  `creator` (`CreatorType`): the channel (`id`, `login`, `display_name`,
  `avatar_url`), whether it is `live`, whether the account follows it
  (`followed`) or is `banned` there, and `top_supporters`, the badge kept for
  its first gifters and how many of them get it (`places`). Its `drops` are its
  other badges, by watching (`required_minutes`) or by subscribing
  (`required_subs`, never farmed); `claimed` says the account has the badge.
  Each can be seen and used only on that channel.
- `creator_events`: how far the badge events of the account's channels are
  read. `UNREAD`: some of its channels were not asked about yet, `READ`: all of
  them were, `FAILED`: the last read failed. `creator_events_read_at`: the last
  read that worked. The channels are those of its list, then the first 1,000 it
  follows.
- `left_out`: every other campaign the account could see, in the same order. `position` is
  where it would go in `queue`: the index of the campaign it would come before, the length of
  `queue` for one after them all. Each has its `reason`
  (`LeftOutReason`): among them `NOT_PINNED` (its row takes only the pinned
  campaigns, below), `NOT_LINKED` (only the turned-off `UNLINKED` row
  would take it), `ROW_OFF` (no enabled row takes it), `MASTER_OFF` (Drops or badges
  turned off), `PROGRESS_UNREAD` (Twitch does not say what the account has of a
  creator badge, or no longer does for 30 minutes), `IGNORED` and `FILTERED`. `row` names the
  row that keeps out a `NOT_PINNED`, `NOT_LINKED` or `ROW_OFF` one (`FarmRowKind`), when a row
  is meant for it. An excluded one names the list and
  the side that left it out in `excluded_by` (`ExcludedByType`:
  `list` = `IGNORED`, `CATEGORY`, `WORD` or `CHANNEL`, when every channel the
  campaign allows is excluded; `side` = `DROPS`, `BADGES` or
  `CHANNEL_POINTS`). A Drops campaign whose publisher account is not linked,
  and not placed by hand, is `NOT_LINKED` while the `UNLINKED` row is off, and
  `NOT_PINNED` while that row takes only the pinned campaigns and it is not
  pinned, whatever other row would take it; only its badge, when it gives
  one still to earn, is then farmed (`farmed_for` `BADGES`). A linked one not
  pinned is `NOT_PINNED` while the `LINKED` row takes only the pinned ones,
  even placed by hand, unless the `PRIORITY_CATEGORIES`, `STEAM_GAMES`,
  `SUBSCRIBER_ONLY` or `BADGES` row takes it.
- `streamers[].paused`: a live channel left unwatched for now, `EXCLUDED` when
  an exclusion's channel points side covers its stream, named in
  `streamers[].paused_by` (`ExcludedByType`): its category (`CATEGORY`), a
  whole word of its live title (`WORD`, the title is `channel.title`), a
  campaign it streams ignored there (`IGNORED`) or the channel itself, live or
  not (`CHANNEL`); `OWN_CHANNEL` when it is the
  account's own channel, where Twitch credits neither channel points nor
  Drops; `POINTS_OFF` when the channel turned its channel points off;
  `STREAK_ONLY` when it is watched for its watch streak only (`streak_only`), settled on this stream. The
  channel keeps its place and comes back once its stream or its channel points
  change.
  The `INFO` journal line telling it carries the same `context.points_pause`
  and `context.excluded_by`, with `context.category` or `context.word` for the
  category or word matched.
- `streamers[].streak_save`: while Twitch counts a stream of the channel as
  missed, how far saving its watch streak is: `CLIP` or `REPLAY` while a clip
  or the replay of that stream is being watched, `WAITING_PLACE` until a
  watching place is free, `NO_RECORDING`, `REPLAY_TOO_SHORT`,
  `SUBSCRIBERS_ONLY` or `NO_TIME` when nothing can be watched, `STILL_MISSED`
  when Twitch still counts the stream as missed after a try, `UNREACHABLE`
  when Twitch did not answer or did not take a report, `OFF`,
  `TOO_SHORT` (a streak of one stream) or `EXCLUDED` when nothing is tried.
  `STREAK_RECOVERED` carries it as `context.streak_save` (`CLIP` or `REPLAY`)
  with the streak's length in `context.count` when a recording saved the
  streak, and the `INFO` journal line of a streak not saved carries the reason,
  `NO_PLACE` when no place was free within the 24 hours.

### Journal exports (dashboard)

The Journal's “Export” menu saves what the list shows, its filters applied, as CSV or JSON,
built by the dashboard itself (no route of its own). Both formats hold the same fields in the same
order, with English names; dates are ISO 8601 in UTC, codes are the API's own enums, and a field the
dashboard does not know is empty in the CSV and `null` in the JSON. The CSV opens as-is in a
spreadsheet: UTF-8 with a BOM, CRLF line ends, and a value starting with `=`, `+`, `-`, `@`, a tab
or a carriage return behind a `'`, so a spreadsheet never runs it as a formula.

The events view, one row per event:

| Field | Value |
|---|---|
| `id` | The event's own id in the journal (`id` in `GET /api/history`), or the prediction's id for a line of “Every prediction” |
| `date` | When it happened |
| `accountId`, `accountLogin`, `accountDisplayName` | The account |
| `type` | Its mining type, `DROPS`, `BADGES`, `POINTS`, `OTHER` (`EventCategory`) |
| `event` | Its kind, the `EventKind` code (`POINTS_EARNED`, `BONUS_CLAIMED`, `CHAT_MENTION`, …) |
| `eventText` | The sentence the Journal shows, in the dashboard's language |
| `channelId`, `channelLogin`, `channelDisplayName` | The channel |
| `categoryId`, `categorySlug`, `categoryName` | The channel's category or the campaign's game |
| `accountNickname` | The account's nickname in the app, when it has one |
| `count`, `until` | How many alike the row stands for (warnings and errors an account repeats one after the other are one row), and when the last one was; `1` and empty for one alone |

The technical logs view, one row per log line or request, those an account repeats one after the other as one:

| Field | Value |
|---|---|
| `date` | When it happened (a grouped line or request: its first one) |
| `accountId`, `accountLogin` | The account, when the line has one |
| `level` | The `LogLevel` code: `ERROR`, `WARN`, `INFO` (a request: `ERROR` when it failed, otherwise `INFO`) |
| `source` | `LOG` for a log line, otherwise the request's `RequestKind` code |
| `sourceLabel` | That source as the filter names it, in the dashboard's language |
| `line` | The line as the list shows it |
| `count`, `until` | How many alike the row stands for, and when the last one was; `1` and empty for one alone |
| `raw` | JSON only: the log line or the request as `GET /api/logs` and `GET /api/requests` give it |

## Settings

`SET_GLOBAL_SETTINGS` and `SET_ACCOUNT_SETTINGS` take the whole object, as
the snapshot shows it (`snapshot.settings`, `snapshot.accounts[].settings`):
read it, change what you need, send it all back. Every field is required and
an unknown one is refused (`INVALID_REQUEST`), so a misspelt key never resets
a setting silently; a value out of the dashboard's own bounds is refused the
same way. Every field the dashboard's settings pages edit is here. The types
are the bindings' own (`number` is an integer unless said otherwise).

### Global settings (`SET_GLOBAL_SETTINGS`)

The permission is `settings:write` unless the row says otherwise. A field
marked “desktop window” is kept as stored whatever this API sends: only the
desktop app's own window changes it, and the server has no window. `admin`
is needed to change a proxy or a notification target, and to turn the
auto-lock off or lengthen it (shortening it or turning it on needs only
`settings:write`).

#### `GlobalSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `language` | `string` | `settings:write` | The interface language: a language code, or `AUTO` for the browser's |
| `default_proxy` | `string` | `admin` | The proxy every account's Twitch traffic goes through unless it has its own (`http://`, `https://`, `socks5://`, empty for none) |
| `account_proxy` | `string` | `admin` | The proxy for every request to ttv-alerts.com; while it is set but cannot be read or used, nothing goes to the site rather than going direct |
| `notifications` | `NotificationSettingsType` | (below) | Discord, Telegram, ntfy, webhook and system notifications |
| `close_action` | `CloseAction` | desktop window | What closing the window does |
| `start_minimized` | `boolean` | desktop window | Start hidden in the tray |
| `keep_awake` | `KeepAwakeSettingsType` | desktop window | Keep the computer awake while an account farms |
| `interface_scale` | `number` | desktop window | The window's interface size, in percent: `80`, `90`, `100`, `110`, `125` or `150` |
| `update_interval` | `UpdateInterval` | `settings:write` | How often the app looks for a new version, on the desktop and on a server alike |
| `auto_lock` | `AutoLock` | `settings:write` to shorten or turn on, `admin` to lengthen or turn off | The idle time after which a dashboard session signed in with the password ends. A header or token sign-in has no idle limit, and the desktop app never locks by itself: its app password locks it at start and from the window's own lock button |
| `theme` | `Theme` | `settings:write` | Dark or light |
| `time_zone` | `string` | `settings:write` | The zone times are shown in: an IANA zone, or `AUTO` for the viewer's |
| `date_format` | `DateFormat` | `settings:write` | How dates are written |
| `clock_format` | `ClockFormat` | `settings:write` | 24-hour or 12-hour clock |
| `history_retention` | `HistoryRetention` | `settings:write` | How long the journal and statistics are kept |
| `spam_points` | `SpamPointsSettingsType` | `settings:write` | The Channel points spam page |
| `quiet_window` | `QuietWindowSettingsType` | `settings:write` | Hours when no notification is sent |
| `steam` | `SteamSettingsType` | kept as stored | Changed only by `SET_STEAM_KEY` |
| `local_api` | `LocalApiSettingsType` | kept as stored | The local API's switch, and the desktop app's own port: changed only by `POST /api/local-api/switch` on a server and by the desktop window |

#### `KeepAwakeSettingsType`

| Field | Type | Meaning |
|---|---|---|
| `enabled` | `boolean` | The desktop app keeps the computer awake while an account farms; the screen can still turn off |
| `not_on_battery` | `boolean` | Not while the computer runs on its battery |

#### `LocalApiSettingsType`

| Field | Type | Meaning |
|---|---|---|
| `enabled` | `boolean` | The local API answers tokens; on by default. On the desktop app, its own port opens with the app |
| `port` | `number` | From `1024` to `65535`; `8090` by default |
| `reach` | `LocalApiReach` | Who can connect: this computer only, or the local network too |

#### `NotificationSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `discord` | `DiscordSettingsType` | (below) | Messages to a Discord webhook |
| `telegram` | `TelegramSettingsType` | (below) | Messages from a Telegram bot |
| `ntfy` | `NtfySettingsType` | (below) | Phone notifications through ntfy |
| `webhook` | `WebhookSettingsType` | (below) | One JSON `POST` per notification to an address of yours |
| `system` | `boolean` | `settings:write` | The desktop app's system notifications |
| `system_update` | `boolean` | `settings:write` | A system notification for a new version, even with `system` off |
| `browser` | `boolean` | `settings:write` | The web dashboard's browser notifications: every open dashboard shows the chosen events, where its browser allows it |
| `events` | `NotificationEventsType` | `settings:write` | Which events notify |
| `language` | `string` | `settings:write` | The messages' language: a language code, or `AUTO` for `language` above |
| `format` | `NotificationFormatType` | `settings:write` | How Discord, Telegram and ntfy messages look |
| `drop_ready` | `DropReadyNotice` | `settings:write` | With `events.drop_ready` on: a message for each Drop ready to claim (`EACH`), or one per campaign once nothing is left to watch in it (`CAMPAIGN`) |
| `drop_milestones` | `DropMilestonesType` | `settings:write` | The Drop progress worth a message, with `events.drop_progress` on |
| `summary` | `SummarySettingsType` | `settings:write` | One message a day: what the notified accounts earned and what needs you |
| `muted_accounts` | `Array<string>` | `settings:write` | Ids of the accounts whose notifications are off |
| `site` | `SiteNotificationSettingsType` | (below) | The events sent to ttv-alerts.com, which notifies your devices |

#### `SiteNotificationSettingsType`

One switch per event sent to ttv-alerts.com while signed in.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `badge_obtained` | `boolean` | `settings:write` | A badge obtained |
| `campaign_finished` | `boolean` | `settings:write` | A campaign finished, every Drop claimed |
| `action_needed` | `boolean` | `settings:write` | An account that needs you: its session expired, a publisher account to link, a Drop to claim by hand |
| `points_gain` | `boolean` | `settings:write` | A big points gain: a prediction won, a points goal reached |
| `prediction_started` | `boolean` | `settings:write` | A prediction the account bet on |
| `prediction_ended` | `boolean` | `settings:write` | A prediction ended with the stake back |
| `prediction_won` | `boolean` | `settings:write` | A prediction won |
| `prediction_lost` | `boolean` | `settings:write` | A prediction lost |

#### `DiscordSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Send to Discord |
| `webhook_url` | `string` | `admin` | The Discord webhook address |
| `identity` | `boolean` | `settings:write` | Post under the name and picture of the account each message is about |

#### `TelegramSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Send to Telegram |
| `bot_token` | `string` | `admin` | The bot's token |
| `chat_id` | `string` | `admin` | The chat it writes to |

#### `NtfySettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Send to ntfy |
| `server` | `string` | `admin` | The server's address, without a path; empty for `https://ntfy.sh` |
| `topic` | `string` | `admin` | The topic the phone subscribes to: up to 64 letters, digits, `-` and `_` |
| `token` | `string` | `admin` | The access token, empty for none |
| `allow_local` | `boolean` | `settings:write` | On a server with `MINER_PUBLIC_URL`, allow an address on the local network |

#### `WebhookSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Send to the webhook |
| `url` | `string` | `admin` | Its address |
| `authorization` | `string` | `admin` | The `Authorization` header sent with each request, empty for none |
| `allow_local` | `boolean` | `settings:write` | On a server with `MINER_PUBLIC_URL`, allow an address on the local network |

#### `NotificationEventsType`

Each field turns one event's notification on (`true`) or off.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `drop_claimed` | `boolean` | `settings:write` | A Drop claimed |
| `drop_ready` | `boolean` | `settings:write` | A Drop ready to claim on an account with `drops.auto_claim` off, and its reminder 24 hours before the campaign ends (`drop_ready` of the notification settings) |
| `drop_progress` | `boolean` | `settings:write` | A Drop's progress reaching a milestone (`drop_milestones`) |
| `campaign_set_aside` | `boolean` | `settings:write` | A campaign set aside |
| `drop_unlinked` | `boolean` | `settings:write` | A Drop done that waits for its publisher account to be linked |
| `creator_badge_obtained` | `boolean` | `settings:write` | A creator badge obtained, seen and usable only on its creator's channel (on by default) |
| `creator_badge_lost` | `boolean` | `settings:write` | A creator badge lost, its event over before the account obtained it (off by default) |
| `campaign_unlinked` | `boolean` | `settings:write` | A campaign of a priority category or of a game the Steam library owns not farmed until its publisher account is linked |
| `owned_unfinishable` | `boolean` | `settings:write` | A campaign of a game the Steam library owns that can no longer be finished |
| `bonus_claimed` | `boolean` | `settings:write` | A channel points bonus claimed |
| `prediction_placed` | `boolean` | `settings:write` | A prediction bet placed |
| `prediction_result` | `boolean` | `settings:write` | A prediction's result |
| `betting_stopped` | `boolean` | `settings:write` | A channel's loss limit reached: betting stops there |
| `stream_online` | `boolean` | `settings:write` | A watched channel going live |
| `stream_offline` | `boolean` | `settings:write` | A watched channel going offline |
| `raid` | `boolean` | `settings:write` | A raid joined |
| `moment` | `boolean` | `settings:write` | A moment claimed |
| `chat_mention` | `boolean` | `settings:write` | The account mentioned in a chat |
| `session_expired` | `boolean` | `settings:write` | An account's Twitch session ended |
| `errors` | `boolean` | `settings:write` | An error |
| `update_available` | `boolean` | `settings:write` | A new version |

#### `NotificationFormatType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `mode` | `NotificationMode` | `settings:write` | Full messages, compact ones, or your own lines (`templates`) |
| `show_image` | `boolean` | `settings:write` | Show the event's picture |
| `templates` | `{ [key in string]: string }` | `settings:write` | Your own line per event (keyed by the event's field name in `NotificationEventsType`), used in `CUSTOM` mode; `POST /api/notifications/preview` checks them |

#### `SummarySettingsType`

Sent once a day to every target that is on, never for a day with nothing to tell; a day the computer
missed is sent once it is back. A webhook gets its text and its numbers (`context`), under the kind
`DAILY_SUMMARY`; ntfy gets the text.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Send it; off by default |
| `minutes` | `number` | `settings:write` | When, in minutes since midnight in `time_zone`; `1260` (21:00) by default |
| `time_zone` | `string` | `settings:write` | An IANA zone, never `AUTO`: the server cannot see the viewer's |
| `format` | `SummaryFormat` | `settings:write` | On Discord and Telegram, a picture (`PICTURE`) or the text (`TEXT`) |
| `style` | `SummaryStyle` | `settings:write` | The picture: like the app's cards (`APP`) or a short strip (`STRIP`) |
| `per_account` | `boolean` | `settings:write` | One summary for each account, at the same hour, instead of one for all of them; off by default. An account with nothing to tell sends none |
| `virtual_bets` | `boolean` | `settings:write` | The virtual bets of `virtual_picks`, in a block of their own; off by default |
| `virtual_picks` | `Array<SummaryPickType> \| null` | `settings:write` | The virtual strategies counted, each by its `account_id` and `strategy_id`; `null`, the default, counts them all, those to come included |

#### `SummaryPickType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `account_id` | `string` | `settings:write` | The account |
| `strategy_id` | `string` | `settings:write` | The id of one of its strategies, in `channel_points.strategies` |

#### `DropMilestonesType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `step` | `MilestoneStep` | `settings:write` | Every 5 %, every 25 %, or the `custom` list |
| `custom` | `Array<number>` | `settings:write` | The percentages that notify in `CUSTOM` step |

#### `SpamPointsSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `show_disabled` | `boolean` | `settings:write` | List the rewards a channel disabled or paused |
| `show_out_of_stock` | `boolean` | `settings:write` | List the rewards out of stock |
| `delay_ms` | `number` | `settings:write` | The pause between two redemptions of a burst, in milliseconds |

#### `QuietWindowSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `settings:write` | Hold notifications back during the window |
| `start_minutes` | `number` | `settings:write` | Its start, in minutes since midnight in `time_zone` |
| `end_minutes` | `number` | `settings:write` | Its end, likewise (before the start: the window spans midnight) |
| `time_zone` | `string` | `settings:write` | An IANA zone, never `AUTO`: the server cannot see the viewer's |

#### `SteamSettingsType`

Read through the snapshot; `SET_GLOBAL_SETTINGS` keeps it as stored.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `api_key` | `string` | `settings:write` (`SET_STEAM_KEY`) | Your Steam Web API key, empty for none: its library counts as one more Steam account, which an account picks in `steam_links` |
| `steam_id` | `string` | `settings:write` (`SET_STEAM_KEY`) | Your SteamID64, empty for none |

### Account settings (`SET_ACCOUNT_SETTINGS`)

The permission is `accounts:write`; changing `proxy` needs `admin`, and a
token without `settings:write`, which sees the proxy blank, keeps it as
stored.

What an account farms comes from four switches alone: `farm.masters.drops`,
`farm.masters.badges`, `farm.masters.creator_badges` and
`channel_points.enabled`. With all four off, it farms nothing and watches no
channel, while it stays signed in and synced. An account has no `mode`: a settings object that still sends one is refused
(`INVALID_REQUEST`), and the `mode` of an older data folder became these
switches when it was opened (Drops only: channel points off; channel points
only: Drops and badges off).

#### `AccountSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `accounts:write` | Farming on or off |
| `farm` | `FarmSettingsType` | `accounts:write` | Whether Drops and badges are farmed (`masters`), what is farmed for them, in which order |
| `drops` | `DropsSettingsType` | `accounts:write` | Claiming, bonus chests and channels of a Drop |
| `badges` | `BadgeSettingsType` | `accounts:write` | Badge evolutions |
| `channel_points` | `ChannelPointsSettingsType` | `accounts:write` | Whether channel points are farmed (`enabled`), the channels watched for them and what is done there |
| `exclusions` | `ExclusionsType` | `accounts:write` | What is never farmed, each entry for the sides it names |
| `steam_links` | `Array<string>` | `accounts:write` | The SteamID64s of the Steam accounts whose games the `STEAM_GAMES` row takes: those linked on ttv-alerts.com and your own key's (`steam`), each once; empty, that row takes nothing. An account that never had one chosen takes by itself the only Steam account the app reads; once a save changes this list, an empty one included, or a Steam account it held is let go, it is never chosen for it again |
| `slots_mode` | `SlotsMode` | `accounts:write` | Next to a farmed campaign, keep two channel-points channels (`TWO_POINTS_CHANNELS`, the automatic fallback to one when the other stops earning or the Drop slows still applies) or one (`ONE_POINTS_CHANNEL`); or farm a single channel at a time (`SINGLE_CHANNEL`), by `single_priority` |
| `single_priority` | `Array<SlotPurposeKind>` | `accounts:write` | Only read while `slots_mode` is `SINGLE_CHANNEL`: the two sides, in the order the single channel tries them (each tried only while its switch lets it farm: `farm.masters` for `DROP`, `channel_points.enabled` for `POINTS`) |
| `proxy` | `string` | `admin` | This account's own proxy, empty for `default_proxy` |
| `sync_account` | `boolean` | `accounts:write` | “Sync with Twitch Alerts” (above), on by default for new accounts |
| `paused_until` | `string` | read only | The end of a timed pause (RFC 3339), absent when none: set by `PAUSE_ACCOUNT`, never by this command (leave it out) |
| `dismissed_notices` | `Array<NoticeKey>` | read only | The dashboard's tips closed for this account (`FREE_PLACES`, `PREDICTION_HISTORY`, `SUPPORT_BANNER`, `SPAM_GUIDE`, `SPAM_SUGGESTION`, `CAMPAIGN_LINK`, `PINNED_RULES`), absent when none: added by `DISMISS_NOTICE`, never by this command (leave it out) |

#### `FarmSettingsType`

One list decides what is farmed for Drops and badges, and in which order. A
campaign placed by hand (`campaign_order`) comes first; every other one is
taken by the first enabled row of `rows` that takes it, rows in their order,
then sorted by `sort`. A campaign no enabled row takes is not farmed (the
snapshot's `left_out`, below, says why). The `UNLINKED` row is also a
filter: off, or on with `priority_only`, it keeps a Drops campaign whose publisher account is not linked
out of every row, unless the campaign is pinned or in `campaign_order`, or, with
`priority_only`, of a priority category; with
`pinned_only`, it keeps out such a campaign not pinned, one in
`campaign_order` included. A campaign in `pinned_campaign_ids`
that no enabled row takes is farmed all the same, in the place of its own row,
unless an exclusion or its master keeps it out.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `masters` | `FarmMastersType` | `accounts:write` | Farm Drops, farm badges, farm creator badges: off, that side of every campaign is left out whatever the rows say |
| `rows` | `Array<FarmRowType>` | `accounts:write` | Every `FarmRowKind` exactly once, in the order they take campaigns. `MY_CHANNELS` and `FOLLOWED_CHANNELS` may both be left out: they then come on, right above `UNLINKED` when it is the last row, else last |
| `sort` | `FarmSort` | `accounts:write` | Within a row: ending soonest, or fewest minutes left |
| `campaign_order` | `Array<string>` | `accounts:write` | Campaign ids placed by hand, farmed first in this order |
| `pinned_campaign_ids` | `Array<string>` | `accounts:write` | The pinned campaigns, the only ones a row with `pinned_only` takes; each is farmed even while its own row is off, never against an exclusion |
| `priority_categories` | `Array<CategoryEntryType>` | `accounts:write` | The categories the `PRIORITY_CATEGORIES` row takes, the first one first |
| `skip_unfinishable` | `boolean` | `accounts:write` | Leave out a campaign that cannot finish before it ends |
| `rescue_ending` | `boolean` | `accounts:write` | A campaign that would end before its turn goes ahead of the ones that still have time to finish after it, never of a pinned one or one of `campaign_order` (on by default) |

Up to 1,000 entries in each list; the same row kind twice, `pinned_only` on
a row other than `BADGES`, `LINKED` or `UNLINKED`, or a missing row kind is
refused (`INVALID_REQUEST`).

#### `FarmMastersType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `drops` | `boolean` | `accounts:write` | Farm Drops (any reward but a badge) |
| `badges` | `boolean` | `accounts:write` | Farm badges and quests |
| `creator_badges` | `boolean` | `accounts:write` | Farm the badges channels give for watching them during their own events, those of the `MY_CHANNELS` and `FOLLOWED_CHANNELS` rows alone (off by default). Off, these events are neither read nor listed. Each badge can be seen and used only on its creator's channel |

#### `FarmRowType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `kind` | `FarmRowKind` | `accounts:write` | Which campaigns the row takes: those of a priority category, of a game a linked Steam account owns, needing a subscription Twitch counts, giving a badge, a badge event of a channel turned on in `channel_points.streamers` (`MY_CHANNELS`, the first of the list first) or of one the account follows and the list does not turn off (`FOLLOWED_CHANNELS`), whose next Drop is an in-game item or an emote, of a game whose account is linked, of a game whose account is not linked |
| `enabled` | `boolean` | `accounts:write` | Off, the row takes nothing: what it would take goes to the next enabled row that takes it |
| `pinned_only` | `boolean` | `accounts:write` | `BADGES`, `LINKED` and `UNLINKED` only: the row takes pinned campaigns only (`pinned_campaign_ids`), and so do `IN_GAME_ITEMS` and `EMOTES` for the campaigns of the `LINKED` or `UNLINKED` row. Turned on for `LINKED`, the same save switches `PRIORITY_CATEGORIES`, `STEAM_GAMES` and `SUBSCRIBER_ONLY` off, whatever it sends for them: a later save may turn one back on. Turned off, it switches back on the ones it had switched off |
| `priority_only` | `boolean` | `accounts:write` | Optional, `UNLINKED` only: on, the row lets through the campaigns of the priority categories alone, which the `PRIORITY_CATEGORIES` row takes while it is on, and takes none of its own. Kept while `enabled` is off, and not read with `pinned_only`. `true` for a new account; left out: `false` |

#### `DropsSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `auto_claim` | `boolean` | `accounts:write`, + `drops:write` to turn on | Claim finished Drops as soon as Twitch allows, those waiting in the inventory included |
| `bonus_chests` | `BonusChests` | `accounts:write` | Claim the bonus chests of the channel watched for a Drop or a badge: always, on followed channels only, or never. Its channel points always count |
| `streamers_first` | `boolean` | `accounts:write` | A listed channel that counts for a campaign or badge comes before an unknown one |
| `followed_first` | `boolean` | `accounts:write` | Among the channels that give the Drop, one the account follows comes before the others, after a listed one while `streamers_first` is on (off by default) |

#### `ExclusionsType`

What is never farmed. Each entry but a channel names its sides
(`ExclusionSidesType`): at least one on. The same category, word (without
case), ignored id or channel id never twice, up to 1,000 entries per list.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `ignored` | `Array<IgnoredEntryType>` | `accounts:write` | Single campaigns, Drops and badges |
| `categories` | `Array<ExcludedCategoryType>` | `accounts:write` | Whole categories: their campaigns, and a channel streaming one for channel points |
| `words` | `Array<ExcludedWordType>` | `accounts:write` | Words matched in a campaign's or reward's name, and as a whole word in a live title for channel points |
| `channels` | `Array<ExcludedChannelType>` | `accounts:write` | The channels never watched, for anything, even while they are in the channel list |

#### `IgnoredEntryType`

An ignored Drop or badge stops itself on its own side (Drops for a `DROP`,
badges for a `BADGE`): it is never followed nor claimed. Its other sides act
on the rest of its campaign. An ignored campaign stops that campaign on each
side on.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `kind` | `IgnoredKind` | `accounts:write` | A campaign, a Drop or a badge |
| `id` | `string` | `accounts:write` | Its Twitch id |
| `campaign_id` | `string` | `accounts:write` | Optional: the campaign of a Drop or badge, filled in from the catalogue |
| `name` | `string` | `accounts:write` | Optional: its name, filled in from the catalogue |
| `category` | `CategoryEntryType` | `accounts:write` | Optional: its category, filled in from the catalogue |
| `sides` | `ExclusionSidesType` | `accounts:write` | Where it applies |

#### `ExcludedCategoryType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `category` | `CategoryEntryType` | `accounts:write` | The category |
| `sides` | `ExclusionSidesType` | `accounts:write` | Where it applies |

#### `ExcludedWordType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `word` | `string` | `accounts:write` | The word, not empty |
| `sides` | `ExclusionSidesType` | `accounts:write` | Where it applies |

#### `ExcludedChannelType`

A channel left out on every side: Drops, badges, quests, channel points, watch
streaks, raids, followed channels. It is kept by its id, so a renamed channel
stays out.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `id` | `string` | `accounts:write` | Its Twitch id |
| `login` | `string` | `accounts:write` | Its name in its address, brought up to date when it is renamed |
| `display_name` | `string` | `accounts:write` | Its name as shown, or an empty text |

#### `ExclusionSidesType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `drops` | `boolean` | `accounts:write` | Drops: a campaign's rewards but its badges |
| `badges` | `boolean` | `accounts:write` | Badges and quests |
| `channel_points` | `boolean` | `accounts:write` | A channel watched for channel points: skipped while it streams such a category or campaign, or such a word stands in its live title |

#### `CategoryEntryType`

A Twitch category.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `id` | `string` | `accounts:write` | Optional: its Twitch category id, which matches it exactly |
| `name` | `string` | `accounts:write` | Its name, matched without case when there is no id |
| `box_art_url` | `string` | `accounts:write` | Optional: its picture |

#### `BadgeSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `evolutions` | `boolean` | `accounts:write` | Farm badge evolutions, equipping the badge each one needs just before |

#### `ChannelPointsSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `accounts:write`, + `points:write` to turn on while a bet or community goals are on, in `streamers` or for the channels to come (`follow_sync`) | Farm channel points: off, no channel is watched for its channel points and no bet is placed, virtual ones included, whatever `streamers` holds |
| `strategies` | `Array<BetStrategyType>` | `accounts:write`, + `points:write` to bet with real channel points where none did, or to change a real strategy at work | The account's betting strategies, each for the channels that list it |
| `streamers` | `Array<StreamerSettingsType>` | `accounts:write` | The channels watched for channel points, in priority order |
| `rule_order` | `Array<PointsRule>` | `accounts:write` | The viewing order, each rule once: the live channels of the list compare rule by rule from the first, a rule deciding only between the channels every rule above it ties (`STREAK` while `streak_priority` is on, `GOAL` while `goal_priority` is on, `SUBSCRIBED` while `subscriber_priority` is on, `BALANCE` while `balance_priority` is on, `LIST_ORDER` by their place in the list, `MILESTONE_REACHED` for the channels a reached goal set to `LAST` lowers, which no other rule ranks); followed channels and DropsAlerts come after |
| `streak_priority` | `boolean` | `accounts:write` | A channel whose watch streak is at risk, or whose live just started with its bonus, first |
| `goal_priority` | `boolean` | `accounts:write` | A channel with a goal under way first (`goal_pending` in the snapshot): a community goal the account gives to and still can, or a channel points goal of its `milestones` not reached yet. DropsAlerts last of the list then ranks as any other channel |
| `subscriber_priority` | `boolean` | `accounts:write` | Channels the account subscribes to (more channel points) first |
| `balance_priority` | `boolean` | `accounts:write` | Channels ranked by their channel points balance (off by default), compared again only when a place frees up or a stream starts; a balance not known yet comes last |
| `balance_order` | `BalanceOrder` | `accounts:write` | Which balance comes first with `balance_priority` on |
| `prediction_history` | `boolean` | `accounts:write` | Keep every prediction seen, bet on or not, for `GET /api/predictions/export` |
| `prediction_details` | `boolean` | `accounts:write` | With `prediction_history`: also keep, for each prediction, its numbers over time, the balances around the bet, the settings and the checks at decision time, the planned and real times and the category (`GET /api/predictions/export`) |
| `prediction_retention` | `HistoryRetention \| null` | `accounts:write` | Optional: how long this account's predictions are kept. Without one, as long as the Journal (`history_retention`) |
| `follows` | `FollowsSettingsType` | `accounts:write` | Followed channels filling a free slot |
| `follow_sync` | `FollowSyncSettingsType` | `accounts:write` | “Add the channels I follow”: the channels the account follows join `streamers` by themselves |
| `support_redeem` | `boolean` | `accounts:write`, + `points:write` to turn on | Redeem DropsAlerts' Premium reward as soon as the balance there covers it (off by default) |

#### `StreamerSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `login` | `string` | `accounts:write` | The channel's login |
| `enabled` | `boolean` | `accounts:write` | Watched or not |
| `claim_bonus` | `boolean` | `accounts:write` | Claim the points bonus |
| `follow_raids` | `boolean` | `accounts:write` | Follow its raids |
| `claim_moments` | `boolean` | `accounts:write` | Claim its moments |
| `watch_streak` | `boolean` | `accounts:write` | Keep its watch streak: a reached channel points goal does not end it |
| `save_streak` | `boolean` | `accounts:write` | Save its watch streak after a missed stream: a clip of that stream, or its replay, watched while a place is free (on by default). Not read while `watch_streak` is off |
| `streak_only` | `boolean` | `accounts:write` | Watch it for its channel points only until the streak bonus of its stream is paid, or can no longer come (off by default). Not read while `watch_streak` is off |
| `community_goals` | `boolean` | `accounts:write`, + `points:write` to turn on | Give points to its community goals |
| `chat` | `ChatPresence` | `accounts:write` | When the account joins its chat |
| `strategies` | `Array<string>` | `accounts:write`, + `points:write` to add one with real channel points | The strategies that bet on its predictions, by `id`: one with real channel points at most, 5 with virtual ones. Empty: no bet goes there |
| `record_predictions` | `boolean` | `accounts:write` | Keep its predictions while `prediction_history` is on (on by default) |
| `milestones` | `Array<MilestoneType>` | `accounts:write` | Points or streak goals that lower its priority or notify once reached |

#### `PredictionSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `accounts:write` | Bet |
| `strategy` | `Strategy` | `accounts:write` | How the side is picked |
| `percentage` | `number` | `accounts:write` | The stake, in percent of the balance, from 0.1 to 100 by tenths. The bet is rounded down to a whole point, and none is placed under 10 |
| `max_points` | `number` | `accounts:write` | The most points staked at once |
| `min_points` | `number` | `accounts:write` | The balance under which no bet is placed |
| `timing` | `BetTiming` | `accounts:write` | When the bet is placed |
| `delay_seconds` | `number` | `accounts:write` | With `BEFORE_CLOSE`: how many seconds before voting ends |
| `timing_percent` | `number` | `accounts:write` | With `PERCENT`: how much of the voting time has passed, in percent |
| `stealth` | `boolean` | `accounts:write` | Never bet more than the current top bettor |
| `skip_unopposed` | `boolean` | `accounts:write` | Optional, `true` when left out: no bet while nobody has staked on another side, as it could win nothing. `false` bets all the same. `AT_OPEN` without `RULES` always bets |
| `percentage_gap` | `number` | `accounts:write` | With `SMART`: the gap, in percent, under which it takes the best odds rather than the side with the most points |
| `min_bettors` | `number` | `accounts:write` | With `SMART` and `RULES`: the fewest bettors before it bets |
| `min_elapsed_seconds` | `number` | `accounts:write` | With `WHEN_READY`: no bet before this many seconds of voting, up to 3600 (60 by default) |
| `outcome_titles` | `Array<OutcomeTitleType>` | `accounts:write` | With `OUTCOME_TITLE`: bet on the outcome one of these titles accepts, 50 at most. If several outcomes are accepted, no bet is placed (`OUTCOME_AMBIGUOUS`). A string is read as one title, equal |
| `title_filters` | `Array<TitleFilterType>` | `accounts:write` | Bet only on predictions whose title contains one of these texts, 50 at most; empty for all. A string is read as one text |
| `rules` | `Array<BetRuleType>` | `accounts:write` | With `RULES`: the betting table, 20 lines at most, read from the first |
| `min_odds` | `number` | `accounts:write` | Optional: the odds the bet must leave once placed; the stake is cut to keep them |
| `min_odds_enabled` | `boolean` | `accounts:write` | Optional, `true` when left out: `false` keeps `min_odds` without using it |
| `loss_limit` | `number \| null` | `accounts:write` | Optional: the most channel points this app's bets may lose on the channel, from 10. A stake is cut to what is left, and betting stops there once nothing is (`bet_loss` in the snapshot), until `RESUME_BETTING`, even if the limit is raised, turned off or removed. Left out, the strategy keeps the limit it has; `null` removes it |
| `loss_limit_enabled` | `boolean` | `accounts:write` | Optional, `true` when left out with a `loss_limit`: `false` keeps the limit without using it, and what was lost counts from 0 once it is back on, unless betting is stopped there |
| `filter` | `BetFilterType` | `accounts:write` | Optional: a condition the prediction must meet |
| `filter_enabled` | `boolean` | `accounts:write` | Optional, `true` when left out: `false` keeps `filter` without using it |

#### `BetRuleType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `when` | `RuleShare` | `accounts:write` | `AT_MOST`: the side with the fewest channel points holds at most `share`; `AT_LEAST`: the side with the most holds at least `share`. The bet goes on that side |
| `share` | `number` | `accounts:write` | Its share of all the channel points staked, in percent |
| `stake` | `number` | `accounts:write` | The stake, in percent of the balance, from 0.1 to 100 by tenths |
| `max_points` | `number` | `accounts:write` | Optional: the most channel points this line stakes, from 10 |
| `chance` | `number` | `accounts:write` | Optional: how often the line bets when it fits, from 1 to 99 percent, drawn once per prediction |

#### `OutcomeTitleType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `title` | `string` | `accounts:write` | From 1 to 100 characters. An outcome with this very title comes first, case and extra spaces aside. Without one, accents, emoji and end punctuation do not count either |
| `match` | `TitleMatch` | `accounts:write` | `EQUALS` (the default): the outcome's whole title. `CONTAINS`: whole words of it, so `No` accepts “No way”, never “Nobody”. Chinese, Japanese, Thai, Lao, Khmer and Burmese have no spaces between words: there, the text is looked for as it is |
| `enabled` | `boolean` | `accounts:write` | `false` keeps the title without using it (`true` by default) |

#### `TitleFilterType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `text` | `string` | `accounts:write` | From 1 to 100 characters, looked for anywhere in the prediction's title. Case, accents and extra spaces do not count |
| `enabled` | `boolean` | `accounts:write` | `false` keeps the text without using it (`true` by default) |

#### `BetStrategyType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `id` | `string` | `accounts:write` | Its own id, 40 characters at most, the only one of the account (else `INVALID_REQUEST`), kept for its bets to follow it: a strategy left out of a write is removed with its bets |
| `name` | `string` | `accounts:write` | Its name, 40 characters at most. Empty, the dashboard names it after its settings |
| `real` | `boolean` | `accounts:write`, + `points:write` to turn on | It bets the account's real channel points; `false`: virtual ones, and no real one is ever spent |
| `balance` | `number` | `accounts:write` | The virtual channel points it starts with on each of its channels, from 100 to 100000000 |
| `predictions` | `PredictionSettingsType` | `accounts:write` | How it bets, `enabled` being its own switch. `loss_limit` counts only while `real` is on, channel by channel |

What each did is in the account's snapshot, `strategy_results`: one entry for its virtual bets and one
for its real ones, refunds apart, with its balance on each channel.

#### `BetFilterType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `by` | `FilterBy` | `accounts:write` | What is compared |
| `op` | `FilterOp` | `accounts:write` | How |
| `value` | `number` | `accounts:write` | With what (a decimal number) |

#### `MilestoneType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `kind` | `MilestoneKind` | `accounts:write` | A points balance or a watch streak |
| `value` | `number` | `accounts:write` | The goal |
| `action` | `MilestoneAction` | `accounts:write` | Once reached: `STOP` (not watched for its channel points, the default), `ALONE` (watched only while no other channel of the list is live), `LAST` (ranked by the `MILESTONE_REACHED` rule of `rule_order`) or `KEEP` (unchanged). A channel points goal starts over once the balance of its live channel drops under it again |
| `notify` | `boolean` | `accounts:write` | Once reached, a notification (`KEEP` needs it) |

#### `FollowsSettingsType`

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `accounts:write` | Watch followed channels when no listed channel takes a slot |
| `claim_bonus` | `boolean` | `accounts:write` | Claim their points bonus |
| `follow_raids` | `boolean` | `accounts:write` | Follow their raids |
| `claim_moments` | `boolean` | `accounts:write` | Claim their moments |

#### `FollowSyncSettingsType`

A followed channel joins the end of the list. One unfollowed on Twitch leaves it with
its settings, only if it had been added this way; one removed by hand never comes back.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `enabled` | `boolean` | `accounts:write` | Add the followed channels by themselves (off by default) |
| `interval` | `FollowSyncInterval` | `accounts:write` | How often the followed channels are read |
| `options` | `FollowSyncOptionsType` | `accounts:write` | The settings of the channels added this way |
| `revision` | `number` | `accounts:write` | The changes made to the list so far, sent back as read: a save made on an older list never undoes them. `0` when `streamers` comes from elsewhere |

#### `FollowSyncOptionsType`

Given to every channel added by `follow_sync`, already in the list or to come; what was
changed on one of these channels stays.

| Field | Type | Permission | Meaning |
|---|---|---|---|
| `claim_bonus` | `boolean` | `accounts:write` | Claim their points bonus |
| `follow_raids` | `boolean` | `accounts:write` | Follow their raids |
| `claim_moments` | `boolean` | `accounts:write` | Claim their moments |
| `watch_streak` | `boolean` | `accounts:write` | Keep their watch streak |
| `save_streak` | `boolean` | `accounts:write` | Save their watch streak after a missed stream |
| `streak_only` | `boolean` | `accounts:write` | Watch them for their watch streak only |
| `community_goals` | `boolean` | `accounts:write`, + `points:write` to turn on | Give points to their community goals |
| `chat` | `ChatPresence` | `accounts:write` | When the account joins their chat |
| `strategies` | `Array<string>` | `accounts:write`, + `points:write` to add one with real channel points | The strategies they take, by `id` |

### Values

| Type | Values |
|---|---|
| `BalanceOrder` | `FEWEST_FIRST`, `MOST_FIRST` |
| `CloseAction` | `ASK`, `QUIT`, `TRAY` |
| `UpdateInterval` | `AT_START`, `MINUTES30`, `HOURS1`, `HOURS3`, `HOURS6`, `HOURS12`, `HOURS24` |
| `AutoLock` | `NEVER`, `MINUTES1`, `MINUTES5`, `MINUTES10`, `MINUTES15`, `MINUTES30` |
| `Theme` | `DARK`, `LIGHT` |
| `DateFormat` | `AUTO`, `DAY_MONTH_YEAR`, `MONTH_DAY_YEAR`, `YEAR_MONTH_DAY` |
| `ClockFormat` | `AUTO`, `H24`, `H12` |
| `HistoryRetention` | `DAYS30`, `DAYS90`, `YEAR1`, `UNLIMITED` |
| `NotificationMode` | `NORMAL`, `COMPACT`, `CUSTOM` |
| `DropReadyNotice` | `EACH`, `CAMPAIGN` |
| `MilestoneStep` | `EVERY5`, `EVERY25`, `CUSTOM` |
| `SummaryFormat` | `PICTURE`, `TEXT` |
| `SummaryStyle` | `APP`, `STRIP` |
| `SlotsMode` | `TWO_POINTS_CHANNELS`, `ONE_POINTS_CHANNEL`, `SINGLE_CHANNEL` |
| `SlotPurposeKind` | `DROP`, `POINTS` |
| `NoticeKey` | `FREE_PLACES`, `PREDICTION_HISTORY`, `SUPPORT_BANNER`, `SPAM_GUIDE`, `SPAM_SUGGESTION`, `CAMPAIGN_LINK`, `PINNED_RULES` |
| `FarmRowKind` | `PRIORITY_CATEGORIES`, `STEAM_GAMES`, `SUBSCRIBER_ONLY`, `BADGES`, `IN_GAME_ITEMS`, `EMOTES`, `LINKED`, `MY_CHANNELS`, `FOLLOWED_CHANNELS`, `UNLINKED` |
| `FarmSort` | `ENDING_SOONEST`, `LOWEST_REMAINING` |
| `BonusChests` | `ALWAYS`, `FOLLOWED`, `NEVER` |
| `IgnoredKind` | `CAMPAIGN`, `DROP`, `BADGE` |
| `ChatPresence` | `NEVER`, `ONLINE`, `OFFLINE`, `ALWAYS` |
| `Strategy` | `SMART`, `MOST_VOTED`, `HIGH_ODDS`, `PERCENTAGE`, `SMART_MONEY`, `NUMBER1`, `NUMBER2`, `NUMBER3`, `NUMBER4`, `OUTCOME_TITLE`, `RULES` |
| `BetTiming` | `AT_OPEN`, `BEFORE_CLOSE`, `PERCENT`, `WHEN_READY` |
| `RuleShare` | `AT_MOST`, `AT_LEAST` |
| `TitleMatch` | `EQUALS`, `CONTAINS` |
| `FilterBy` | `TOTAL_USERS`, `TOTAL_POINTS`, `ODDS`, `ODDS_PERCENTAGE`, `PERCENTAGE_USERS`, `DECISION_USERS`, `DECISION_POINTS` |
| `FilterOp` | `GT`, `LT`, `GTE`, `LTE` |
| `MilestoneKind` | `POINTS`, `STREAK` |
| `MilestoneAction` | `STOP`, `ALONE`, `LAST`, `KEEP` |
| `PointsRule` | `STREAK`, `GOAL`, `SUBSCRIBED`, `BALANCE`, `LIST_ORDER`, `MILESTONE_REACHED` |
| `FollowSyncInterval` | `MINUTES30`, `HOURS1`, `HOURS6`, `HOURS24` |
| `LocalApiReach` | `THIS_COMPUTER`, `LOCAL_NETWORK` |

## Remote access (desktop app)

**App settings › Security & proxy › Remote access** starts this same server inside the desktop app,
behind the password typed there (at least 12 characters), and shows its
address with a QR code to open it on a phone. It is controlled from the app's
own window, never through this API, and stops when the app quits.

- **Cloudflare Quick Tunnel** needs `cloudflared` installed. The server
  listens on `127.0.0.1` only; `cloudflared` publishes it at a random
  `https://…trycloudflare.com` address that changes at every start. Each
  visitor's own address (sign-in lockout, token allowlists) is read from what
  Cloudflare forwards, never `cloudflared`'s loopback one.
- **Tailscale** needs Tailscale running and signed in, with MagicDNS on. The
  server listens on this computer's Tailscale address only, reachable from
  your own tailnet devices at `http://<machine>.<tailnet>.ts.net:<port>`.

## What changed for scripts

What a version removed, renamed or made required, as its release notes announce it.

### 2.6.0

- **A stake can have a decimal**: `percentage` takes `0.5` as well as `5`, so read it as a decimal
  number. A whole one is still written without a point.
- **A strategy accepts several titles**: `outcome_title` and `title_filter`, two strings, become the
  lists `outcome_titles` and `title_filters`. A write with the old names and a string still works.
- The JSON of `GET /api/bets/export` is no longer the list of the bets: it is an object, with the
  same list in `bets`. The CSV has one more column, the last one, “Settings version”.
- In the snapshot's `limits`, `bet_percentage_min` gives way to `bet_percentage_min_tenths`, which
  holds for the lines of a betting table too: `bet_rule_stake_min_tenths` and `bet_rule_stake_max`
  are gone.

### 2.5.0

- **Bets are strategies.** A channel's `predictions` and `virtual_strategies` are replaced by
  `strategies`, a list of ids of the account's new `channel_points.strategies`. The options of the
  channels added automatically (`channel_points.follow_sync.options`) lose `predictions` too
  and need `strategies`.
- `SET_ACCOUNT_SETTINGS` also needs `record_predictions` on each channel.
- `SET_GLOBAL_SETTINGS` needs `per_account` and `virtual_bets` in `notifications.summary`.
- `RESTART_VIRTUAL_STRATEGY` no longer takes `login`.
- In the snapshot, each channel's `virtual_results` gives way to the account's
  `strategy_results`.
- `GET /api/history/predictions` also gives the predictions whose result is not known yet
  (`awaiting`).
