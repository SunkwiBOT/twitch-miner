# Twitch Miner documentation

Everything about [Twitch Miner](../../README.md) beyond its README: installing it, each feature in
detail, running it on a server, and the answers to common questions.

## Get started

- [Install](install.md): the desktop app on Windows, macOS and Linux, the server alone, and where
  the data lives.
- [Add an account](add-an-account.md): signing in with a code, the setup of each new account,
  importing a list of tokens, and applying, copying or exporting settings.
- [Open the dashboard on your phone](phone.md): with Tailscale, a Cloudflare Quick Tunnel, or from a
  server.
- [Update](update.md): signed updates, updating Docker or the server, and going back to an older
  version.

## Farm

- [Drops & badges](drops-and-badges.md): every campaign and badge, the farm list, exclusions, your
  Steam games, the inventory, and why a campaign is not farmed.
- [Channel points](channel-points.md): the channel list, the watch order, goals, followed channels,
  Channel points spam, bets on predictions and virtual strategies.
- [Journal & statistics](journal-and-statistics.md): every event and request, every prediction, the
  Statistics page, pauses, exports, and what an account's error messages mean.
- [Notifications](notifications.md): Discord, Telegram, ntfy, webhooks, desktop and browser notifications.
- [Twitch Alerts account](twitch-alerts-account.md): what signing in to ttv-alerts.com brings.

## Run on a server

- [Docker](docker.md): the compose file and every variable.
- [Reverse proxy & SSO](reverse-proxy-and-sso.md): HTTPS, single sign-on and hardening each proxy.
- [NAS](nas.md): Synology, QNAP, Unraid, TrueNAS Scale and OpenMediaVault.
- [Home Assistant](home-assistant.md): the app, the integration and the “Webpage” card.
- [Linux server](linux-server.md): the server alone, as a systemd service.

## Scripts

- [Local API & remote access](local-api-and-remote-access.md): tokens, webhooks, the live event
  stream, and the dashboard on your phone. The API itself: [`docs/LOCAL-API.md`](../LOCAL-API.md).
- [Build from source](build-from-source.md).

## Help

- [FAQ](faq.md): risks, the video, the two channels, the app password.
- [How it works](how-it-works.md): how each account picks its channels and what Twitch credits.
- [Security & privacy](security-and-privacy.md): what is protected, and what Twitch Miner sends where.
- [Comparison](comparison.md): Twitch Miner beside Channel Points Miner v2 and TwitchDropsMiner.

Something missing? [Report a bug or ask](https://github.com/SunkwiBOT/twitch-miner/issues/new), or
join the [support server](https://discord.gg/support-bots-891685895781113886).
