<p align="center">
  <img src="ui/public/logo.svg" width="112" height="98" alt="Twitch Miner logo">
</p>

<h1 align="center">Twitch Miner</h1>

<h3 align="center"><a href="https://ttv-alerts.com/twitch-miner/demo">Try the demo</a></h3>

<p align="center">
  <strong>Farm Twitch Drops, badges and channel points on as many accounts as you want, with no browser and no Twitch tab open.</strong><br>
  A desktop app for Linux, Windows and macOS, or the same web dashboard on Docker, a NAS, a Raspberry Pi or Home Assistant, <strong>from about 50 MB of RAM</strong> on a server.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/twitch-miner?label=release&color=9146FF" alt="Latest release"></a>
  <a href="https://github.com/SunkwiBOT/twitch-miner/releases"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fttv-alerts.com%2Fminer-downloads.json" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-9146FF" alt="Platforms: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/twitch-miner"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-9146FF?logo=docker&logoColor=white" alt="Docker image for amd64 and arm64"></a>
  <a href="#home-assistant"><img src="https://img.shields.io/badge/Home%20Assistant-app-9146FF?logo=homeassistant&logoColor=white" alt="Home Assistant app"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-9146FF" alt="AGPL-3.0 license"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-twitch-miner&label=views&color=9146FF&style=flat" alt="Views">
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a> •
  <a href="https://ttv-alerts.com/twitch-miner/demo">Try the demo</a> •
  <a href="docs/wiki/README.md">Documentation</a> •
  <a href="#home-assistant">Home Assistant</a> •
  <a href="https://github.com/SunkwiBOT/twitch-miner/issues/new">Report a bug</a>
</p>

<p align="center"><sub>
  <strong>English</strong> ·
  <a href="docs/readme/README.fr.md">Français</a> ·
  <a href="docs/readme/README.de.md">Deutsch</a> ·
  <a href="docs/readme/README.es-ES.md">Español&nbsp;(España)</a> ·
  <a href="docs/readme/README.es-419.md">Español&nbsp;(Latinoamérica)</a> ·
  <a href="docs/readme/README.pt-PT.md">Português&nbsp;(Portugal)</a> ·
  <a href="docs/readme/README.pt-BR.md">Português&nbsp;(Brasil)</a> ·
  <a href="docs/readme/README.it.md">Italiano</a> ·
  <a href="docs/readme/README.nl.md">Nederlands</a> ·
  <a href="docs/readme/README.pl.md">Polski</a> ·
  <a href="docs/readme/README.ru.md">Русский</a> ·
  <a href="docs/readme/README.uk.md">Українська</a> ·
  <a href="docs/readme/README.cs.md">Čeština</a> ·
  <a href="docs/readme/README.hu.md">Magyar</a> ·
  <a href="docs/readme/README.ro.md">Română</a> ·
  <a href="docs/readme/README.bg.md">Български</a> ·
  <a href="docs/readme/README.el.md">Ελληνικά</a> ·
  <a href="docs/readme/README.tr.md">Türkçe</a> ·
  <a href="docs/readme/README.sv.md">Svenska</a> ·
  <a href="docs/readme/README.da.md">Dansk</a> ·
  <a href="docs/readme/README.nb.md">Norsk&nbsp;bokmål</a> ·
  <a href="docs/readme/README.fi.md">Suomi</a> ·
  <a href="docs/readme/README.zh-CN.md">简体中文</a> ·
  <a href="docs/readme/README.zh-TW.md">繁體中文</a> ·
  <a href="docs/readme/README.ja.md">日本語</a> ·
  <a href="docs/readme/README.ko.md">한국어</a> ·
  <a href="docs/readme/README.th.md">ไทย</a> ·
  <a href="docs/readme/README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="docs/readme/README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/presentation.avif"><img src="docs/media/en/presentation.avif" alt="Video overview of Twitch Miner"></a>
</p>

## <a name="home-assistant"></a>Home Assistant

**Which one do I need?**

| App | Integration |
|---|---|
| Runs Twitch Miner on your Home Assistant machine. Needs Home Assistant OS. | Shows and controls Twitch Miner in Home Assistant, wherever it runs: the app, Docker, a NAS or another computer. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integration Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

They work together: the app runs Twitch Miner, and the integration brings its accounts to your dashboards and automations.

## Features

<table>
<tr><th>Feature</th><th width="346">In action</th></tr>
<tr>
<td><strong>Many accounts, one app</strong><br>Each account farms what its switches leave on: Drops, badges, channel points. Its Overview shows what it watches now, what comes next and why. The Home page shows the campaign each account farms, its dates and its progress bar.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="docs/media/en/accounts-mining.avif" width="320" alt="Three accounts farming at the same time, on the Home page"></a></td>
</tr>
<tr>
<td><strong>What to farm, in order</strong><br>A farm list per account: priority categories, owned Steam games, subscription required, badges and quests, in-game items, emotes, linked and unlinked categories. Drag the rows, switch one off, keep only your pinned campaigns. “Unlinked categories” can take only your priority ones. A campaign's bar has a stretch per reward: point at one for its minutes and state.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="docs/media/en/drops-order.avif" width="320" alt="The farming order: a campaign moved, a category added, then a campaign farmed first"></a></td>
</tr>
<tr>
<td><strong>Your Steam games first</strong><br>Link your Steam accounts on ttv-alerts.com, or enter your own Steam Web API key: the campaigns of the games you own get their own row in the farm list, and you hear when one can no longer finish in time. The only Steam account linked is chosen by itself.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="docs/media/en/steam-games.avif" width="320" alt="A Steam account and its owned games, then the “Owned Steam games” row"></a></td>
</tr>
<tr>
<td><strong>Every campaign and badge</strong><br>Every running Drops campaign and every global chat badge, as a calendar or as cards, with search, filters and each campaign's details. Every campaign shows its start and end dates and its time left; a reward, how many subscriptions it takes.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="docs/media/en/drops-catalogue.avif" width="320" alt="The Drops & badges page as a calendar, the cards, then a campaign's details"></a></td>
</tr>
<tr>
<td><strong>Badges and quests (beta)</strong><br>Badge Drops, Twitch quests, evolutions and Recap badges, farmed in your order; each account's badge collection.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="docs/media/en/badges.avif" width="320" alt="Every badge, an account's badge collection, then its farm list"></a></td>
</tr>
<tr>
<td><strong>Creator badges (beta)</strong><br>The badges channels give for watching them during an event, farmed on the channels of your list and the ones you follow as soon as you turn it on. Each badge can be seen and used only on its creator's channel, not on all of Twitch. A channel's subscriber and Bits badges are listed too, with your progress.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="docs/media/en/creator-badges.avif" width="320" alt="The creator badges of an account's channels, then the other badges of a channel"></a></td>
</tr>
<tr>
<td><strong>Inventory and claims</strong><br>Rewards to claim, waiting for the publisher account link, and claimed: “Claim all”, or claimed automatically.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="docs/media/en/drops-inventory.avif" width="320" alt="The Twitch inventory and “Claim all”"></a></td>
</tr>
<tr>
<td><strong>Exclusions, side by side</strong><br>Ignore a campaign, a Drop or a badge, exclude a category or a word, for Drops, badges or channel points apart; a campaign left out says why. A channel can be left out everywhere.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="docs/media/en/exclusions.avif" width="320" alt="A category and a word excluded, then a side switched off"></a></td>
</tr>
<tr>
<td><strong>Your channels</strong><br>Add them through the Twitch search, edit several at once, import a list, another account's or the followed channels; a watch order and a goal per channel. “Change” leaves the watched channel, for a while or for good.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="docs/media/en/streamer-add.avif" width="320" alt="A channel added through the Twitch search"></a></td>
</tr>
<tr>
<td><strong>Channel points</strong><br>Bonus chests, raids, moments, watch streaks, chat presence; 3 streams at once while a Drop is farmed. A watch streak is saved after a missed stream.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="docs/media/en/drops-streamers-first.avif" width="320" alt="A channel of the list watched for a Drop and for its channel points"></a></td>
</tr>
<tr>
<td><strong>Predictions</strong><br>Bet with a strategy or your own betting table, at a set time or as soon as your conditions are met, or on the outcome with the title you choose. The effect of your own bet on the odds is counted, and a loss limit stops the bets on a channel. Virtual strategies try other settings without spending your channel points, and a detailed history keeps every prediction. Off by default.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="docs/media/en/predictions.avif" width="320" alt="The betting strategies, a new one made from a betting table, then the history of the bets"></a></td>
</tr>
<tr>
<td><strong>Channel points spam</strong><br>Redeem a channel's custom reward up to 25 times in a row, each burst in the Journal.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="docs/media/en/spam-points.avif" width="320" alt="A reward redeemed 10 times, landing in the channel's chat"></a></td>
</tr>
<tr>
<td><strong>Apply to other accounts</strong><br>A change made on one account, made again on the accounts you tick, nothing else touched. Copy another account's settings in one go, or export the accounts and the settings you choose to a file.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="docs/media/en/apply-to-accounts.avif" width="320" alt="A setting changed, then applied to two other accounts"></a></td>
</tr>
<tr>
<td><strong>Journal</strong><br>Every event, every request and, if you want, every prediction, filtered by account, level and type, exported as CSV or JSON. An error message says what is going on and leads to its details.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="docs/media/en/journal-requests.avif" width="320" alt="The Journal's technical logs, filtered, then copied"></a></td>
</tr>
<tr>
<td><strong>Statistics</strong><br>Channel points, Drops, watch time and predictions over 7, 30 or 90 days, and each channel's points curve.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="docs/media/en/stats.avif" width="320" alt="The Statistics over 30 days, then a channel's points curve"></a></td>
</tr>
<tr>
<td><strong>Your stats on ttv-alerts.com</strong><br>Optional: minutes watched, points earned and Drops claimed hour by hour, viewable remotely, and Twitch Miner's live status on your phone, PC and extension. Twitch Miner sends what each account is doing (its state, what it watches, its campaigns' progress and its problems) every 15 minutes, and sooner when an account pauses or has a problem. It shows there under the name set in “Name shown on Twitch Alerts”, never the computer's name.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/site-stats.avif"><img src="docs/media/en/site-stats.avif" width="320" alt="The ttv-alerts.com account in the app settings, then an account's “Sync with Twitch Alerts”"></a></td>
</tr>
<tr>
<td><strong>Notifications</strong><br>Discord, Telegram, ntfy and webhooks: normal, compact or your own messages with a live preview and mentions of a Discord role or member, per account and in their own language. A summary of the day comes as a picture or as text.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="docs/media/en/notifications.avif" width="320" alt="The message formats: normal, compact or custom"></a></td>
</tr>
<tr>
<td><strong>Home Assistant</strong><br>An app with the dashboard in Home Assistant's sidebar, and an integration with each account's sensors, events and actions. With the integration, the sidebar shows Twitch Miner's own icon.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="docs/media/en/home-assistant.avif" width="320" alt="Twitch Miner in Home Assistant's sidebar"></a></td>
</tr>
<tr>
<td><strong>Local API and remote access</strong><br>Tokens with their own permissions, signed webhooks and a live event stream; the dashboard on your phone through Cloudflare Quick Tunnel or Tailscale.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="docs/media/en/remote-access.avif" width="320" alt="Remote access opened through a Cloudflare Quick Tunnel, with its address and QR code"></a></td>
</tr>
<tr>
<td><strong>Desktop or server</strong><br>Linux, Windows and macOS, or Docker, a NAS, a Raspberry Pi or systemd: the same dashboard, about 80 MB of memory with 5 accounts. The computer stays awake while an account farms; on a server, you choose the password in your browser.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="docs/media/en/updates.avif" width="320" alt="The desktop app and the Docker dashboard, each offering its update"></a></td>
</tr>
<tr>
<td><strong>Safe by default</strong><br>No Twitch password, sessions encrypted on disk, an optional app password, signed updates installed when you say so.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/security-lock.avif"><img src="docs/media/en/security-lock.avif" width="320" alt="An app password set, the app locked, then unlocked"></a></td>
</tr>
<tr>
<td><strong>29 languages</strong><br>Light and dark themes, a tray icon, desktop notifications; every page remembers how you left it. An interface size from 80 to 150 % in the desktop app.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="docs/media/en/basics.avif" width="320" alt="Languages, light and dark themes, a desktop notification and start with the system"></a></td>
</tr>
</table>

> [!NOTE]
> Signing in to a [ttv-alerts.com](https://ttv-alerts.com) account, in **App settings › Twitch Alerts › Twitch Alerts account**, is optional: it
> brings the Drops catalogue every 2 minutes and your stats on ttv-alerts.com. What the app sends,
> and when: [Security & privacy](docs/wiki/security-and-privacy.md).

## <a name="download"></a>Download

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Installer](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) · [portable](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe)<br><sub>ARM64: [installer](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) · [portable](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe)</sub> | [Disk image](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg)<br><sub>13 or later, Intel and Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm)<br><sub>ARM64: [AppImage](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage) · [.deb](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) · [.rpm](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm)</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner) · [Linux server](docs/wiki/linux-server.md)<br><sub>amd64 and arm64</sub> |

<details>
<summary><strong>macOS</strong>: the first launch</summary>

The macOS build is not notarized: the first time, open the app, then go to
**System Settings › Privacy & Security** and click **Open Anyway**. Terminal commands, data
folders and uninstalling: [Install](docs/wiki/install.md).

</details>

<details>
<summary><a name="docker"></a><strong>Docker</strong>: <code>compose.yaml</code></summary>

```yaml
services:
  miner:
    image: ghcr.io/sunkwibot/twitch-miner:latest
    pull_policy: always
    restart: unless-stopped
    ports: ["8080:8080"]
    volumes:
      - miner-data:/data

volumes:
  miner-data:
```

`docker compose up -d`, then open <http://localhost:8080> at once: the first person who opens it chooses the password.
Every variable, HTTPS behind a reverse proxy, single sign-on and NAS guides:
[Docker](docs/wiki/docker.md).

</details>

## Documentation

| | |
|---|---|
| **Get started** | [Install](docs/wiki/install.md) · <a name="accounts-and-channels"></a>[Add an account](docs/wiki/add-an-account.md) · [On your phone](docs/wiki/phone.md) · [Update](docs/wiki/update.md) |
| **Farm** | [Drops & badges](docs/wiki/drops-and-badges.md) · [Channel points](docs/wiki/channel-points.md) · [Journal & statistics](docs/wiki/journal-and-statistics.md) · [Notifications](docs/wiki/notifications.md) · [Twitch Alerts account](docs/wiki/twitch-alerts-account.md) |
| **Run on a server** | [Docker](docs/wiki/docker.md) · <a name="signing-in-from-a-trusted-proxy-forward-auth--sso"></a>[Reverse proxy & SSO](docs/wiki/reverse-proxy-and-sso.md) · [NAS](docs/wiki/nas.md) · <a name="home-assistant-integration"></a><a name="home-assistant-webpage-card"></a>[Home Assistant](docs/wiki/home-assistant.md) · <a name="systemd"></a>[Linux server](docs/wiki/linux-server.md) |
| **Scripts** | [Local API & remote access](docs/wiki/local-api-and-remote-access.md) · <a name="build"></a>[Build from source](docs/wiki/build-from-source.md) |
| **Help** | <a name="faq"></a>[FAQ](docs/wiki/faq.md) · <a name="how-it-works"></a>[How it works](docs/wiki/how-it-works.md) · <a name="security"></a>[Security & privacy](docs/wiki/security-and-privacy.md) · <a name="comparison"></a>[Comparison](docs/wiki/comparison.md) |

> [!WARNING]
> This project is not affiliated with Twitch. Automating an account may break Twitch's
> terms or a campaign's rules.

By the team behind [**Twitch Alerts 🔔**](https://ttv-alerts.com) and
[**Kick Alerts 🔔**](https://kick-alerts.com), the Discord bots that announce live streams and
Drops campaigns. [AGPL-3.0](LICENSE). Inspired by [DevilXD's TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner),
[Twitch-Channel-Points-Miner-v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
and their forks.
