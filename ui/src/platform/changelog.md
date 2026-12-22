# Changelog

Every release of Twitch Miner, newest first, with the same notes as its GitHub release. After an update, the dashboard's “What's new” window lists the releases after the version the user had before.

## Unreleased

## v2.0.2

### Features
- An “Interface size” setting in the desktop app's settings makes the whole window larger or smaller, from 80 % to 150 %, and the app opens at that size. Ctrl with + or - changes it a step at a time and Ctrl with 0 puts it back to 100 %; in a browser, the dashboard follows the browser's own zoom.
- Each Drop's progress bar says how many minutes are left to watch beside its count, wherever it counts minutes: 91/180 min · 89 min left.
- A reward that takes more than one subscription, bought or gifted, says how many: “2 subscriptions required”, on the badge cards, a campaign's rewards, the priority categories and each account's progress.
- Home Assistant: with the integration set up, the sidebar entries of the Twitch Miner app and of its proxy app show Twitch Miner's own mark instead of a stock icon, and the icon picker offers it as `twitch-miner:logo`.
- “Sync with Twitch Alerts” sends what each account is doing (its state, what it watches, its campaigns' progress and its problems) to the site's miners page every 15 minutes, and at once when an account meets an error, a warning or a new problem, pauses or resumes, or when this installation is renamed, beside its stats. A new “Name shown on Twitch Alerts” setting in the app settings names this installation there and in notifications, the installation type by default.

### Changes
- The channel list of an account's Channel points page selects like the Home page: “Select / Edit” shows the boxes and the same bar at the bottom of the page, with the count of ticked channels, “Edit”, “Remove” for the ticked channels (after asking), “Cancel” and “Done”.
- A channel or an account shows as its picture and its name, never in a box: a live channel with its LIVE badge and its name as a link, in “Edit the selection”, the new account's channels, a pasted list of channels and the accounts of a token import.
- A campaign's progress is one bar, a stretch per reward as long as its minutes. Point at a stretch, tap it or reach it from the keyboard (Tab, then the arrows) and a bubble shows that reward: its picture, name and type, its minutes, its step and whether it is done, being farmed or waiting, and for a reward finished but not claimable, why, with “Link the publisher account”. The same bar shows on the Home page, on each campaign of the farming order, which opens to each reward's own bar, and above the rewards of the campaign an account farms. A campaign's name opens it, and a reward's problem in a list is its own “Why?”, never a large notice.
- The dashboard password, the vault's, the “No connection” page and a startup problem show the same card.
- The Home page shows the campaign each account farms as its own page does: its picture, name, game, why it is farmed and dates, the stream earning it with its viewers, then its one bar and, under it, the reward in progress with its step and minutes (“Step 2 of 3”), in the list and on the cards.
- An account's name has its own line and its status badges always the next one, on the Home page, wide or narrow.
- The notice of a campaign's sheet about its publisher account can be closed: closed, it leaves its question mark where it stood, which shows it again with “Link the publisher account”.
- An account's badge names what it farms, as its switches say: “Drops”, “Badges” or “Drops & badges”, then “Channel points”, whatever its channels are watched for at that moment.
- The DropsAlerts support bar keeps its sentence at every step, full too, with its count, beside “Ready to redeem” once full, and says the premium pass is for the Discord bots Twitch Alerts, Kick Alerts and Tickets, as do the support texts.
- What a points place watches once no channel of the list is live, followed channels and DropsAlerts, is back at the bottom of the Watch order.
- A campaign always shows its dates, “From 12/16/26 to 12/23/26”, beside its time left: in its sheet, the Drops order, the campaign cards, the calendar, the Inventory and the campaign choosers.
- The account column of the Home list is only as wide as its names and badges, leaving the room to the Drop.
- An account given the only Steam account by itself says so in its Journal (“Steam account chosen”). An account left without one in 2.0.0 takes it too, its Journal saying why its owned games are farmed.
- The Spam Points button shows the cost under “Redeem”, so it is whole in every language and for any cost.
- A chat mention in the Journal wears the grey label, and the event types are ordered by what they are about: a mention after the predictions, a campaign retried after one set aside.
- A badge's dates show on its card and in the badge choosers too.
- A reward's row, on an account's page and in the Drops order, opens its campaign's sheet on that reward, as does the reward named under a campaign's bar on the Home page.
- “Recent activity”, on the Home page and on an account's page, is the Journal's own table: its columns, the account's on the Home page, while they fit, and one card per event once narrower.
- For scripts and Home Assistant: `SET_MINER_NAME` sets the name shown on Twitch Alerts; `SET_GLOBAL_SETTINGS` requires `interface_scale`, like every other field; `STEAM_LINK_TAKEN` is a new Journal kind; `CAMPAIGN_LINK` is a new notice key; a farm order's campaign farmed for its badge alone carries `drops_unlinked`; the next Drop sensor carries `starts_at`.

### Fixes
- The Channel points and Spam Points pages, and every long list, no longer freeze while opening, scrolling or waiting for a countdown.
- Nothing moves on a page any more while its live texts change: the Home list's columns, the totals, the Drops order and the catalogue's filters stay where they are as a count, a time or a search changes, and a button waiting for its answer, the Spam Points one included, keeps its size.
- An account watching a Drop's stream while its channel list is empty, or none of it is live, no longer says it has nothing to watch: its channel points side says “No channel for channel points” and why.
- In the list a “+N” opens, a row lights up under the pointer only when its name is a link.
- With “Farm Drops” and “Farm badges” both off, an inventory read by hand stays as read: its rewards to claim, their progress and the publisher accounts' link no longer leave the Inventory page within 5 minutes.
- A Drop + badge campaign farmed for its badge says its Drops wait for “Unlinked categories” only when that row is why: with “Farm Drops” off or its Drops excluded, it no longer blames that row.
- A reason a farm row is off is written whole on its tag, on more lines if needed, instead of cut.
- The cross of a channel in a new account's setup, and of a line in a token import, reads “Remove” and the name to screen readers.
- The Channel points panel of an account's settings no longer carries a sentence about Drops.
- Home Assistant: the integration's diagnostics file no longer holds the linked Steam accounts nor the Twitch accounts' ids.
- Home Assistant: the Twitch Miner app announcing itself again no longer replaces a token you gave its integration when reconfiguring it or signing in again (a Control one).

## v2.0.1

### Features
- Every page remembers how you left it: Drops or badges, calendar or cards, list or grid, its tab, sort, filters and accounts, and the last section of the settings. The app keeps them itself, so another browser or computer opening it finds them too, and the page's address shows them, so a link opens the page just as it is. A search stays in the address only, never kept.
- An account's Inventory and badges pages read its inventory again at the click of their refresh button, at most once a minute, and say when it was last read (“Last refresh”).
- Turning “Send stats to Twitch Alerts” on or off for an account tells ttv-alerts.com within a minute, instead of at the next 15-minute report.
- The site account card in App settings › Twitch Alerts links to your profile page on ttv-alerts.com (“Edit profile”), and its name and picture are read again at each sync. The sign-in says what the site is for: Twitch Miner uses it only for the Drops and badges catalogue and your stats.

### Changes
- Twitch Alerts moves to ttv-alerts.com: the app reads the Drops and badges catalogue, your account and your stats there, and its links open ttv-alerts.com.
- “Send stats to Twitch Alerts” is on by default for an account added from now on or carried over from 1.x, and sent only while the app is signed in to ttv-alerts.com; an account already in 2.0.0 keeps its setting.
- With a single Steam account linked, an account that has no Steam account takes it by itself, also right after “Check again”, so its games show in “Owned Steam games” at once. An account with a row set to “Only my pinned campaigns” never takes one by itself, and from now on one you leave without a Steam account stays so. With several linked, the row says to choose at least one.
- A new account's farm list farms every row but “Unlinked categories”: “In-game items” and “Emotes” are on too, and so are they for an account carried over from 1.x whose “Other campaigns” were on, unless it farmed only its selection. The lists of your 2.0.0 accounts keep their rows as you set them.
- For scripts and Home Assistant: a sign-in refreshed is its own event, `LOGIN_REFRESHED` (`sign_in_refreshed` in Home Assistant), so an automation on `LOGIN_COMPLETED` (`signed_in`) no longer runs for it; a catalogue ttv-alerts.com does not answer reads `ACCOUNT_UNREACHABLE` instead of `NETWORK_ERROR`.
- The followed channels' switch and their options, with DropsAlerts' place, sit in “When no channel of the list is live” above the channel list of each account's Channel points page, so a long list never pushes them out of reach; their options are no longer in the account settings.
- Each channel of the list shows its place, and the list's header counts the channels asking for Twitch's live updates against its limit of 46 per account: a channel turned on past it says it gets no raids, predictions or moments, and why.
- An action that cannot be used right now stays in its place, disabled, and its tip says why: “Claim” waits until the publisher account is linked, and DropsAlerts keeps its “Remove” button, which says to switch it off instead.
- Every sign-in, a new account or a refreshed one, ends on the same result step; refreshing the sign-in of an account you already have says so (“Sign-in refreshed”) instead of showing it as a new account, and an account that has just started shows as starting, not paused.
- A Drop earned by a live event, a Piñata broken during a stream for instance, shows as “Live event”: it is never shown as done nor farmed, since watching cannot earn it.

### Fixes
- A game in your priority categories whose publisher account is not linked is now farmed only while “Unlinked categories” is on. With that row off, a campaign whose publisher account is not linked is no longer farmed, even when “Priority categories”, “In-game items” or “Emotes” would take it, and with its “Only my pinned campaigns” on, only the pinned ones are: a campaign you placed yourself in the farming order still is, and a Drop + badge campaign is still farmed for its badge. Such a campaign says why, next to “Link the publisher account”, and the row's name opens it.
- An account's name, login and picture follow Twitch: they are read again at start, with “Refresh the account now”, once a day and as soon as the hourly session check sees a new login, so a new profile picture or a renamed account shows without signing in again. A renamed account follows its new login within the hour, even while Twitch does not answer its profile: its badges and quests are read again, so it no longer shows an empty badge collection and farms no badge until it signs in again, its chat opens under the new name, and the Journal shows its earlier lines under the new name too. An account reads its inventory only while “Farm Drops” or “Farm badges” is on, and its badge collection only while “Farm badges” is on, or when you click the refresh button of its Inventory or badges page; turning one on reads it at once.
- An account never watches its own channel, where Twitch credits neither channel points nor Drops: not for a Drop, its channel list, the followed channels or DropsAlerts. Searching for a channel no longer offers it, except when you type its own name, then it shows why it cannot be added; an import from the followed channels skips it, one already in the list stays there, never watched, and says why. The “Channel points spam” page still takes it. The DropsAlerts account itself is never offered DropsAlerts.
- The Watch order's rules apply strictly from top to bottom: with “List order” placed above subscribed channels, your list's order decides first and a subscription only breaks a tie (#23).
- A link that sends you to a setting or a list now highlights the whole panel or settings section it belongs to, its title included, not only the list inside it.
- When ttv-alerts.com is out of reach, the app says so even while signed out, since the public catalogue comes from it too, and a list it cannot read names ttv-alerts.com, never Twitch.
- A progress bar's glowing tip stays inside its bar, at 0 % and at 100 % alike.
- A category shows its picture in the badge and campaign lists as soon as Twitch Miner has seen it anywhere else.
- On the Home page, a column that watches nothing says why; a badge laid over a picture stays readable; a long list scrolls to its very end; and the address of an account written with capital letters opens that account.
- The Home list shows every channel an account watches, the Drop's channel included, not only the ones watched for their channel points.
- A ball a subscription gives (the Pokémon Holiday Collection's Great Ball) is opened only while one of the badges it holds is still missing: an account owning all three is no longer kept watching for it, and the ball's row lists the badges inside.
- The rows of a list no longer squeeze or stretch after a language switch, an action on the list or a scroll, which could leave the Watch order garbled in the Windows app, and scrolling a long channel list up no longer jumps; only a row you move slides to its place (#24).
- A side column taller than the window scrolls on its own, so its last control is always reachable, and the bar of unsaved changes never covers it.
- In the lists of recent activity, a line never repeats the account its sentence already names, and its badge is never cut: it moves under the sentence when the list is narrow.
- A row you click is clickable across its whole width and height, not only on its name: a channel of the “Channel points spam” list, and a name in the list a “+N” opens.
- Stats sent to ttv-alerts.com: an hour or a claim the site refuses is left out on its own and the rest is sent at once, instead of the whole batch being retried, and an account's hour counts at most one channel a minute.

## v2.0.0

### Features
- What to farm, in order: each account's farm list sets what comes first, row by row: priority categories, owned Steam games, subscription required, Twitch badges and quests, in-game items, emotes, linked categories and unlinked categories. Drag the rows into your order, switch one off, or keep only your pinned campaigns or badges in a row; campaigns placed by hand stay above every row, and within a row the campaign ending soonest, or the one with the fewest minutes left, goes first. “Farm Drops” and “Farm badges” turn each side off at once, and a campaign that gives both is still farmed for the side left on. Every change to the list saves at once, with “Apply to other accounts”.
- Pin a campaign or a badge, from its details or the queue, to keep it in a row set to “Only my pinned campaigns” or “Only my pinned badges”.
- Exclusions with sides: an ignored campaign, Drop or badge, an excluded category or word each stop the sides you choose, Drops, badges and channel points, from one place in each account's Drops & badges and Channel points pages and its settings. Excluded on the channel points side, a category or a word in a live title as a whole word makes the account skip that channel for the next one of the list, until its stream changes. A campaign left out says which exclusion holds it, and on which side; turning an exclusion's last side off removes it, after asking.
- One Drops & badges page for every campaign and badge, as a calendar or as cards, Drops or badges; each account has its own Drops & badges page with its farm list and queue, its campaigns, inventory, exclusions, badge collection and Steam accounts.
- Each account's Overview shows what it watches now, what comes next and why, with a “Why?” for each campaign and channel and the setting behind it.
- Settings in sections, with their contents beside them: the account settings in “Account & connection”, “Proxy”, “Channels watched at once”, “Drops & badges”, “Channel points”, “Exclusions” and “Remove”, the app settings in “General”, “Notifications”, “Twitch Alerts”, “Security & proxy” and “Update”. Every page, tab and section has its own address: a link opens it as it was.
- The local API of the desktop app answers on a port of its own, set in App settings › Security & proxy › Local API, from this computer only or from the local network.
- Channels watched at once, in the account settings: with “1 campaign + 2 channels for channel points”, the default for every account, while a Drop is farmed on a channel outside your 2 best channels, those 2 earn their channel points at the same time and the Drop's channel gets the video alone, which is enough for the Drop: 3 streams instead of 2. “1 campaign + 1 channel for channel points” keeps 2 streams, and “A single channel” watches one channel at a time, Drops & badges or channel points first as you choose. The Home page and the account page show each stream's role. If Twitch stops crediting a channel's channel points for 15 minutes, or slows the Drop down, the account goes back to 2 streams until the next broadcast, and the Journal and the account page say why (#14).
- Your Steam games first: link one or more Steam accounts on twitch-alerts.com, several per site account, or enter your own Steam Web API key and SteamID64 for a private profile, and choose under the “Owned Steam games” row of each account's farm list which Steam accounts count for it. Matching your games to Twitch categories needs Twitch Miner signed in to twitch-alerts.com: with your own key and no sign-in, the games matched before keep their category. Each library is read again every 6 hours and at launch when the last read is older, refreshed or unlinked from its own row; a Steam account unlinked on the site leaves every account that chose it, with one Journal line each. A notification says when a campaign of an owned game can no longer finish in time (#11).
- Each account's Channel points page has two tabs, the channels and their exclusions, “Farm channel points” at the top to turn its channel points off at once (with “Farm Drops” and “Farm badges” off too, the account farms nothing and stays signed in), and the Watch order beside the channel list: a watch streak at risk or its bonus first, subscribed channels, then the list's order, each rule dragged or switched off and saved at once.
- Goals, per channel: a channel points goal or a watch streak length. Once one is reached, you choose what happens: stop watching the channel (the default), watch it only when no other channel is live, watch it after the others, or change nothing, and “Notify me” sends one notification; it stays listed as reached, and a channel whose balance drops back under its goal is farmed again on its own (#12).
- Support DropsAlerts: the 24/7 Drops news channel of the Twitch Alerts and Kick Alerts bots sits at the end of the channel list, off until you turn it on. On, it only takes a channel points slot nothing else uses; its channel points buy premium days on both bots.
- Followed channels in free slots: off by default, in the account settings' Channel points section. A slot that no channel of your list fills watches a live channel the account follows on Twitch, with one set of options for all of them (#11).
- Home Assistant integration: the Twitch Miner integration, from this repository (a custom repository in HACS), puts each account in Home Assistant, with its status, watched channel, channel points, Drop campaigns and progress, and watch streaks, sends the miner's events to your automations (a claimed Drop or badge, a bonus chest, a raid, a prediction, a goal reached, a campaign of a game you own on Steam that can no longer finish…), and pauses, resumes, refreshes and claims. The Home Assistant app offers it by itself.
- Compact notifications: in App settings › Notifications, Message format, Compact sends one line per alert to Discord and Telegram, like “🎁 Bonus · Channel · +50 points · 12,340 total”, with the channel still a link and no large picture. On Discord a Normal message shows the app's logo, name, version and twitch-alerts.com (a link to the site) on its top line, with the event's sentence as its title; a Compact or Custom message ends with them in its footer. Normal keeps today's full message (#14).
- Your own notification messages: the Custom format gives each event a message written in an editor with Bold, Italic, Underline, Strikethrough, Code, Code block, Spoiler and Link buttons (a link to any address, or to `%link%`), and the variables of Twitch Alerts and Kick Alerts as chips you click in, each with what it holds (`%account%`, `%channel%`, `%points%`, `%balance%` for points; `%game%`, `%campaign%`, `%reward%`, `%minutes%`, `%required%`, `%progress%` and `%link%`, the page of the reward's game or badge on twitch-alerts.com in the notifications' language, for Drops; `%current_version%`, `%new_version%` and `%link%` to the release notes for a new version). Enter starts a new line. Every event starts from a ready-made message in the notifications' language, which follows that language until you edit it, and “Reset to default” brings it back. An emoji button shows your system's own emoji shortcut. A message longer than Discord or Telegram accept once its variables are filled in is cut with “…”, its styles closed; a message with a mistake is refused with what is wrong, unknown variables listed (#14).
- Drop progress milestones: Drop progress notifications come every 5 %, every 25 % or at your own milestones (like 50, 90 and 100), one message per update however many it passes, never every minute (#14).
- A live preview in App settings › Notifications shows each event exactly as Discord and Telegram will show it, in the chosen format, taking your own accounts, channels and Drops in turn every 2 seconds (hover over it to hold it) (#14).
- Notifications per account: in App settings › Notifications, turn off the accounts whose notifications you do not want.
- Discord messages go out under the name and picture of the account they are about, the app's for the others, without changing your webhook; a switch under the webhook address turns it off.
- The language of the notifications can be set apart from the app's on every installation, desktop app included; normal, compact and custom messages all use it.
- Twitch Recap badges: Purple Recap and Gold Recap come from watching any stream 20 minutes a day on several days, once the account owns the badge before them. Twitch Miner counts those days itself, since Twitch shows no progress for them, watches at least that much each day whenever a channel the account may watch is live (an account farming badges with “Farm channel points” off watches one channel of its list when nothing else is farmed), and stops once Twitch gives the badge; nothing is equipped. An account's Badge collection shows the days done in a new “Watched every day” panel, and the Journal says when a day is in, when it can no longer be counted because nobody was live long enough, or why a badge waits. Silver Recap is yours to get: Twitch gives it for opening your Recap, so the Badge collection shows a notice with a button to that page, and Twitch Miner never does it for you. Like the other evolutions, these badges follow “Farm badge evolutions”.
- The Inventory's Claimed tab sorts your rewards newest or oldest first, by game or by name, and remembers the choice for each account (#16).
- The Stats page and the Journal remember the accounts picked in their account filter instead of going back to all accounts (#16).
- Stats: hover over a colour of the Points per day chart, or move through it with the arrow keys, to see how many points that reason brought that day and from which channels (#16).
- A channel's points curve shows its events as readable icons, grouped with their count where they would overlap, and tells what each one is when you hover over it. Drag across the chart to zoom in on a stretch of time, click a group to spread it out, double-click to see the whole period again, or open the chart larger with its expand button (#16).
- Local API, in App settings › Security & proxy › Local API: scripts and other apps read and control the miner with tokens of their own (the Read only, Control or Admin preset or your own permissions, an expiry, allowed addresses), and receive its events as signed webhooks or a live stream. Every route, command, setting and event is in `docs/LOCAL-API.md`. Turning the auto-lock off or lengthening it takes the Admin permission, and what the desktop window does when closed or at start is changed from that window only.
- Remote access, on the desktop app in App settings › Security & proxy › Remote access: open the dashboard on your phone through Cloudflare Quick Tunnel or Tailscale, with a QR code.
- Your twitch-alerts.com account: sign in from App settings › Twitch Alerts › Twitch Alerts account with a code or a QR code, then turn on “Send stats to Twitch Alerts” in the settings of each account you want to follow on twitch-alerts.com: its stats of minutes watched, points earned and Drops claimed, hour by hour, to view them remotely and soon for a recap of your year, and what it farms, every 15 minutes. Off by default; “Manage my data on twitch-alerts.com” opens the page where the stats already sent are deleted.

### Fixes
- A channel or other external link no longer leaves an empty gap after its name: its icon only shows while you hover over it or focus it.
- An excluded game is no longer farmed again when a new campaign of it appears. Twitch credits the Drops of whatever channel Twitch Miner watches, channel points channels included: a channel streaming a campaign you ignore or exclude is skipped for its channel points too, even while no Drop is farmed, and the Channel points page and the Journal say why.
- A broadcast Twitch refused for a campaign (its “Drops & More” leaves the campaign out and no minute was credited for 10 minutes) is tried again after 6 hours instead of staying out until the stream ends: a channel streaming 24/7, alone in its campaign, is farmed again.
- “Watch Drops & badges on my channels for channel points” now works for badges too: a live channel of your list in the badge's category comes first, so the Drops slot earns its channel points as well. Another stream is only a fallback, stays while it is eligible, and gives way only when one of your channels goes live for the same reward (#15).
- The Stats page gives each series of its charts its own colour in the light theme too, where two of them were the same purple.
- Each channel's watch streak in the Channel points page shows its real length: it read 0 for every channel, so the streak at risk priority and the watch streak goals never acted on it either (#19).

### Changes
- Settings of Twitch Miner 1.13 to 1.18 are carried over to the farm list, the exclusions and their sides and the pins.
- The Journal and the notifications tell every event in your language, a session renewed, a channel ban, a goal farmed again, a claim refused, a failed bet or a blocked watch beacon included.
- Discord messages start with the event's sentence, under the app's logo and a title naming Twitch Miner, its version and twitch-alerts.com; a chat mention's message is quoted in a code block, whatever it holds.
- The Journal keeps its table down to 1280 px wide, its Event column taking a little less room.
- The Journal says why a prediction got no bet: closed before the bet time (the channel locked it early), balance at or under the minimum to bet, the bet condition not met, a stake under Twitch's minimum, Smart waiting for more bettors, betting off for the channel, the account or channel paused, or Twitch closing it first. One line per prediction and reason, in the Journal only: Recent events and notifications keep showing placed bets and results (#19).
- The app says it farms Drops, badges and channel points, in every language: no more “mine” or “mining” in its pages and its Home Assistant integration.
- The account list shows each account's state as a soft light at the end of its row: a running account's breathes and no longer has its play icon, starting is blue, paused grey. “Problem” is split in two: an Error, in red, means the account cannot farm until you act (Twitch refused its sign-in or its integrity check, or its proxy cannot be used); a Warning, in amber, means it still farms or tries again at the next pass (a network blip, a refused claim, a blocked minute beacon, a save that failed). The account page's notice takes the same colour.
- A Drop's progress bar fills when it appears; the Drop being farmed slides slow stripes and glows at its tip, a Drop no account is farming right now (paused, in error…) is grey and still, and a finished Drop turns green with a “Done” check.
- Before a version with a new major number (2.0 after 1.x) first opens the data folder, it keeps a copy of it, database and key files, in a `backups` folder inside it (`backups/1.18.2-2026-12-12`, for example), and the log says where.
- Servers: a `MINER_PASSWORD` that starts with `change-me`, like every example value of the documentation (`change-me-12-characters-minimum` included), now stops the start, with what to set and where in the server's log. Set your own password, 12 characters or more, before you update.
- Servers: without `MINER_PUBLIC_URL`, the dashboard answers at an IP address, `localhost`, a name without a dot, or a name ending in `.local`, `.home.arpa` or `.internal`. Any other name it is opened at now goes in `MINER_ALLOWED_HOSTS`, or the dashboard answers with a page saying so: a name ending in `.lan`, `.home` or `.localdomain` (`nas.lan`, the name many routers give), a Tailscale `*.ts.net` name, a dynamic DNS name.
- Servers with `MINER_PUBLIC_URL`: the notification webhook no longer reaches an address of the server's own network (Home Assistant, n8n…) unless “Allow local network addresses”, under the webhook in App settings › Notifications, is on. The desktop app and servers without a public address are unchanged.
- The catalogue, the badges and your account now come from twitch-alerts.com: the catalogue's proxy setting is now the twitch-alerts.com proxy, kept as it was.
- Proxies and notification credentials are sealed with a new `settings.key` file in the data folder: a backup must keep the whole folder, that file included.
- An account banned or timed out in a channel no longer watches it: the channel is skipped, and the Journal says so once.
- A pasted token that Twitch's integrity check refuses for claims no longer fails a claim every 20 seconds: the account waits 6 hours before trying again and tells you to sign in again with the code.
- A Drops channel on which Twitch credits no minute for 10 minutes gives way to another live channel of the campaign for 30 minutes; the campaign is only set aside once every channel had its turn.
- Ignoring a campaign, from its details or the farming order, now offers to exclude its game, future campaigns included, for its Drops and its badges alike; existing ignored campaigns can be turned into excluded games.
- The warning about a finished Drop waiting for an unlinked publisher account has a switch in App settings › Notifications, “Drop waiting for account linking”, and one for “Owned game: not enough time left”, both on: they used to come whatever you chose, only an account turned off stopped them.
- On a phone, a page's tabs stay on one line and scroll sideways, with their scrollbar shown, instead of wrapping onto a second line.
- Signing in with a code asks Twitch only for what the miner uses: your account and the chat. The follow and block permissions are gone; already signed-in accounts keep working, and signing in again gives the shorter list (#13).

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
