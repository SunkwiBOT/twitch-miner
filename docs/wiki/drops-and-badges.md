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

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-catalogue.avif"><img src="../media/en/drops-catalogue.avif" alt="The Drops & badges page as a calendar, the search and a campaign's details"></a>

- **What to farm, in order.** In each account's **Drops & badges** page, the farm list says
  what comes first, row by row: priority categories, owned Steam games, subscription required,
  Twitch badges and quests, in-game items, emotes, linked categories, the creator badges of your
  channel list then of the channels you follow, unlinked categories.
  Drag the rows into your order, switch one off, or keep only your pinned campaigns or badges
  in a row: a campaign not pinned then waits, even placed by hand, and says so, unless it is
  one of your priority categories, Steam games or subscription campaigns. Campaigns you place by hand stay on top; then, within a row, the soonest end or
  the fewest minutes left goes first. “Farm Drops”, “Farm badges & quests” and “Farm creator badges” turn
  each side off at once, and a campaign that gives both Drops and a badge keeps the side still on.
  “In-game items” and “Emotes” take every campaign where one is still to earn, whatever rewards come
  before it. Every change saves at once, with “Apply to other accounts”.

  “Save a campaign about to be missed”, under “Then, order by”, is on by default. A campaign lower in
  the list goes first when it would end before its turn and the ones above still have time to finish
  after it, with an hour to spare. Your quiet hours are counted. Your order does not change, no campaign above it is
  given up for it, and those you pinned or placed by hand stay first. “Why?” says it on the campaign.

  “Unlinked categories” takes “Only my priority categories” on a new account: the campaigns of your
  priority categories are farmed even without a linked publisher account, in the “Priority categories”
  row, which must be on, and those of every other category are not. It can also take all of them, or
  only the pinned ones; switched off, it keeps the choice for later. An account added before
  version 2.2.0 keeps what it had. A Drop still not claimed is lost
  when its campaign ends if the publisher account is not linked by then.

  A campaign's progress is one bar, a stretch per reward as long as its minutes. Point at a
  stretch, tap it or reach it from the keyboard (Tab, then the arrows) for that reward: its
  picture, name and type, its minutes, its step and whether it is done, being farmed or
  waiting, and for a reward finished but not claimable, why. The same bar shows on the Home
  page, on each campaign of the farming order and above the rewards of the campaign an account
  farms; each Drop also says how many minutes are left to watch.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-order.avif"><img src="../media/en/drops-order.avif" alt="The farm list, its rows and the queue beside it"></a>

- **Exclusions, side by side.** Ignore a campaign, a Drop or a badge, exclude a category or a
  word, and choose for each one the sides it stops: Drops, badges, channel points. Excluded
  from channel points, a category or a word in a live title makes the account skip that
  channel for the next one of your list. Each campaign left out says why, and by which
  exclusion. A channel in **Excluded channels** is never watched, for anything (see
  [Leave a channel](channel-points.md#leave-a-channel)).

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/exclusions.avif"><img src="../media/en/exclusions.avif" alt="A category and a word excluded, then a side switched off"></a>

- **Your Steam games first.** Link one or more Steam accounts on ttv-alerts.com (several
  per ttv-alerts.com account), and choose under the “Owned Steam games” row which ones count for each
  account. If only one Steam account is linked, it is ticked by itself; one added
  later is not, tick it there too. For a private profile, enter your
  own Steam Web API key and SteamID64 instead; the key never leaves Twitch Miner but for Steam.
  Each library is read again every 6 hours; a
  notification says when a campaign of an owned game can no longer finish before it ends.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/steam-games.avif"><img src="../media/en/steam-games.avif" alt="A Steam account and its owned games, then the “Owned Steam games” row"></a>

- **Inventory and “Claim all”.** Each account's **Twitch inventory** page sorts rewards into
  “To claim”, “Waiting for the publisher account to be linked” and “Claimed”. Claim them one
  by one, all at once, or turn on “Claim Drops automatically”.
  After “Link the publisher account”, the account is read again as soon as you come back to
  the app, so the link shows right away.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-inventory.avif"><img src="../media/en/drops-inventory.avif" alt="The inventory and the “Claim all” button"></a>

- **“Watch Drops & badges on my channels for channel points”.** For the current campaign, a
  channel from your list whose stream counts for that campaign comes before other channels.
  The same channel moves the Drop forward and earns you its channel points. On by default.
  Under it, “For Drops & badges, prefer a channel the account follows” puts a followed channel right
  after yours and before the others. It only chooses among the channels that already give the
  reward. The first 1,000 channels the account follows count, the oldest follow first; the first 100
  are found even when they are not among the most watched of the category. Off by default.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/drops-streamers-first.avif"><img src="../media/en/drops-streamers-first.avif" alt="A channel from the list, watched for the Drops and for its channel points"></a>

- **Badges (beta).** The **Drops & badges** page lists every global Twitch chat badge and how
  to get it, and each account's **Badge collection** tab shows the badges in progress, the
  ones still to get and the ones it owns. Twitch Miner goes after the badges of Drops
  campaigns and Twitch quests, and skips those the account already owns. A badge watched
  every day is farmed again each day until the last one (“20 min per day, 3 days”), and a
  channel in any of the campaign's categories counts. A chest gives “1 random badge out of
  N”. A badge that needs a subscription is farmed once you have subscribed or gifted a
  subscription during the campaign, on a channel in the category, and Twitch counts it; a
  subscription already running, a Prime subscription or a renewal does not count. Nothing
  is farmed before its campaign starts. Watching to open a Poké Ball is farmed only on an
  account that holds that ball (one given for a subscription, say): Twitch grants it to no
  other. Until then it says “Subscription required”, and it starts by itself once the account has
  the ball; a ball already opened today waits for the next day. An evolution (Pichu, then
  Pikachu) is farmed once the account owns the badge it evolves from: Twitch Miner equips that
  badge itself just before and does not put the old one back; “Farm badge evolutions”, in the
  account settings, turns this off. A click on a badge opens its details: the whole requirement,
  every category and channel, the collection, the evolution and each account's progress. This
  feature is in beta.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/badges.avif"><img src="../media/en/badges.avif" alt="The badges of the Drops & badges page, an account's badge collection, then its farm list"></a>

- **Twitch quests.** A quest that counts on all of Twitch is farmed on any live channel of its
  categories. A quest of one category, Minecraft for example, is farmed only on a live channel
  where Twitch offers it: Twitch Miner asks Twitch about the channels of your list first, then
  about the ones known to offer it and the first others of the category. Some count on one channel only, and nothing but Twitch's
  own text names it (“Twitch's description”, in the campaign's details). A channel written there as
  an address, `/name` or `twitch.tv/name`, is asked about too; add any other to your list, and it is
  checked as soon as it is live. A quest that asks only for a subscription or a
  gifted one shows what it asks and is never farmed. All of them follow the “Twitch badges &
  quests” row, your priorities and your exclusions.

- **Creator badges (beta).** During an event of its own, a channel gives its viewers a badge for
  watching it, for subscribing or gifting subscriptions there, or for being among its first
  gifters. **Such a badge can be seen and used only on its creator's channel, not on all of Twitch**: it is
  apart from the global badges, never counted with them nor in the badge collection. “Farm creator
  badges”, off by default at the top of “What to farm, in order”, farms the ones earned by
  watching: first those of the channels turned on in your list, then those of every channel the
  account follows (the first 1,000), even outside your list, two rows you can move or switch off.
  A channel turned off in your list gives none, even followed. The others are listed, never
  farmed. The channels are read in turn: with many followed channels, the first read takes up to
  an hour. A badge is farmed only once Twitch has said what the account has of it, so that one
  already obtained is never watched for. The
  **Creator badges** tab of the **Drops & badges** page, and of each account's **Campaigns** tab,
  shows each badge with its channel, whether it is live, the minutes watched, the dates of the
  event, and whether the account has the badge or why it cannot be farmed. An event runs 28 days at
  most, one at a time per channel, and its channel can stop it early: the minutes watched, or a
  badge not claimed yet, are then lost, and the Journal says so (“Creator badge lost”, also a
  notification you can turn on). Twitch leaves it to you to put a badge on, in the chat's own
  settings.
  “Other badges of a channel”, on the same tab, shows one channel of your choice at a time: its
  badges for subscribers and Bits, the rankings it runs, which of its badges the account has, and
  how far it is toward the others when Twitch says so (240 of 1,000 Bits, 5 of 12 months).
  They too can be seen and used only on that channel; Twitch Miner lists them, never farms them.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/creator-badges.avif"><img src="../media/en/creator-badges.avif" alt="The creator badges of an account's channels, then the other badges of a channel"></a>

## A campaign is not being farmed

Open the account's **Drops & badges** page. In the queue, each waiting campaign says why:
“No live channels” or “Waiting (one campaign at a time)”. For a quest of one category, “No channel
checked so far offers it” means that Twitch offers it on none of the live channels Twitch Miner
asked about: add one you know to your list. “Twitch has not answered” means that Twitch Miner asks
again later: it never watches one by guess. “Twitch isn't crediting it: retrying …” means 30
minutes of real watching brought no progress on Twitch's side: the campaign is set aside and tried
again automatically in the time shown, or sooner if progress reappears first. A campaign that is
skipped shows in the queue too, dimmed, at the place it would have: “Skipped campaigns” opens the
ones of that place. Its “Why?” says what keeps it out and names the setting that decides, with a
button that opens it. Pin it from there when a row keeps it out, or farm again one you ignored.
“Hide skipped campaigns”, above the queue, takes them all away, and this device remembers it. The
account's **Overview** lists the first six campaigns to come the same way, with the skipped ones
among them. The **Campaigns** tab's **Blocked** group lists them all. What holds a campaign back: a
row of “What to farm, in order” switched off or keeping only pinned campaigns, “Farm Drops” or
“Farm badges & quests” off, an exclusion (and which side), because it cannot finish in time, or because all
the rewards it has left need a subscription. A reward that needs a subscription waits until you
subscribe or gift a subscription during the campaign, on a channel in the category (a subscription
already running, a Prime subscription or a renewal does not count), a badge watched every day waits
for its next day, nothing is farmed before its campaign starts, and a Drop that follows another one
waits until the first is done. With “Farm Drops”, “Farm badges & quests” and “Farm creator badges” all off,
Twitch Miner picks no campaign. Placing a campaign by hand, from its details or the queue, puts it
above every row, and pins it when placed from its details; an ignored campaign comes back from the
**Exclusions** tab. In a campaign's details or the queue, “Ignore” offers two choices: “Ignore this
campaign” skips only that campaign, so the category's next campaign is still farmed, while “Exclude
the category” skips all its campaigns, future ones included. Each exclusion has its sides: Drops,
badges, channel points; turning the last one off removes it.

## Do I need to link the publisher account?

To claim, yes: since October 2026, Twitch only lets you claim a drop when the publisher account
is linked. By default, Twitch Miner farms an unlinked campaign only when it is of one of your
priority categories (“Unlinked categories”, in “What to farm, in order”), so that you still have
time to link the account; the others wait until you link it. If a drop still completes and reaches the “Not linked” badge before you link,
the claim waits for the link and the account's details offer “Link the publisher account”,
which opens the linking page.
