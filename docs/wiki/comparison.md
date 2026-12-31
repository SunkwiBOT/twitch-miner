# Comparison

Twitch Miner beside the two best-known farming tools.

How [Twitch Miner](https://github.com/SunkwiBOT/twitch-miner)
compares with [Twitch Channel Points Miner v2](https://github.com/rdavydov/Twitch-Channel-Points-Miner-v2)
(channel points) and [TwitchDropsMiner](https://github.com/DevilXD/TwitchDropsMiner) (Drops).
Checked against their code and READMEs on 28 December 2026.

| | This project | Channel Points Miner v2 | TwitchDropsMiner |
|---|:---:|:---:|:---:|
| Drops campaigns: finds, farms and claims them | ✅ | ❌ ¹ | ✅ |
| Twitch badges: the list of every badge, each account's badges, badge Drops and Twitch quests farmed in your order (beta) | ✅ | ❌ | partly ² |
| Creator badges, the ones channels give during an event: listed with the account's progress, and farmed in your order (beta) | ✅ | ❌ | ❌ |
| Channel points: chests, raids, moments, predictions | ✅ | ✅ | ❌ |
| Predictions: your own betting table, a loss limit, the effect of your own bet on the odds, strategies tried with virtual channel points | ✅ | ❌ | ❌ |
| A watch streak saved after a missed stream, with a clip or the replay | ✅ | ❌ ³ | ❌ |
| Channel points spam: a channel's custom reward redeemed several times in a row | ✅ | ❌ | ❌ |
| Drops and channel points at the same time on one account | ✅ | partly ¹ | ❌ |
| As many accounts as you want in one app | ✅ | ❌ ⁴ | ❌ |
| Change the settings of several accounts at once, copy them from one to another, export them to a file | ✅ | ❌ | ❌ |
| Graphical interface | ✅ desktop and web ⁵ | ❌ ⁶ | ✅ desktop |
| Web dashboard for a home server (Docker), with a password chosen in the browser at the first visit, reachable over HTTPS | ✅ | ❌ ⁶ | ❌ |
| Sessions encrypted on disk, optional app password | ✅ | ❌ | ❌ |
| Interface in 29 languages | ✅ | ❌ | partly ⁷ |
| Signed updates from inside the app (desktop) | ✅ | ❌ | ❌ |
| Setup wizard for each new account | ✅ | ❌ ⁶ | ❌ |
| Channels added and edited in the interface, one at a time or several at once | ✅ | ❌ ⁶ | — |
| Channels imported by search, a list, another account or followed channels | ✅ | partly ⁸ | — |
| Discord, Telegram, ntfy and webhook notifications with images | ✅ | partly ⁹ | ❌ |
| A summary of the day, sent as a picture or as text | ✅ | ❌ ¹⁰ | ❌ |
| Calendar of every Drops campaign, with search | ✅ | ❌ | partly ¹¹ |
| Farm list by kind of reward, campaigns placed by hand, exclusions for Drops, badges and channel points apart | ✅ | ❌ | ❌ ¹² |
| Channels never watched, whatever they stream | ✅ | partly ¹³ | ❌ |
| Leave the channel being watched, for a while or for good, in the interface | ✅ | ❌ ⁶ | partly ¹⁴ |
| Your listed channels watched first for a campaign's Drops | ✅ | partly ¹⁵ | ❌ |
| Filterable event journal, a list of every prediction and one of every request, in the interface | ✅ | ❌ ⁶ | ❌ |
| The computer kept awake while an account farms (desktop) | ✅ | ❌ | ❌ |
| About 80 MB of memory with 5 accounts (Docker server) | ✅ | — ¹⁶ | — ¹⁶ |

¹ It only watches the channels on its list: it makes progress on the Drops of their
streams and claims them, without choosing a campaign.\
² A setting to farm or leave out the Drops campaigns whose rewards are badges or emotes;
no Twitch quests and no list of badges.\
³ It watches for the bonus of a live stream; a stream already missed is lost.\
⁴ One process per account.\
⁵ On your PC as a desktop app, and/or on a server (VPS, NAS, Raspberry Pi) with Docker,
with no graphical environment and no browser on that machine: the dashboard opens in any
browser.\
⁶ Configured in a Python file; its web page shows points charts and the log file.\
⁷ 21 languages.\
⁸ It can follow the channels the account follows.\
⁹ Text only, without images. It also has Matrix, Pushover and Gotify, which this project
does not.\
¹⁰ It writes a report in its log when it stops.\
¹¹ A list of campaigns with filters, without a calendar or search.\
¹² It has priority categories and excluded categories, chosen by category name.\
¹³ A blacklist, for the channels it takes from the ones the account follows.\
¹⁴ Another channel can be chosen by hand, in its window; none can be left out for good.\
¹⁵ By default, it first watches the channels on its list whose stream carries Drops (its
`DROPS` priority), but never another channel.\
¹⁶ Not measured.
