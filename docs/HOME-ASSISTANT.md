# Twitch Miner in Home Assistant

The **Twitch Miner** integration shows a miner's accounts in Home Assistant: what each
account watches, its channel points, its Drops, and the events of its journal for your
automations. It reads the miner's [local API](LOCAL-API.md) and follows its live event
stream, so states change as soon as the miner's do.

It works with every way of running the miner: the Home Assistant app (formerly add-ons), Docker,
a NAS, the server binary, or the desktop app with **App settings › Security & proxy › Local API ›
Reachable from** on **The local network**.

## Install

The integration has its own repository,
[home-assistant-twitch-miner](https://github.com/SunkwiBOT/home-assistant-twitch-miner), and
installs through Home Assistant's **Marketplace** (HACS before Home Assistant 2026.11). You need
Home Assistant 2026.10 or later.

[![Open your Home Assistant instance and open a repository in the Marketplace.](https://my.home-assistant.io/badges/marketplace_repository.svg)](https://my.home-assistant.io/redirect/marketplace_repository/?owner=SunkwiBOT&repository=home-assistant-twitch-miner&category=integration)

Or by hand:

1. **Settings › Marketplace › Add from link** (**HACS › ⋮ › Custom repositories**, type
   **Integration**, before Home Assistant 2026.11): enter
   `https://github.com/SunkwiBOT/home-assistant-twitch-miner`.
2. Open **Twitch Miner** and install it.
3. **Settings › Devices & services › Add integration › Twitch Miner**.

It has its own version, like `2026.12.0`: update it when Home Assistant offers it, whatever
the miner's version is. An update comes out only when the integration changes.

Installed before from `SunkwiBOT/twitch-miner`? It keeps working, but Home Assistant offers an
update, and asks for a restart, at every release of the miner.
[Change its repository](https://github.com/SunkwiBOT/home-assistant-twitch-miner#change-from-twitch-miners-repository)
once to avoid this: your devices, entities and automations stay.

The integration's own screens (setup, options, repairs) come in English and French, whatever
language the miner's dashboard uses; Home Assistant shows English for every other language.

## Set it up

Already running the Twitch Miner app on this same Home Assistant? Once it has started,
**Settings › Devices & services** offers it as "Discovered", already pointed at the app
and holding a read-only token it created for itself (named **Home Assistant
(discovery)** in its own **App settings › Security & proxy › Local API**, revocable there). Add it with one
click, then skip to [What you get](#what-you-get) below.

Otherwise, the integration asks for two things:

- **The miner's address**, as its dashboard answers: `http://192.168.1.20:8080`, or your
  `MINER_PUBLIC_URL` behind a reverse proxy. For the Twitch Miner app of this same Home
  Assistant, use `http://<hostname>:8080`, with the hostname its **Info** page shows (like
  `a0d7b954-twitch-miner`): Home Assistant reaches the app directly, the app's port does
  not need to be published. For the desktop app, use the address its **Local API** section
  shows, on port `8090` by default.
- **A local API token**, created in the miner's dashboard under **App settings › Security & proxy › Local API**
  (`mkt_…`, shown once). Pick:
  - **Read only** for the sensors, the events and the update entity;
  - **Control** to also pause, resume and refresh accounts and claim Drops from Home
    Assistant (the farming switches and refresh buttons only appear with it).

  A token with an address allowlist must allow Home Assistant's address. The miner
  never needs the dashboard password itself.

Home Assistant then finds the miner's accounts on its own. **Configure** on the
integration picks the accounts to show (accounts added to the miner later appear until
you leave them out) and how many channels get their own points sensor per account.

A revoked or expired token asks for a new one (**Reconfigure** changes the address too).

## What you get

One device for the miner, and one per Twitch account under it.

### Per account

| Entity | What it shows |
|---|---|
| Status | Starting, Farming, Idle, Paused or Signed out |
| Problem | On while the miner reports a problem for the account; `code` names it (like `session_expired`, `integrity_check_failed`), and when it is a read that keeps failing, `reading` says which one (`session`, `inventory` or `channels`), with `since`, `last_try` and `next_try`. A failure that passes within a few minutes is not reported |
| Watched channel | The first channel watched; `channels` lists every one, with its category, viewers and what it is farmed for (`mining`: `drops`, `badges` or `points`; `badgeless_quest` is on for a Twitch quest that gives no badge, which stays in `badges`) |
| Category | The watched channel's category |
| Channel points | Points held across every followed channel |
| *Channel* points | One per channel among the account's richest (5 by default), with its watch streak and what this session earned; `paused_for_exclusion` is on while the channel is left unwatched because an exclusion covers it or its stream. One whose channel leaves them, or your list, goes at the next start, and comes back as you had set it when the channel does |
| Drop campaign | The campaign of the Drop being watched for, with the Drop and its picture |
| Drop progress | That Drop's progress in percent, with its minutes |
| Next Drop campaign | The next campaign the account will watch, with why and how many minutes it needs |
| Drops claimed today | Drops Twitch awarded today |
| Drops to claim | Drops waiting for a claim; `drops` lists them with their ids |
| Drops waiting for a linked account | Drops watched to the end that Twitch gives only once their publisher account is linked; `drops` lists them |
| Longest watch streak | The longest current streak; `channels` lists each, `at_risk` the ones about to break |
| Live updates | Hermes, or PubSub while Hermes fails (diagnostic) |
| Farming (switch) | Off pauses the account until resumed, as the dashboard's pause does; on resumes it. **Control** token only |
| Refresh (button) | Reads the account's channels, points and Drops from Twitch again. **Control** token only |

### Per miner

| Entity | What it shows |
|---|---|
| Farming accounts | Accounts farming now, out of `accounts` |
| Live updates | PubSub when any account falls back to it, else Hermes (diagnostic) |
| Update | The installed and the latest version, with the release notes. The miner installs its updates itself (desktop app) or by hand (Docker, binary): Home Assistant only tells. Not shown for the Home Assistant app, whose updates Home Assistant already handles |

## Events and device triggers

Each account also has an **Events** entity (`event` platform), one state change per
journal entry, usable from `event.received` triggers and shown in Logbook under the
account's device.

Every account event of the miner's journal worth acting on also fires a
`twitch_miner_event` on Home Assistant's event bus, with its `type`:

| `type` | When |
|---|---|
| `drop_claimed` | A Drop was claimed |
| `drop_ready` | A Drop waits to be claimed, on an account that does not claim its Drops by itself (`drop_name`, `campaign_name`, `ends_at`; `count` alone when several are ready at once). `reminder` is `true` for the single reminder sent 24 hours before the campaign ends |
| `campaign_ready` | The same, once per campaign when nothing is left to watch in it: comes instead of `drop_ready` when the miner is set to tell whole campaigns (`campaign_name`, `count`, `ends_at`) |
| `badge_earned` | A badge Drop was claimed |
| `creator_badge_obtained` | A creator badge was obtained by watching its channel (`badge`, `channel`): it can be seen and used only on that channel, not on all of Twitch |
| `creator_badge_ready` | A creator badge waits to be claimed, on an account that does not claim by itself (`badge`, `channel`, `ends_at`). `reminder` is `true` for the single reminder sent 24 hours before its event ends |
| `creator_badge_lost` | A creator badge was lost: its event ended first (`badge`, `channel`, with the minutes watched in `current` and `required`) |
| `campaign_finished` | Every Drop of a campaign is claimed |
| `bonus_claimed` | A bonus chest was claimed |
| `prediction_placed` | A prediction was placed |
| `prediction_won`, `prediction_lost`, `prediction_refunded` | Its result |
| `betting_stopped` | A channel's loss limit is reached: betting stops there |
| `raid_joined` | A raid was followed |
| `moment_claimed` | A moment was claimed |
| `streak_recovered` | A watch streak was recovered |
| `signed_out` | Twitch ended the account's session: sign it in again |
| `signed_in` | A new account signed in |
| `sign_in_refreshed` | An account already listed signed in again: its session was refreshed |
| `paused`, `resumed` | The account was paused or resumed |
| `integrity_refused` | Twitch refused a claim over an integrity check the account cannot pass: sign it in again with the device code |
| `milestone_reached` | A channel's goal was reached, when it is set to notify (`channel`, with `points` or `count` for a watch streak) |
| `owned_campaign_unfinishable` | A campaign of a game owned on Steam can no longer finish before it ends (`campaign_name`, `category`) |
| `drop_unlinked` | A drop is done but its publisher account is not linked, so it cannot be claimed until it is (`drop_name`, `campaign_name`) |
| `campaign_unlinked` | A campaign of a priority category or of a game owned on Steam is not farmed until its publisher account is linked (`campaign_name`, `category`) |

The event also carries `device_id` (the account's device), `account_id`,
`account_login`, `account_nickname` and `account_chosen_avatar` (when it has one: its `image` is
a `data:` address a card can show), `title` (the journal's own line), `at`, and the journal entry's details
(`channel`, `campaign_name`, `drop_name`, `badge`, `points`, `bet_result`, …); the Events
entity's own attributes are the same ones, minus the identity fields its device already
carries.

The account devices offer the main ones as device triggers: Drop claimed, Drop ready to claim, badge
earned, creator badge obtained, bonus chest claimed, raid joined, prediction won, prediction lost,
betting stopped, signed out, integrity refusal.

```yaml
automation:
  - alias: Tell me when a Drop is claimed
    triggers:
      - trigger: event
        event_type: twitch_miner_event
        event_data:
          type: drop_claimed
    actions:
      - action: notify.mobile_app_phone
        data:
          message: "{{ trigger.event.data.account_login }}: {{ trigger.event.data.title }}"
```

## Actions

They need a **Control** token, and act on account devices:

| Action | What it does |
|---|---|
| `twitch_miner.pause_account` | Pauses the accounts until resumed, or for `duration` |
| `twitch_miner.resume_account` | Resumes them, whichever pause holds them |
| `twitch_miner.refresh_account` | Reads their state from Twitch again |
| `twitch_miner.claim_drop` | Claims their waiting Drops, or only `drop_id` (listed by **Drops to claim**; while Twitch refuses the Drops inventory, also by **Drops waiting for a linked account**, once you have linked it); claiming also needs the `drops:write` permission, which **Control** has |

## Repairs

**Settings › System › Repairs** shows:

- **The token is read-only**: raised while a token typed by hand has no `*:write`
  permission, so the Farming switch, the Refresh button and the actions stay hidden (the
  app's discovery token is read-only on purpose and raises none).
  Create a token with the **Control** preset and use **Reconfigure** to switch to it;
  the repair clears itself once the new token is in use.
- **{account} needs to sign in again on Twitch**: raised while the miner shows that
  account signed out (its `Status` sensor reads "Signed out"). Sign the account back in
  from the miner itself (the Home Assistant token is unaffected, only the account's own
  Twitch session); the repair clears itself once the account farms again.
- **Local API turned off in App settings**: raised while the miner's own
  **App settings › Security & proxy › Local API › Local API** switch is off, which refuses every token,
  Home Assistant's included. Turn it back on in the miner; the repair clears itself once
  the miner answers again.

A token that is revoked or has expired instead starts **Reauthenticate** on the
integration (see [Set it up](#set-it-up) above).

## Sidebar icon

Once the integration is set up, the sidebar entries of the Twitch Miner app and of the
Twitch Miner Proxy app show Twitch Miner's own mark instead of the app's stock icon, and
the icon picker of any dashboard card or entity offers it as `twitch-miner:logo`. A
browser reads the icon when it opens Home Assistant: a page already open when the
integration was added shows the entry without an icon until it is reloaded. Without the
integration, the apps keep their stock icon.

## Troubleshooting

- **The miner did not answer**: the address must be reachable from Home Assistant
  itself. A host name with a dot (not an IP address, not a `.local` name) goes in the
  miner's `MINER_ALLOWED_HOSTS`.
- **The miner refused the token**: revoked, expired, or outside its address allowlist.
- **The token lacks accounts:read**: create one with the **Read only** or **Control**
  preset.
- **Drop campaigns shown by id**: the token lacks `drops:read`, which the presets have.
- **Diagnostics** (the integration's menu **⋮ › Download diagnostics**) hold the miner's
  state without the token, the address, the accounts' names and ids, any proxy or
  notification secret, the Steam Web API key and Steam accounts, or the journal's sentences.
