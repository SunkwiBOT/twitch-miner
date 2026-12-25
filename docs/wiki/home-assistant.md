# Home Assistant

The Home Assistant app, the integration and the “Webpage” card.

**Which one do I need?**

| App | Integration |
|---|---|
| Runs Twitch Miner on your Home Assistant machine. Needs Home Assistant OS. | Shows and controls Twitch Miner in Home Assistant, wherever it runs: the app, Docker, a NAS or another computer. |
| [![App Twitch Miner](https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg)](https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps) | [![Integration Twitch Miner](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration) |

They work together: the app runs Twitch Miner, and the integration brings its accounts to your dashboards and automations.

Running on a Synology, QNAP, Unraid, TrueNAS Scale or OpenMediaVault NAS: see
[`docs/nas/`](../nas/) for a guide per platform. Running Home Assistant: see the
[Home Assistant app](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/twitch-miner)
shown inside Home Assistant itself through ingress.

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" alt="The sidebar entry in Home Assistant, then the Twitch Miner dashboard"></a>
</p>

## <a name="home-assistant-integration"></a>Home Assistant integration

The **Twitch Miner** integration puts
each account in Home Assistant: its status, watched channel and category, channel
points, current and next Drop campaign with its progress, Drops claimed today and watch
streaks, an update entity for Twitch Miner, events such as a claimed Drop or badge, a
bonus chest, a raid, a won or lost prediction or a signed-out account for your
automations, and pause, resume, refresh and claim actions. It reads Twitch Miner's
[local API](../LOCAL-API.md) with a token and follows its live event stream, wherever
Twitch Miner runs (the app included). It installs from its own repository,
[home-assistant-twitch-miner](https://github.com/SunkwiBOT/home-assistant-twitch-miner), through
Home Assistant's Marketplace (or HACS): see
[`docs/HOME-ASSISTANT.md`](../HOME-ASSISTANT.md#install). Once it is set up, the sidebar
entries of the Twitch Miner app and of the Twitch Miner Proxy app show Twitch Miner's own mark
([Sidebar icon](../HOME-ASSISTANT.md#sidebar-icon)).

## <a name="home-assistant-webpage-card"></a>Home Assistant “Webpage” card

The app needs nothing for this: its sidebar entry already shows the dashboard through
ingress. For a miner running elsewhere (Docker, a NAS, the systemd server), a “Webpage”
card on a Home Assistant dashboard can show it too:

- The card is an iframe drawn by your browser, not by Home Assistant: the browser itself
  must reach Twitch Miner's address (`http://192.168.1.20:8080`). A name other than an IP
  address, `localhost` or a local name goes in `MINER_ALLOWED_HOSTS`.
- Set `MINER_FRAME_ANCESTORS` to Home Assistant's address as the browser shows it, like
  `http://homeassistant.local:8123` (list each address you open Home Assistant at).
  Without it, the browser refuses to show the dashboard inside the card.
- A Home Assistant opened over `https://` cannot show an `http://` miner: browsers block
  that mixed content. Serve Twitch Miner over HTTPS too (a reverse proxy with
  `MINER_PUBLIC_URL`, then that `https://` address in the card), or open Home Assistant
  over `http://` on your network.
- Not through Home Assistant Cloud (Nabu Casa): its remote address only forwards Home
  Assistant itself, so the card's miner address is unreachable from outside your network.
  There, use the “Twitch Miner Proxy” app, which shows a miner on another machine
  through ingress.
- Signing in from the card needs Home Assistant and Twitch Miner on the same site (same
  host name or IP, same scheme): a browser never keeps a session cookie a page from
  another site asked for in a frame, by design. With Twitch Miner over HTTPS (above) and
  `MINER_FRAME_ANCESTORS` set, the dashboard relaxes its cookie just enough to work
  cross-site too; over plain HTTP it cannot, whatever is set, and the card only ever
  shows the sign-in page again with no explanation of its own past a toast the
  dashboard adds. Put Twitch Miner and Home Assistant on the same host (or at least the
  same scheme and name) to sign in from the card, or use the ingress panel of the
  “Twitch Miner Proxy” app instead, which never leaves Home Assistant's own site.
