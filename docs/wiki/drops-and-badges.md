# Drops & badges

The catalogue of every campaign and badge, each account's farm list, exclusions, your Steam games, the inventory and the badges.

- **Every running Drops campaign and badge.** The **Drops & badges** page shows every
  campaign as a calendar or as cards, Drops or badges, with search and filters. Each campaign
  has its own details: rewards, publisher account linking, its place for each account. The
  list comes from the [Twitch Alerts](https://ttv-alerts.com) project and refreshes every
  2 minutes once you sign in to ttv-alerts.com, else as often as its public API allows an
  anonymous reader (every 15 minutes today); the page and the banners say which. Every
  campaign shows its start and end dates, “From 12/16/26 to 12/23/26”, beside its time left,
  and a reward that takes more than one subscription says how many.

  <img src="../media/en/drops-catalogue.avif" alt="The Drops & badges page as a calendar, the search and a campaign's details">

- **What to farm, in order.** In each account's **Drops & badges** page, the farm list says
  what comes first, row by row: priority categories, owned Steam games, subscription required,
  Twitch badges and quests, in-game items, emotes, linked categories, unlinked categories.
  Drag the rows into your order, switch one off, or keep only your pinned campaigns or badges
  in a row: a campaign not pinned then waits, even placed by hand, and says so, unless it is
  one of your priority categories, Steam games or subscription campaigns. Campaigns you place by hand stay on top; then, within a row, the soonest end or
  the fewest minutes left goes first. “Farm Drops” and “Farm badges” turn each side off at once,
  and a campaign that gives both keeps the side still on. Every change saves at once, with
  “Apply to other accounts”.

  A campaign's progress is one bar, a stretch per reward as long as its minutes. Point at a
  stretch, tap it or reach it from the keyboard (Tab, then the arrows) for that reward: its
  picture, name and type, its minutes, its step and whether it is done, being farmed or
  waiting, and for a reward finished but not claimable, why. The same bar shows on the Home
  page, on each campaign of the farming order and above the rewards of the campaign an account
  farms; each Drop also says how many minutes are left to watch.

  <img src="../media/en/drops-order.avif" alt="The farm list, its rows and the queue beside it">

- **Exclusions, side by side.** Ignore a campaign, a Drop or a badge, exclude a category or a
  word, and choose for each one the sides it stops: Drops, badges, channel points. Excluded
  from channel points, a category or a word in a live title makes the account skip that
  channel for the next one of your list. Each campaign left out says why, and by which
  exclusion.

  <img src="../media/en/exclusions.avif" alt="A category and a word excluded, then a side switched off">

- **Your Steam games first.** Link one or more Steam accounts on ttv-alerts.com (several
  per ttv-alerts.com account), and choose under the “Owned Steam games” row which ones count for each
  account. The only Steam account linked is chosen by itself. For a private profile, enter your
  own Steam Web API key and SteamID64 instead; the key never leaves Twitch Miner but for Steam.
  Each library is read again every 6 hours; a
  notification says when a campaign of an owned game can no longer finish before it ends.

  <img src="../media/en/steam-games.avif" alt="A Steam account and its owned games, then the “Owned Steam games” row">

- **Inventory and “Claim all”.** Each account's **Twitch inventory** page sorts rewards into
  “To claim”, “Waiting for the publisher account to be linked” and “Claimed”. Claim them one
  by one, all at once, or turn on “Claim Drops automatically”.
  After “Link the publisher account”, the account is read again as soon as you come back to
  the app, so the link shows right away.

  <img src="../media/en/drops-inventory.avif" alt="The inventory and the “Claim all” button">

- **“Watch Drops & badges on my channels for channel points”.** For the current campaign, a
  channel from your list whose stream counts for that campaign comes before other channels.
  The same channel moves the Drop forward and earns you its channel points. On by default.

  <img src="../media/en/drops-streamers-first.avif" alt="A channel from the list, watched for the Drops and for its channel points">

- **Badges (beta).** The **Drops & badges** page lists every global Twitch chat badge and how
  to get it, and each account's **Badge collection** tab shows the badges in progress, the
  ones still to get and the ones it owns. Twitch Miner goes after the badges of Drops
  campaigns and Twitch quests, and skips those the account already owns. A badge watched
  every day is farmed again each day until the last one (“20 min per day, 3 days”), and a
  channel in any of the campaign's categories counts. A chest gives “1 random badge out of
  N”. A badge that needs a subscription is farmed once you have subscribed or gifted a
  subscription during the campaign, on a channel in the category, and Twitch counts it; a
  subscription already running, a Prime subscription or a renewal does not count. Nothing
  is farmed before its campaign starts. A Twitch quest is farmed only on a channel where
  Twitch offers it in its Drops panel. Watching to open a Poké Ball is farmed only on an
  account that holds that ball (one given for a subscription, say): Twitch grants it to no
  other. An evolution (Pichu, then Pikachu) is farmed once the account owns the badge it
  evolves from: Twitch Miner equips that badge itself just before and does not put the old
  one back; “Farm badge evolutions”, in the account settings, turns this off. A click on a
  badge opens its details: the whole requirement, every category and channel, the
  collection, the evolution and each account's progress. This feature is in beta.

  <img src="../media/en/badges.avif" alt="The badges of the Drops & badges page, an account's badge collection, then its farm list">

## A campaign is not being farmed

Open the account's **Drops & badges** page. In the queue, each waiting campaign says why:
“No live channels” or “Waiting (one campaign at a time)”. “Twitch isn't crediting it:
retrying …” means 30 minutes of real watching brought no progress on Twitch's side: the
campaign is set aside and tried again automatically in the time shown, or sooner if progress
reappears first. A campaign that does not appear in the queue was left out. Open the
**Campaigns** tab's **Blocked** group, where “Why?” says which setting holds it back: a row of
“What to farm, in order” switched off or keeping only pinned campaigns, “Farm Drops” or “Farm
badges” off, an exclusion (and which side), because it cannot finish in time, or because all
the rewards it has left need a subscription. A reward that needs a subscription waits until
you subscribe or gift a subscription during the campaign, on a channel in the category (a
subscription already running, a Prime subscription or a renewal does not count), a badge
watched every day waits for its next day, nothing is farmed before its campaign starts, and a
Drop that follows another one waits until the first is done. With “Farm Drops” and “Farm
badges” both off, Twitch Miner picks no campaign. Placing a campaign by hand, from its details or the queue,
puts it above every row, and pins it when placed from its details; an ignored campaign comes back from the **Exclusions** tab.
In a campaign's details or the queue, “Ignore” offers two choices: “Ignore this campaign”
skips only that campaign, so the category's next campaign is still farmed, while “Exclude the
category” skips all its campaigns, future ones included. Each exclusion has its sides: Drops,
badges, channel points; turning the last one off removes it.

## Do I need to link the publisher account?

To claim, yes: since October 2026, Twitch only lets you claim a drop when the publisher account
is linked. By default, Twitch Miner does not farm an unlinked campaign at all; once you link
the account, turning on its “Unlinked categories” row of “What to farm, in order” starts
farming it. If a drop still completes and reaches the “Not linked” badge before you link,
the claim waits for the link and the account's details offer “Link the publisher account”,
which opens the linking page.
