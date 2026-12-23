# Changelog

Every release of Twitch Miner, newest first, with the same notes as its GitHub release. After an update, the dashboard's “What's new” window lists the releases after the version the user had before.

## v2.1.0

### Features
- Channel points and Drops & badges have an “Order” tab: the order is one click away, however long your lists get.
- Search in your channel list, and add up several searches in one selection.
- A nickname for each account, shown everywhere in the app and in your notifications.
- “Add the channels I follow”, off by default: followed channels join your list by themselves, and leave it once unfollowed.
- “Redeem now” on DropsAlerts once you have the points: you confirm the cost, then see Twitch's real answer.
- “Goal under way”, in the watch order: channels with a community goal you give to, or a goal you set, come first.
- “Drop ready to claim” notification, for accounts that do not claim by themselves, with a reminder 24 hours before the end.

### Changes
- The badge collection shows the latest badge obtained first (thanks to Encore28, #28).
- Live updates cover more channels: up to 150 per account when about 20 are live, about 65 when all are, instead of 46.
- Far fewer requests to Twitch: accounts listing the same channels share one read of them.
- Pinning a campaign is enough to farm it, even when its row is off. An exclusion always comes first.
- “Only my pinned campaigns” means only those: the rows of your other choices switch off, and come back when you leave it.
- In the farming order, only the campaign being farmed shows its rewards.
- “Not linked” and “Link unknown” open what is wrong, with “Link the publisher account”.
- With “Unlinked categories” off, a campaign not linked is not sent to Twitch Alerts as a problem, unless it is farmed.
- A tall channel row shows its buttons in a column, and a narrow window folds each block of priorities and exclusions.

### Fixes
- The desktop window opens with the size, the place and the maximized state it had. On Linux with Wayland, the system picks the place.
- A campaign's bar moves while one of its rewards is farmed, like the reward's own bar.
- A long list no longer jumps while you read it and a row above changes.
- Windows, buttons and counts keep their size and their place when a number changes.

Only if you wrote your own script for the local API: `SET_ACCOUNT_SETTINGS` and `SET_GLOBAL_SETTINGS` have new required fields (`goal_priority`, `follow_sync`, `drop_ready`). Nothing changes for Docker, the apps or Home Assistant.

## v2.0.3

### Fixes
- Scrolling up a long list, like Channel points, no longer jumps back down.
- A long list no longer uses the processor for nothing while you are not scrolling.

## v2.0.2

### Features
- Interface size, from 80 % to 150 %, in the desktop app.
- Minutes left on every Drop, and the number of subscriptions a reward takes.
- One progress bar per campaign, a stretch per reward, with its dates everywhere.
- “Sync with Twitch Alerts” sends what each account is doing, under a name you choose.
- Twitch Miner's own icon in the Home Assistant sidebar.

### Changes
- Home shows each campaign with its stream, its reward and its step.
- “Recent activity” is the Journal's own table.
- Channels are selected and edited like accounts on Home.

### Fixes
- Long lists and the points spam page freeze much less.
- Pages no longer move when a time or a count changes.
- An account watching a Drop never says it has nothing to watch.
- Home Assistant diagnostics no longer hold Steam accounts or account ids.

Only if you wrote your own script for the local API: `SET_GLOBAL_SETTINGS` now also needs `interface_scale`. Nothing changes for Docker, the apps or Home Assistant.

## v2.0.1

### Features
- Every page remembers its tab, filters and view, and a link opens it just as it is.
- A refresh button on the Inventory and badges pages.
- "Send stats to Twitch Alerts" is on by default for a new account.

### Changes
- Twitch Alerts moves to ttv-alerts.com.
- An account's only linked Steam account is chosen by itself.
- A new account farms in-game items and emotes too, never unlinked categories.
- Each channel shows its place, and how many of the 46 live updates are used.

### Fixes
- The Watch order follows its rules strictly from top to bottom (#23).
- Scrolling a long channel list up, and garbled rows in the Windows app (#24).
- An account never watches its own channel.
- An unlinked game is farmed only while "Unlinked categories" is on.
- A renamed account and its new picture show without signing in again.
- A Pokémon ball whose badges you all own is no longer farmed.

## v2.0.0

### Features
- "What to farm, in order": priority categories, Steam games, badges, items, emotes. Drag the rows into your order.
- Watch one campaign and two channels for channel points at the same time.
- Farm the games you own on Steam first.
- Goals per channel, in channel points or watch streak.
- Pinned campaigns, and exclusions for Drops, badges and channel points.
- Followed channels can fill a free slot, off by default (#11).
- Purple and Gold Recap badges.
- Home Assistant integration.
- Local API with tokens and webhooks, and remote access from your phone.
- Notifications: compact or your own messages, a live preview, per account (#14).
- Your ttv-alerts.com account, with your stats if you turn them on.

### Changes
- Before you update a server: `MINER_PASSWORD` can no longer start with `change-me`: set your own, 12 characters or more.
- Before you update a server: Opened at a name like `nas.lan` or a dynamic DNS name? Add it to `MINER_ALLOWED_HOSTS`.
- Before you update a server: With `MINER_PUBLIC_URL`, a webhook to your own network needs "Allow local network addresses".
- Before you update a server: Back up the whole data folder, its new `settings.key` file included. A copy of your 1.x data is made for you.
- One Drops & badges page, as a calendar or cards.
- "Why?" says why each campaign and channel is watched.
- Clearer stats and points curves (#16).
- The code sign-in asks Twitch for less (#13).

### Fixes
- An excluded game no longer comes back with a new campaign.
- Watch streaks show their real length (#19).
- A Drops channel that earns nothing gives way to another one.

## v1.18.2

### Features
- New "Skip streams with other Drops" setting in each account's points settings, on by default: while a Drop is mined, a points channel whose stream has another campaign or quest the account can still earn (Pokémon, for example) is skipped for the next streamer of your list, so it never takes the progress of the Drop being mined. It used to cover Drops campaigns only, and could not be turned off.

### Fixes
- In Drops and points mode, the points channel no longer stops the Drop being mined (#17). It also read that channel's video, and Twitch gives an account's Drop progress to the stream whose video was read last, so the Drop stalled, often until "Twitch isn't crediting Drops minutes to this account" showed up. Now only the Drops channel reads video, and only it shows a segment count; a points channel only gets the "minute watched" signal, which still earns its points.
- When Twitch confirms that a stream no longer counts for a Drop, the miner now also leaves it alone when its streamer is in your streamer list. It used to pick that stream again right away, so the Drops slot sat on a stream that credited nothing.
- After the computer wakes from sleep, the Drops stream is no longer dropped for "no minute credited for 10 minutes".
- When a refused or ended stream was its campaign's last one, the Journal now gives that reason instead of saying that another campaign comes first or that no live channel offers the campaign.
- The warning about a finished Drop waiting for an unlinked publisher account is now also shown when "Claim drops automatically" is off.
- The campaign window no longer repeats the unlinked notice for each selected account, nor shows its link button twice: with one account, a single notice carries the link button.
- On the Spam Points page, the channel balance is read once every 2.5 seconds again, instead of up to twice, so it sends fewer requests to Twitch.
- Without Docker, the dashboard's update commands now download the server file of the version it announces before replacing the old one.
- When the data folder was written by a newer version, the start screen now links every version instead of the latest one only, and says to install that version or a newer one.

### Changes
- A campaign set aside because Twitch was not crediting it is now retried after 1 hour instead of 6 when it ends within 24 hours, and never after its end.
- The unlinked warnings now say "publisher account", like the rest of the app, in every language, with better wording in Bulgarian, Chinese (Simplified), Czech, Finnish, German, Hungarian, Polish and Romanian.

## v1.18.1

### Fixes
- The Drops slot no longer hops from stream to stream within the same campaign or badge. It keeps its stream while that stream is live, in the campaign's category and still eligible, and moves only when the stream ends, changes category, really stops offering the reward, or a higher-priority campaign takes over. Twitch's "Drops & More" list for a channel sometimes leaves out a campaign it still credits (Club Kick-Off Drop Rush, for example): that answer alone no longer drops a stream, only once Twitch has also credited no minute on it for 10 minutes, and it is ignored for watch-to-earn badges.
- The Journal now says why a Drops watch moved to another channel ("the stream ended", "the stream left the campaign's category", "its broadcast no longer offers the campaign and was credited no minute for 10 minutes", a channel of your streamer list going live…) instead of "another channel of the campaign".

### Changes
- A Drop finished on a game whose account is not linked (Battle.net for Overwatch, for example) is now a warning in the Journal, sent through your notifications with the errors, and the campaign shows a notice with a "Link the publisher account" button in the mining order and in the campaign window until the account is linked. While such a campaign is mined, its row already says that its Drops cannot be claimed.

## v1.18.0

### Features
- Settings › Proxy has a new "Proxy for dropsalerts.com", with its own Test button, for when that site is blocked where you are. Only the campaign and badge catalogue goes through it: your accounts keep their own connection to Twitch, or their own proxy (#9).
- Detailed prediction history: every prediction the miner sees is recorded, bet on or not, with each side's points, bettors and odds at the bet time and at closure, the result, and the bet placed or the reason none was. Off by default and set per account: turn it on in the account's Points tab (Apply to other accounts copies it), then export it as CSV or JSON from the Stats page (#10).

### Fixes
- While a Drop is being mined, the points slot no longer watches a channel whose game has another Drops campaign the account can still earn: Twitch credited the Drop minutes to that channel instead, and the Drop stopped progressing. The account page shows such a channel as paused, and the Journal says why.

### Changes
- The technical logs say why a badge evolution (Pokémon Evolutions and the like) is not mined: the account does not own the badge it evolves from.

## v1.17.1

### Features
- Live updates (channel points, bonus chests, Drops progress, predictions, raids) now use Twitch's current Hermes connection. If Hermes refuses a subscription or keeps failing to connect, the miner switches to the older PubSub connection on its own, says so in the Journal, and tries Hermes again 30 minutes later.
- New "Minimum bettors" setting for the Smart betting strategy (20 by default): Smart waits until that many people have bet before it follows a side.

### Fixes
- Campaigns limited to specific channels are now mined on those channels whatever category they stream, as long as Twitch offers the campaign on the stream.
- Smart betting now follows the side with the most points (the share Twitch shows) instead of the side with the most people, and takes the best odds only when the two leading sides are within the Smart gap.

### Changes
- The Journal says why each bet was placed or skipped.
- The Requests page lists Hermes traffic under its own name.

## v1.17.0

### Features
- Campaign and badge details now list the live channels that count for them.
- A day on the calendar where a category has several campaigns or badges now opens a chooser, with each one's picture, instead of picking one for you.
- Times now count seconds ("5 s ago") in every language, and the dashboard slows its animations and updates while its window is hidden or not focused, to save CPU.
- Adding a category to the Drops exclusions now offers to also exclude it from Badges: a badge campaign is skipped only when both lists hold its category.

### Fixes
- An account no longer leaves the channel it is watching for an allow-listed campaign when Twitch's "Drops & More" check comes back without that channel. Before, it could hop between channels and lose minutes.
- A channel points bonus Twitch refuses for good is no longer retried every 30 minutes.
- An excluded category is still recognized by its name when its Twitch id is missing or has changed, so the exclusion keeps working.
- A badge event in the Journal shows the badge's own icon when the category has no picture.
- Campaign and badge dialogs scroll again when the pointer is over the accounts' progress list.
- Reward tiles keep their size and columns whether or not the dialog shows a scrollbar.
- The sign-in code's copy button no longer leaves an empty gap next to the activation link.

### Changes
- The forward-auth examples in `docs/reverse-proxy/` now also show a route for scripts that sign in with `MINER_PASSWORD` as a bearer token (#7)
- Try the dashboard without installing anything, with fake accounts: https://dropsalerts.com/twitch-miner/demo

## v1.16.0

### Features
- Sign in through your reverse proxy: behind Authelia, Authentik, oauth2-proxy or any forward-auth setup, the dashboard can now trust the user your proxy passes in a header (`MINER_AUTH_HEADER`), with no second password. The header is accepted only from the proxy addresses you list (`MINER_PROXY_NETWORKS`) and for your public address (`MINER_PUBLIC_URL`), and `MINER_AUTH_USERS` can limit who gets in. `MINER_PASSWORD` keeps working as a fallback and for scripts. Settings show who is signed in and through which header. See the README and the tested examples in `docs/reverse-proxy/` (#7)
- When Twitch stops crediting Drops minutes to an account (several campaigns in a row without a single minute), the account now shows it clearly and keeps a single campaign as a probe instead of cycling through every campaign all night. Points and Twitch events keep running.

### Fixes
- Behind Traefik over HTTPS, the live updates channel (WebSocket) was refused: it now connects, with or without the new proxy sign-in.
- A repeated Twitch event whose every period gives its own reward (like a daily GTA case) is no longer set aside as "can't finish in time" when only the last periods are out of reach.
- External links show their hover icon again in lists that wrap.

### Changes
- The data source is now named Drops Alerts.

## v1.15.12

### Fixes
- Sitewide Twitch events (like the GTAVI Launch Celebration) now find a live channel in their category on their own, even with an empty streamer list. Before, the account could stay idle on "No live channel" while the category was full of streams.
- The catalogue now tells a sitewide event apart correctly, also when it covers a single category.

### Changes
- When Twitch fails to confirm a channel's "Drops & More" list, the Technical logs now show a warning instead of staying silent.

## v1.15.11

### Fixes
- Global badge events split into tracks (like the Pokemon evolutions) now progress: the miner equips the right lane before watching, as the Drops panel's Equip button does. Before, Twitch credited no minute to these badges.
- A badge whose daily watch goal is met now waits for Twitch's next daily window instead of being set aside as stalled.

### Changes
- The Drops site and API moved to dropsalerts.com; the app now reads the catalogue there and links to it.

## v1.15.10

### Changes
- Drop progress is now read from Twitch every minute while a Drop is watched, so the shown minutes follow Twitch closely and a finished Drop is claimed sooner.
- The app presents itself to Twitch as a current Chrome and Twitch app; saved accounts get the new identity once at their next start.

## v1.15.9

### Fixes
- The Log no longer lists every campaign waiting its turn behind the one being mined: it only tells about a campaign ranked higher in your order that is not mined, and why.

## v1.15.8

### Fixes
- When spade.twitch.tv cannot be reached but is not blocked by your DNS, the account now says so (check its proxy, your firewall or your connection) instead of blaming your DNS, and retries every minute, so the warning clears soon after the connection is back.

## v1.15.7

### Features
- When an update is available, the app reminds you of it each time it starts.

### Fixes
- A campaign of a priority category placed higher in your list now takes over the campaign being mined as soon as one of its channels is live in its category, as Warframe Community Drops did not (#6).
- The log now says why a campaign ranked above the one being mined is not mined: none of its channels is live in its category, or it waits because only one campaign is mined at a time.

## v1.15.6

### Features
- The update window lists what changed in every version since yours, newest first.
- Settings › About comes first, and shows the version an update brings next to the installed one.
- The log now notes each start of the app: its version, where it runs from, and whether it starts with the system.

### Fixes
- Start with the system works again after the app's file was moved or renamed (often the case with the portable version): the app now points it at its current place each time it starts.
- Server: live connections opened with the password now close when that session ends (sign-out or auto-lock).
- Interface fixes.

## v1.15.5

### Features
- The update window now shows what changed in the new version, before you install it (desktop and server).

### Fixes
- When the data folder was written by a newer version, the app now asks you to install the latest version, instead of suggesting to delete the folder. Your accounts are kept.

## v1.15.4

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.15.4 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. twitch-miner_windows_x64_portable.exe and twitch-miner_windows_arm64_portable.exe run on Windows without installing; they update themselves like the other builds. twitch-miner-server_linux_x64 and twitch-miner-server_linux_arm64 are the Docker image's server as a single file, for a Linux server without Docker: to update, replace the file and restart it.

## v1.15.3

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.15.3 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. twitch-miner_windows_x64_portable.exe and twitch-miner_windows_arm64_portable.exe run on Windows without installing; they update themselves like the other builds. twitch-miner-server_linux_x64 and twitch-miner-server_linux_arm64 are the Docker image's server as a single file, for a Linux server without Docker: to update, replace the file and restart it.

## v1.15.2

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.15.2 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. twitch-miner_windows_x64_portable.exe and twitch-miner_windows_arm64_portable.exe run on Windows without installing; they update themselves like the other builds. twitch-miner-server_1.15.2_linux_x64 and _linux_arm64 are the Docker image's server as a single file, for a Linux server without Docker: to update, replace the file and restart it.

## v1.15.1

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.15.1 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. twitch-miner_windows_x64_portable.exe and twitch-miner_windows_arm64_portable.exe run on Windows without installing; they update themselves like the other builds. twitch-miner-server_1.15.1_linux_x64 and _linux_arm64 are the Docker image's server as a single file, for a Linux server without Docker: to update, replace the file and restart it.

## v1.15.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.15.0 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. twitch-miner_windows_x64_portable.exe and twitch-miner_windows_arm64_portable.exe run on Windows without installing; they update themselves like the other builds. twitch-miner-server_1.15.0_linux_x64 and _linux_arm64 are the Docker image's server as a single file, for a Linux server without Docker: to update, replace the file and restart it.

## v1.14.6

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.14.6 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. twitch-miner_windows_x64_portable.exe runs on Windows without installing; it updates itself like the other builds.

## v1.14.5

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.14.5 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. twitch-miner_windows_x64_portable.exe runs on Windows without installing; it updates itself like the other builds.

## v1.14.4

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.14.4 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. twitch-miner_windows_x64_portable.exe runs on Windows without installing; it updates itself like the other builds.

## v1.14.3

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.14.3 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. twitch-miner_windows_x64_portable.exe runs on Windows without installing; it updates itself like the other builds.

## v1.14.2

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.14.2 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it updates itself like the other builds.

## v1.14.1

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.14.1 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it updates itself like the other builds.

## v1.14.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.14.0 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it updates itself like the other builds.

## v1.13.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.13.0 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it updates itself like the other builds.

## v1.12.1

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.12.1 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it updates itself like the other builds.

## v1.12.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.12.0 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it updates itself like the other builds.

## v1.11.1

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.11.1 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it does not update itself, download the new one here.

## v1.11.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.11.0 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it does not update itself, download the new one here.

## v1.10.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.10.0 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it does not update itself, download the new one here.

## v1.9.1

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.9.1 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it does not update itself, download the new one here.

## v1.9.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.9.0 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it does not update itself, download the new one here.

## v1.8.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.8.0 (also tagged latest) on a home server. macOS builds are not notarized: the first time, open the app, then allow it in System Settings › Privacy & Security › Open Anyway. TwitchMiner-portable.exe runs on Windows without installing; it does not update itself, download the new one here.

## v1.7.1

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.7.1 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.7.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.7.0 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.6.1

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.6.1 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.6.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.6.0 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.5.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.5.0 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.4.1

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.4.1 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.4.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.4.0 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.3.2

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.3.2 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.3.1

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.3.1 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.3.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-miner:1.3.0 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.2.6

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-drops-points-miner:1.2.6 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.2.5

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-drops-points-miner:1.2.5 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.2.4

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-drops-points-miner:1.2.4 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.2.3

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-drops-points-miner:1.2.3 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.2.2

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-drops-points-miner:1.2.2 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.2.1

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-drops-points-miner:1.2.1 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.2.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-drops-points-miner:1.2.0 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.1.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-drops-points-miner:1.1.0 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.

## v1.0.0

Download the installer for your system, or run the Docker image ghcr.io/sunkwibot/twitch-drops-points-miner:1.0.0 (also tagged latest) on a home server. macOS builds are not notarized: right-click the app and choose Open the first time.
