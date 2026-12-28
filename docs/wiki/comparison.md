# Comparison

Twitch Miner beside the two best-known farming tools.

How [Twitch Miner](https://github.com/SunkwiBOT/twitch-miner)
compares with [Twitch Channel Points Miner v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
(channel points) and [TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner) (Drops).
Checked against their code and READMEs in November and December 2026.

| | This project | Channel Points Miner v2 | TwitchDropsMiner |
|---|:---:|:---:|:---:|
| Drops campaigns: finds, farms and claims them | ✅ | ❌ ¹ | ✅ |
| Twitch badges: the list of every badge, each account's badges, badge Drops and Twitch quests farmed in your order (beta) | ✅ | ❌ | partly ² |
| Creator badges, the ones channels give during an event: listed with the account's progress, and farmed in your order (beta) | ✅ | ❌ | ❌ |
| Channel points: chests, raids, moments, predictions | ✅ | ✅ | ❌ |
| Predictions: your own betting table, a loss limit, the effect of your own bet on the odds, strategies tried with virtual channel points | ✅ | ❌ | ❌ |
| Channel points spam: a channel's custom reward redeemed several times in a row | ✅ | ❌ | ❌ |
| Drops and channel points at the same time on one account | ✅ | partly ¹ | ❌ |
| As many accounts as you want in one app | ✅ | ❌ ³ | ❌ |
| Change the settings of several accounts at once, copy them from one to another, export them to a file | ✅ | ❌ | ❌ |
| Graphical interface | ✅ desktop and web ⁴ | ❌ ⁵ | ✅ desktop |
| Web dashboard for a home server (Docker), with a password, reachable over HTTPS | ✅ | ❌ ⁵ | ❌ |
| Sessions encrypted on disk, optional app password | ✅ | ❌ | ❌ |
| Interface in 29 languages | ✅ | ❌ | partly ⁶ |
| Signed updates from inside the app (desktop) | ✅ | ❌ | ❌ |
| Setup wizard for each new account | ✅ | ❌ ⁵ | ❌ |
| Channels added and edited in the interface, one at a time or several at once | ✅ | ❌ ⁵ | — |
| Channels imported by search, a list, another account or followed channels | ✅ | partly ⁷ | — |
| Discord, Telegram, ntfy and webhook notifications with images | ✅ | partly ⁸ | ❌ |
| Calendar of every Drops campaign, with search | ✅ | ❌ | partly ⁹ |
| Farm list by kind of reward, campaigns placed by hand, exclusions for Drops, badges and channel points apart | ✅ | ❌ | ❌ ¹⁰ |
| Your listed channels watched first for a campaign's Drops | ✅ | partly ¹¹ | ❌ |
| Filterable event journal, a list of every prediction and one of every request, in the interface | ✅ | ❌ ⁵ | ❌ |
| About 3 MB of memory per account (Docker server) | ✅ | — ¹² | — ¹² |

¹ It only watches the channels on its list: it makes progress on the Drops of their
streams and claims them, without choosing a campaign.\
² A setting to farm or leave out the Drops campaigns whose rewards are badges or emotes;
no Twitch quests and no list of badges.\
³ One process per account.\
⁴ On your PC as a desktop app, and/or on a server (VPS, NAS, Raspberry Pi) with Docker,
with no graphical environment and no browser on that machine: the dashboard opens in any
browser.\
⁵ Configured in a Python file; its web page shows points charts and the log file.\
⁶ 21 languages.\
⁷ It can follow the channels the account follows.\
⁸ Text only, without images. It also has Matrix, Pushover and Gotify, which this project
does not.\
⁹ A list of campaigns with filters, without a calendar or search.\
¹⁰ It has priority categories and excluded categories, chosen by category name.\
¹¹ By default, it first watches the channels on its list whose stream carries Drops (its
`DROPS` priority), but never another channel.\
¹² Not measured.
