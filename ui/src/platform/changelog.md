# Changelog

Every release of Twitch Miner, newest first, with the same notes as its GitHub release. After an update, the dashboard's “What's new” window lists the releases after the version the user had before.

## v2.6.0

### Features
- **Accepted titles**: a strategy can bet on the outcome with any of several titles. Each one “equals” the whole title, or is a word it “contains”; a click changes it, or turns it off without losing it.
- “Add a list” adds the titles of your other strategies, on any account, and two ready lists, yes and no in many languages.
- A field says at once whether an outcome's title is accepted, and by which title.
- “Only predictions whose title contains” takes several texts: any one is enough.
- In your own notification messages, new variables for the bets: `%result%`, `%result_icon%` (🟢, 🔴 or ⚪), `%profit%`, `%stake%`, `%outcome%` and `%odds%`. The preview shows a bet won, lost and refunded.
- “No bet when nobody has staked on another side” is now an option of every strategy, on by default. Turned off, the bet is placed all the same.
- A stake can be a fraction of a percent, such as 0.5%, in every strategy, real or virtual.
- In a strategy's history, “No bet” counts its predictions without a bet by reason.
- The JSON export of the bets also holds these counts and the settings that decided each bet.

### Changes
- When no outcome has exactly your title, accents, emoji and end punctuation no longer count: `Yes` then also takes `YES!! ✅`. This holds for the strategies you already have. Accents no longer count either in the text a prediction's title must contain.
- If several outcomes have an accepted title, no bet is placed, and the Journal says so.
- In your own messages, a part whose variable is empty is left out with its words: `Stake: 500 · Odds:` reads `Stake: 500`.
- **Tickets**, our Discord ticket bot, is linked to [its site](https://tickets.sunkwi.com) wherever the app names it, and has its dashboard in what DropsAlerts' points unlock.
- On the Home page, the list of accounts also says when a channel is watched because the account follows it, to support DropsAlerts, or for a daily badge.
- A channel watched only for the minutes of a daily badge is told as such, in the Journal too, and no longer as watched for its channel points.

### Fixes
- After a restart, the result of a bet placed before it says what it had staked.
- On Windows, installing a new version over an older one no longer turns off the start with the computer.
- On Windows, the save window opens in your Downloads folder, no longer in a Windows system folder.
- The name of an exported file holds today's date in your time zone.
- On Windows, a password field shows one eye, no longer two.

If you wrote your own script for the local API: `percentage` can have a decimal, a strategy's titles are lists, and the JSON export of the bets changed, as [its page](https://github.com/SunkwiBOT/twitch-miner/blob/main/docs/LOCAL-API.md#what-changed-for-scripts) explains. Nobody else has anything to do.

## v2.5.0

### Features
- **Betting strategies**, in a new “Bets” tab: each has a name, settings and channels, and is virtual or real as you choose.
- Your bets do not change: channels with the same settings now share a strategy.
- A history of each strategy's bets, real and virtual apart, with what was won or lost. It can be exported.
- Virtual strategies show their starting balance beside their virtual balance.
- **Move your accounts to another computer**: the export can include their sign-in, which a password can protect.
- The summary of the day can come as one message per account, and can include your virtual bets.
- The prediction history can leave out the channels you choose.

### Changes
- The app asks, and names the accounts, before a copy or an import turns on real bets on accounts you already have.
- A channel stopped at its loss limit stays stopped until you turn betting back on.
- In the Journal, repeated lines are one line with a count, such as ×12.
- The window of a campaign or badge says why an account does not have it.
- The Journal shows every recorded prediction, even without a bet.
- One bar saves your changes on every page, and the lists of accounts or channels to tick have a search.

### Fixes
- While Twitch refuses the Drops inventory, a finished Drop waiting for its publisher account has a “Claim” button: press it once the account is linked. A claim whose answer was lost is sent again.

If you wrote your own script for the local API: `SET_ACCOUNT_SETTINGS`, `SET_GLOBAL_SETTINGS`, `RESTART_VIRTUAL_STRATEGY` and what you read of the bets changed, as [its page](https://github.com/SunkwiBOT/twitch-miner/blob/main/docs/LOCAL-API.md#what-changed-for-scripts) explains. Nobody else has anything to do.

## v2.4.1

### Features
- Beside a channel's balance, the name that channel gave its channel points (Kappas, for instance), in your lists, the overview, the bets and the notifications.

### Changes
- The rows of your channels' list are almost half as tall, and those of the priority categories are thinner too, so more fit on the screen. On a touch screen, their buttons stay large.
- The arrows and the grip that move a row have no dark box around them any more: the picture behind the row starts after them. The buttons on the right have none either.
- The figures of a channel's row say what they are when you hover, focus or tap them: the balance, what was earned since the app started, the viewers and the watch streak.

### Fixes
- A Twitch quest that gives an item, such as Minecraft's, is no longer called a badge: it now says “Quests”, on the overview, the Home page and in the Journal. Lines already in the Journal keep “Badges”. “Farm badges” is now “Farm badges & quests”, as it turns both on.
- On an account with a very long history, Twitch can refuse the whole Drops inventory for hours. Twitch Miner now asks for its running campaigns one by one, and farms and claims those Twitch answers for. If Twitch answers for none, it goes on with the last inventory this version read, even after a restart, and says when that was. Without one, no Drop is farmed until Twitch gives it. Finished Drops whose publisher account is not linked wait for the link, as usual; while Twitch refuses the inventory, they can take a few hours to be claimed once you link it.
- On a Mac, remote access now also looks for `cloudflared` and Tailscale where Homebrew, MacPorts and the Tailscale app put them. Opened from the Finder, the app used to say they were not installed.
- If you had v2.4.0, since withdrawn: on an account whose inventory Twitch refuses, it kept claiming Drops whose publisher account is not linked, warned about each one, and stopped watching for minutes. This is fixed.

## v2.3.0

### Features
- A campaign about to be missed goes first when the others can still finish after it. The option, on by default, is under “Then, order by”.
- Leave the channel an account watches with “Change”, on its overview: for 30 minutes, or for good with “Never watch this channel”.
- A watch streak is saved after a missed stream, with a clip or the replay, within the 24 hours Twitch gives. A channel can also be watched “Only for the watch streak”.
- A “Summary of the day”: one message at the hour you choose, with what your accounts earned and what needs you, as a picture or as text.
- Notifications on your phone through ntfy, an app that needs no account.
- The desktop app keeps the computer awake while an account farms. The screen can still turn off.
- On a server, you choose the dashboard's password in your browser, the first time you open it. `MINER_PASSWORD` still works.
- The virtual strategies of every channel are in one tab, the best one first.
- Two new ways to choose a channel: one you follow first for a Drop, and the rule “Channel points balance” in the “Watch order”.
- Twitch quests of one category, such as Minecraft's, are farmed on the channels that offer them.
- A picture for each account, drawn at random, beside its nickname.

### Changes
- Twitch Miner is now under the AGPL-3.0 licence. The version number at the bottom of the menu opens the source of the version you run.

### Fixes
- When two campaigns give the same reward, both are farmed. A claim that Twitch shows late is no longer announced as failed.
- A watch streak already paid is no longer watched for again, after a restart for instance.
- A channel whose channel points are off no longer keeps a place, and a renamed channel keeps its place and its options. A channel kept for when no other is live is watched again when the others cannot be.
- Buttons and names are no longer cut on phones, and the top bar stays on one line on a laptop.

If you wrote your own script for the local API: `SET_ACCOUNT_SETTINGS` and `SET_GLOBAL_SETTINGS` have new required fields (`rescue_ending`, `followed_first`, `balance_priority`, `balance_order`, `exclusions.channels`, `save_streak`, `streak_only`, `keep_awake`, `notifications.ntfy`, `notifications.summary`), and `CLAIM_DROP` can answer `202` while Twitch has not delivered the reward yet. Nobody else has anything to do.

## v2.2.0

### Features
- “Farm creator badges”, off by default, gets the badges channels give for watching them during an event, on the channels turned on in your list and on every channel you follow. A channel turned off in your list gives none, even followed. Each badge can be seen and used only on its creator's channel, not on all of Twitch. Once on, they are farmed by default after in-game items, emotes and linked categories; to change that, move the rows “My channel list” and “Channels I follow” in “What to farm, in order” (#18).
- The “Creator badges” tab of the Drops & badges page lists each badge with its channel, its minutes, its dates and why it cannot be farmed. The ones for subscribers and first gifters are only shown (#18).
- “Other badges of a channel”, on the same tab, shows the subscriber and Bits badges of the channel you choose, its rankings, which ones the account has, and how far it is toward the others. They are never farmed (#18).
- “Keep minimum odds after my bet” cuts the stake so that your own bet does not bring the odds under your minimum (#27).
- “Loss limit on this channel” is the most your bets can lose there. Each stake is cut to what is left, and betting stops once nothing is. Wins bring the count down, and only you turn betting back on (#27).
- “My betting table” gives a stake to each share of the channel points a side can hold, with its own maximum and an optional chance. You can copy it as text, or paste someone else's (#27).
- “As soon as the conditions are met” bets once every condition is met, not at a fixed time. By default it waits one minute after voting opens: a shorter prediction gets no bet unless you lower “Not before (seconds after voting opens)”. If the conditions are never met, the Journal says why (#22).
- You can bet on “The outcome with the chosen title”, and only on the predictions whose title contains your words (#22).
- “Virtual strategies” try other settings on real predictions with virtual points only, up to 5 per channel. You see their balance, net profit, ROI, win rate and maximum drawdown (#22).
- “Detailed prediction history”, off by default, keeps the numbers over time, the balances, the settings and the checks of each prediction. Predictions can also be kept longer than the Journal (#22).
- “Every prediction” in the Journal, off by default, shows each prediction that ended with its sides, its winner, and why no bet was placed.
- “Unlinked categories” can take “Only my priority categories”. Their campaigns are farmed even without a linked account, and those of every other category are not. It is the default for a new account; the accounts you already have keep their choice.
- The mentions you write in your Discord messages now notify a role, a member, @everyone or @here, even in the messages you already have. A mention inside a channel name, a title or a chat message never does.

### Changes
- The Home Assistant integration has its own repository, and asks for an update only when it changes. If you already use it, [change its repository once](https://github.com/SunkwiBOT/home-assistant-twitch-miner#change-from-twitch-miners-repository) (thanks to Encore28, #29, #30).
- No bet is placed when nobody has bet on another side, as it could win nothing. “As soon as voting opens” still bets first, unless you use a betting table.
- “Farm channel points”, once off, also stops the account's bets, which used to go on with real channel points. Its virtual strategies stop too.
- “Try on DropsAlerts”, in Channel points spam, also opens the channel on Twitch. Follow it to get the channel points to try with.
- Every amount of channel points is in bold with the channel points icon beside it. A channel with its own points shows its own icon.
- “Export the settings…”, on the Home page, asks which accounts and which settings go into the file. An import says what the file holds and changes nothing else. The files you already have still work.
- “Copy from another account”, in an account's settings, is now the one place to copy its Drops settings, its channel points settings or both. It says what it replaces before it does.
- The banner that says you are not signed in has a “More info” button, which tells what signing in is for.
- A message that says something is off, paused or signed out has the button that puts it right, or a link to its setting. The name of a page, a list or a setting in a sentence is a link to it.
- A switch you turn off keeps what is set under it, shown dimmed. A minimum, a condition or a choice comes back as it was.
- In the Journal, the icon on the left of a line tells the kind of event. The picture of a campaign, a Drop or a reward stands beside its name, everywhere the app names one in a sentence.
- The queue, on its page and on the account's Overview, also shows the campaigns that are skipped, at the place they would have. Each group stays closed until you open it, with the same rows as the others, dimmed. “Why?” on each one says what keeps it out, and takes you to the setting that decides. A button hides or shows them all.
- The “Followed” badge of a channel has a heart instead of arrows.
- The steps of adding an account offer every switch of its “Drops & badges” settings, not only the automatic claim.
- On a phone, a row you can move shows its icon above its arrows, which leaves more room for its text.
- On the Home page, a channel watched for its points has a picture as large as a channel watched for a Drop.
- The icons are sharp at every size and fill their space, and a Discord message shows the whole logo.

### Fixes
- A Poké Ball that needs a subscription says “Subscription required”, and stays set aside even when Twitch does not answer. It starts by itself once your account has the ball.
- A Poké Ball already opened today waits for the next day, whichever of its three rewards counted.
- When Twitch has a problem on its side, the account says what does not work, what goes on meanwhile, since when, and when the next try comes. Before, it only said that Twitch refused the request. A failure that passes within a few minutes no longer shows. When Twitch stops counting the minutes watched, the account says so until one counts again. Most error messages have a link to their details in the technical logs.
- When `gql.twitch.tv` alone does not answer, the account says so, with the two possible causes: a problem on Twitch's side, or a network that blocks it, which a VPN or a proxy solves. A button takes you to the proxy setting. It used to say that Twitch could not be reached.
- While nothing can be read from Twitch, the overview says so. It no longer claims that there is nothing to watch or that no channel is live.
- The “In-game items” and “Emotes” rows take every campaign where one is still to earn. A campaign with an emote after its items was left out while “In-game items” was off.
- A damaged settings file is refused with a message. Importing one used to show nothing.
- The betting strategies “Always outcome 1” to “Always outcome 4” show their number without asterisks around it.
- The dot of a progress bar stands exactly on the end of its filled part.
- A window with a long content always opens at its top, and each step of adding an account starts at its top.

Creator badges and the new betting options are off by default.

If you wrote your own script for the local API, `SET_ACCOUNT_SETTINGS` and `SET_GLOBAL_SETTINGS` have new required fields (`creator_badges`, `creator_badge_obtained`, `creator_badge_lost`, `prediction_details`, `virtual_strategies`, `betting_stopped` and the new fields of `predictions`). Docker, the apps and the Home Assistant integration need nothing.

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
