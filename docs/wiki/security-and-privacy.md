# Security & privacy

How sessions, passwords and settings are protected, and what Twitch Miner sends and where.

- **Your sessions, protected.** No Twitch password: you sign in on `twitch.tv/activate`,
  from your browser. Sessions are encrypted on disk, and you can revoke them in your
  [Twitch settings](https://www.twitch.tv/settings/connections). On the desktop, an
  optional app password locks the app: nothing is farmed until it is typed. With Docker,
  the dashboard has its own password, locks itself after a few minutes without activity
  and runs over HTTPS behind a proxy. Five wrong passwords in a row block the IP address
  for 30 seconds.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="../media/en/security-lock.avif" alt="The padlock: the app locked, then unlocked with its password"></a>

- A global or per-account proxy, and a proxy for all ttv-alerts.com traffic (the campaign and
  badge catalogues, the sign-in, the stats and the live status) when ttv-alerts.com is blocked
  where you are, which leaves your accounts' Twitch traffic as it is.
- Tokens are sealed with AES-256-GCM. The key is either a random `master.key` next to the
  database (default, nothing to do) or derived from the app password with Argon2id.
- Proxies and notification credentials (Discord webhook, Telegram bot, ntfy topic and token, webhook address and
  `Authorization`) are sealed too, with a random `settings.key` next to the database,
  never with the app password, so they stay usable while the app is locked. A copied
  `miner.db` does not reveal them; a copy of the whole folder does.
- The data folder and the log folder are private (`0700`): only the user that runs the
  miner can open them.
- The dashboard password chosen at the first visit is kept as an Argon2id hash, in
  `dashboard-password` in the data folder. Until it is chosen, only the page that asks for it
  answers. Whoever opens that page first chooses it: open it before exposing the server to the
  Internet, or set `MINER_PASSWORD`. The log says it at each start without a password, and from
  which address it was chosen. A data folder already in use never opens that page by itself: without
  its password, the server refuses to start. A file named `choose-password`, created there, asks for
  a new one, and choosing it revokes every local API token.
- The HTTP dashboard checks the password in constant time and uses HttpOnly,
  SameSite=Strict cookies (`Secure`, with the `__Host-` prefix, behind HTTPS). The
  server keeps only a SHA-256 of each session. It ends a session after 30 days or at
  sign-out. It checks the session before reading any request body and limits bodies to
  256 KiB.
- After 5 wrong passwords in a row from one IP address (sign-in form or bearer), that
  address waits 30 seconds. The server answers `429` with `Retry-After` without looking at
  the password. Each wrong password also takes half a second to answer.
  Past 30 wrong passwords in a minute from one connection address, a shared proxy
  included, that address gets one try every 2 seconds: guessing slows down and nobody is
  locked out.
- Outside your network, put the dashboard behind an HTTPS reverse proxy with
  `MINER_PUBLIC_URL` (see [Docker](docker.md)).
- Twitch Miner only talks to `twitch.tv`, `ttvnw.net`, `jtvnw.net`, `twitchcdn.net`,
  `ttv-alerts.com`, the notification targets you configure and Steam: `api.steampowered.com`
  with your own Steam Web API key, and the pictures of your Steam games and accounts from
  `media.steampowered.com` and `steamstatic.com`. Signed in to
  ttv-alerts.com, it sends the app's version, system and uptime, the name set in **Name shown
  on Twitch Alerts** in the app settings (the installation type by default, never the
  computer's name), and each account's Twitch name and id with whether it syncs, in a live
  status every 15 minutes, sent sooner when an account turns to an error, a warning or a pause,
  meets a new problem or has an event to tell; for an account with
  **Sync with Twitch Alerts** on, also its minutes watched, Drops claimed and channel points earned per hour,
  and its sheet: its state, every channel it watches, the campaign farmed for Drops with each
  Drop's progress, its problems and the next campaigns in its queue. No Twitch token, cookie,
  proxy or host name is ever sent. ttv-alerts.com's
  answer may tell the app that one of your accounts is also reported, right now, by
  another installation signed in to the same ttv-alerts.com account (never which
  one, only when it was last seen): shown as a warning on that account's page, so you
  know to stop one of the two. The app (desktop and
  Docker) checks for new versions and their notes on `github.com` and `api.github.com`,
  and the desktop app downloads them from the project's GitHub releases. They are signed:
  only the version shown is installed. What ttv-alerts.com does with this data:
  [its privacy policy](https://ttv-alerts.com/privacy#miner).

## Source code and licence

Twitch Miner is open source, under the [AGPL-3.0](../../LICENSE) licence. The version number at the
bottom of the menu, and **Source code** in the app settings, open the source of the version you
run. If you change Twitch Miner and let other people use yours, over a network included, offer them
your source too: set `repository.url` in `package.json` to your own repository before you build, and
those links open it.
