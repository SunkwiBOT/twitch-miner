# Reverse proxy & SSO

Sign in through a trusted proxy (Authelia, Authentik, oauth2-proxy…), scripts behind it, and how to harden each proxy.

_Available from v1.16.0._

With a single sign-in in front of several self-hosted apps (Authelia, Authentik,
oauth2-proxy…), `MINER_AUTH_HEADER` skips the dashboard's own password: the proxy's
sign-in is enough. Set `MINER_AUTH_USERS` to the allowed values too, or any SSO user
signs in as admin. The router below sends every request through `forwardAuth`, so a
browser visiting the dashboard always needs the SSO up first; two more routers bypass
it for `MINER_PASSWORD`, blanking the header itself instead of dropping `forwardAuth`.
Widen either rule and a client-forged header works there too. One matches only `POST`
and `DELETE` on `/api/auth`, the password sign-in and sign-out, for a script that wants
a session cookie the ordinary way; the other matches any request carrying an
`Authorization: Bearer` header, on every path, so a script sending `MINER_PASSWORD`
that way reaches `/api/snapshot` and everything else too (see Scripts below).

The proxy must keep the request's original `Host` unchanged on its way to Twitch Miner, or
`MINER_PUBLIC_URL` never matches it and the header is silently ignored, with a warning in
the logs the first time it happens: nginx needs `proxy_set_header Host $host;`, Apache
needs `ProxyPreserveHost On`. Traefik and Caddy keep it unchanged by default, nothing to
add for either.

None of these products strip a header a client sent itself: every route from the proxy
to Twitch Miner needs its own rule that overwrites it (Traefik's `forwardAuth` only deletes
the headers listed in `authResponseHeaders`, and forwards any other client header
unchanged). Run the proxy and Twitch Miner alone on a network of their own, with a static
address for the proxy, and never publish Twitch Miner's port: anything else reaching it
(another container, a host process) could set the header itself.

Authelia behind Traefik, the two alone on `miner-net`, forwarding the signed-in user in
`Remote-User`:

```yaml
networks:
  edge: {}          # Traefik and Authelia talk here
  miner-net:        # only Traefik and Twitch Miner are on this one
    ipam:
      config:
        - subnet: 10.10.0.0/29

services:
  traefik:
    # your normal Traefik setup: entrypoints, other networks, other apps
    networks:
      edge: {}
      miner-net:
        ipv4_address: 10.10.0.2

  authelia:
    # your normal Authelia setup
    networks:
      edge: {}
    labels:
      traefik.http.middlewares.authelia.forwardAuth.address: "http://authelia:9091/api/authz/forward-auth"
      traefik.http.middlewares.authelia.forwardAuth.trustForwardHeader: "true"
      traefik.http.middlewares.authelia.forwardAuth.authResponseHeaders: "Remote-User"
      # for the scripts' router below: blanks Remote-User instead of skipping
      # auth, so a client-forged header still does not work on that route either
      traefik.http.middlewares.blank-remote-user.headers.customrequestheaders.Remote-User: ""

  miner:
    image: ghcr.io/sunkwibot/twitch-miner:latest
    networks:
      miner-net:
        ipv4_address: 10.10.0.3   # static too: an address picked at random could collide
    # no "ports": this network only reaches Traefik, from 10.10.0.2
    environment:
      MINER_PASSWORD: "${MINER_PASSWORD:?set your own in a .env file, 12 characters or more}"
      MINER_PUBLIC_URL: "https://miner.example.com"
      MINER_PROXY_NETWORKS: "10.10.0.2"
      MINER_AUTH_HEADER: "Remote-User"
      MINER_AUTH_USERS: "alice,bob"
    volumes:
      - miner-data:/data
    labels:
      traefik.http.routers.miner.rule: "Host(`miner.example.com`)"
      traefik.http.routers.miner.middlewares: "authelia@docker" # repeat on every router to Twitch Miner
      # only the password sign-in/out, for scripts with MINER_PASSWORD: bypasses
      # Authelia, never the header blanking; a wider rule would too
      traefik.http.routers.miner-api.rule: "Host(`miner.example.com`) && Path(`/api/auth`) && (Method(`POST`) || Method(`DELETE`))"
      traefik.http.routers.miner-api.middlewares: "blank-remote-user@docker"
      # any request with MINER_PASSWORD as a bearer token: bypasses Authelia
      # on every path, not just /api/auth, so a script's GET /api/snapshot
      # works too; never the header blanking either
      traefik.http.routers.miner-scripts.rule: "Host(`miner.example.com`) && HeaderRegexp(`Authorization`, `^Bearer `)"
      traefik.http.routers.miner-scripts.middlewares: "blank-remote-user@docker"

volumes:
  miner-data:
```

On the local network, without `MINER_PUBLIC_URL`, the header works too: the dashboard
then reads it only from a connection whose own address is in `MINER_PROXY_NETWORKS`, and
every other device keeps the password page. The Home Assistant proxy app uses this
with `MINER_AUTH_HEADER=X-Home-Assistant-User`, `MINER_PROXY_NETWORKS` set to Home
Assistant's address alone (like `192.168.1.5/32`) and `MINER_AUTH_USERS` set to the Home
Assistant user names allowed in.

## Scripts

A script never has the SSO's own session, so give it Twitch Miner's own password
instead, as a bearer token on every call (not just `/api/auth`), so it also reaches
routes `forwardAuth` would otherwise gate, like `/api/snapshot`:

```bash
curl -H "Authorization: Bearer $MINER_PASSWORD" https://miner.example.com/api/snapshot
```

Counted like a form sign-in and rate-limited the same way: five wrong bearers in a row
lock out that address for 30 seconds. A proxy built from scratch, not one of the five
examples below, needs its own rule for this bypass: see each example's `README.md`.

## Hardening another proxy

None of these strips a client's own copy of the header on its own: add the removal line
below before the directive that sets it from the SSO's answer, on every route to the
miner, the scripts' route included. Traefik, Caddy, nginx, Apache and HAProxy below
were each checked against a real TLS-terminating instance with a forged header, a
doubled header, and a case/underscore variant; Cloudflare Tunnel and Tailscale Serve
come from their own documentation and source, not independently tested here.

- **nginx**: `auth_request` only validates, it never touches headers by itself: a
  config that calls it but never sets `Remote-User` forwards the client's own line
  through unchanged (proven: a forged `Remote-User: admin` reached Twitch Miner verbatim
  without the next two lines). Always add
  `auth_request_set $auth_user $upstream_http_remote_user;` then
  `proxy_set_header Remote-User $auth_user;`, which overwrites it. This is never optional.
  Also `proxy_set_header Host $host;`, or `$http_host` if `MINER_PUBLIC_URL` names a
  non-default port (`$host` drops the port, and the header is then silently never
  trusted). nginx also drops any header whose name has an underscore unless
  `underscores_in_headers on;` is set, which is why `MINER_AUTH_HEADER` refuses one.
- **Caddy**: `forward_auth` with `copy_headers Remote-User` already overwrites a
  client's own copy on its own, proven, nothing else required. `request_header
  -Remote-User` right before it is harmless extra defense-in-depth, not a requirement,
  unlike Traefik, where a second router that skips `forwardAuth` entirely does need
  the explicit blank.
- **Apache**: `RequestHeader unset Remote-User` unconditionally, then
  `RequestHeader set Remote-User "…" env=AUTH_OK` from whatever validates the session,
  and `ProxyPreserveHost On` for the same `Host` requirement as above.
- **HAProxy**: `http-request del-header Remote-User` unconditionally, then
  `http-request set-header Remote-User alice if <valid-session-acl>`. HAProxy also
  never touches `X-Forwarded-For` on its own: add
  `http-request set-header X-Forwarded-For %[src]`, or a spoofed value reaches the
  miner unchanged.
- **Cloudflare Tunnel**: leave `httpHostHeader` unset (its default already forwards the
  public `Host` the client asked for); it is a tunnel, not a header-stripping proxy, so
  pair it with one of the proxies above for `MINER_AUTH_HEADER` rather than trusting it
  on its own.
- **Tailscale Serve**: `Tailscale-User-Login`. `tailscaled` already deletes any
  client-sent copy of it before adding its own, so there is nothing to strip yourself;
  what matters is that only `tailscale serve`, never a direct connection, can reach the
  miner: bind it to `127.0.0.1` and let Serve alone proxy to it.

Whichever proxy you use, test it once before trusting it: with the SSO signed out,
`curl` Twitch Miner's own address directly (bypassing the proxy, from the machine or
container it runs on) with the header set by hand, like
`curl -H "Remote-User: mallory" http://127.0.0.1:8080/api/snapshot`; it must answer
`401`, never the snapshot.

Tested, copy-paste-ready Compose examples for five common setups:

| Proxy | Example | What it shows |
|---|---|---|
| Traefik + Authelia | [`docs/reverse-proxy/traefik-authelia/`](../reverse-proxy/traefik-authelia/) | A full single sign-on stack: real Authelia, file backend, forward-auth through Traefik. |
| Caddy | [`docs/reverse-proxy/caddy/`](../reverse-proxy/caddy/) | `forward_auth` + `copy_headers`, the shortest config of the five. |
| nginx | [`docs/reverse-proxy/nginx/`](../reverse-proxy/nginx/) | `auth_request`, with the overwrite line that's easy to skip by mistake, and what happens if you do. |
| Apache httpd | [`docs/reverse-proxy/apache/`](../reverse-proxy/apache/) | No built-in forward-auth, so a small SSO-aware proxy sits between Apache and Twitch Miner instead. |
| HAProxy | [`docs/reverse-proxy/haproxy/`](../reverse-proxy/haproxy/) | Same pattern as Apache, with `http-request del-header` stripping a client's own copy. |
