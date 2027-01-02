# Channel points

Each account's channel list, its watch order and goals, followed channels, Channel points spam, bets and what Twitch Miner earns.

- **Add a channel.** In an account's **Channel points** page, a channel starts right away with
  the app's default options. Adjust them on the spot if needed: bonus chests, raids, moments,
  watch streak, chat.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-add.avif"><img src="../media/en/streamer-add.avif" alt="Adding a channel through the Twitch search, then its options"></a>

- **Edit a channel.** “Edit” opens its options: bonus chests, raids, moments, watch
  streak, chat… A switch turns it on or off without removing it from the
  list.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamer-edit.avif"><img src="../media/en/streamer-edit.avif" alt="A channel's options, opened from its row"></a>

- **Edit several channels at once.** Tick them, then “Edit”.
  Only the options you change are applied. An option that differs between them shows
  “Mixed”, and its switch becomes two buttons, “Yes” and “No”.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamers-group-edit.avif"><img src="../media/en/streamers-group-edit.avif" alt="Editing several channels, with “Mixed” options"></a>

- **Import channels.** Paste a list (up to 500 names), or reuse another account's list or
  the channels the account follows. The list is checked so that only channels that exist
  are added.
  Live updates tell when a channel goes live and, while it is live, its raids, moments and
  predictions. Twitch limits them per account: about 150 channels with 20 of them live. The
  channels being watched come first, then the live ones, then the others, in your list's
  order. A channel without them is seen going live up to 2 minutes later and can miss its
  raids, moments and predictions.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/streamers-import.avif"><img src="../media/en/streamers-import.avif" alt="Importing channels: a pasted list, another account, followed channels"></a>

- **Add the channels I follow.** Off until you turn it on. The channels the account follows on
  Twitch then join the end of the list by themselves, checked every 30 minutes, hour, 6 hours or
  24 hours, or with “Refresh now”. One you stop following leaves with its settings, only if it
  had been added this way; one you remove by hand never comes back. One set of options covers
  them all, and what you change on one of them stays. What spends channel points is off until
  you turn it on.

- **Watch order.** Beside the channel list, the **Watch order** decides which live channels
  come first: a watch streak at risk or its bonus, a goal under way (a community goal the account
  gives to, or your own channel points goal), subscribed channels, then your list's order.
  Drag a rule, or switch it off; the change saves at once.
  “Channel points balance”, off by default, ranks the live channels by their channel points
  balance, fewest or most first. Balances are compared again only when a place frees up or a
  stream starts, so two channels never keep taking each other's place. A channel whose balance
  is not known yet comes after the others.

- **Save the watch streak.** In a channel's options, under “Protect the watch streak” and on by
  default. Twitch keeps a watch streak of 2 streams or more when a clip of the stream you missed
  is watched for 5 seconds, or its replay for 5 minutes, within 24 hours of its end. Twitch Miner
  does it for you: a clip first, else the replay, then it reads the streak again. The journal says
  “saved” only once Twitch does.
  - It only uses a free place, never one a Drop or a live channel needs. If one of them needs the
    place meanwhile, the clip or the replay stops at once.
  - One try an hour at most for a channel, and two for a missed stream.
  - Nothing can be done when the stream has no clip and no replay, when the replay lasts less than
    5 minutes or is for subscribers only, or when the 24 hours are nearly over. Clips and replays
    are looked for again each hour, and the journal gives the reason in the end.
  - Where it stands shows on the channel's “Streak at risk” badge. A channel turned off, removed or
    excluded from channel points is left alone.

- **Only for the watch streak.** In a channel's options, under “Protect the watch streak” and off by
  default. The channel is watched at the start of each stream, until its streak bonus is paid or can
  no longer come. Its place then goes to another channel: a long list keeps its streaks and leaves
  the places to your favourites. Its row says why it is no longer watched.

- **Goals.** Give a channel a channel points goal or a watch streak length, and choose what
  reaching it does: stop watching it, watch it only when no other channel is live, watch it
  after the others, or change nothing; “Notify me” sends one notification. A reached channel
  points goal does not end a protected watch streak: the channel is still watched for the bonus at the
  start of each stream, as long as “Watch streaks first” is on. The goal stays
  listed, marked “Reached”, and the channel is farmed again on its own once its balance drops
  back under the goal.

- <a id="leave-a-channel"></a>**Leave a channel.** On an account's **Overview**, “Change” is
  beside each channel being watched. “Change channel” leaves it for 30 minutes: another one takes
  its place, for the same Drop when one streams it, else for another Drop or for channel points.
  The channel comes back sooner when nothing else is live, and the choice holds after a restart. It is greyed out, with
  the reason, when no other channel can take over. “Never watch this channel” adds it to
  **Excluded channels**, in the **Exclusions** tab of the Drops and Channel points pages: it is
  then never watched, for Drops, badges, quests, channel points or a watch streak, not even
  after a raid, and it stays out once renamed. In your channel list, it shows as excluded. With
  DropsAlerts excluded, the app no longer takes its Premium reward either.

- **Support DropsAlerts.** DropsAlerts, the 24/7 Drops news channel from the team behind the
  Twitch Alerts, Kick Alerts and Tickets bots, sits at the end of your channel list, off until
  you turn it on. On, it only takes a channel points slot nothing else uses, after your
  followed channels; its channel points unlock days of Premium for all three bots, for free,
  on up to 3 servers of your choice. Removing it asks first: its switch turns it off instead.

- **Followed channels in free slots.** With “Watch a followed channel in a slot no listed channel
  fills”, in “When no channel of the list is live” at the bottom of the Watch order, a slot that no
  channel of your list fills watches a live channel the account follows on Twitch. It is off until
  you turn it on. One set of options (bonus chests, raids, moments), shown under that switch once
  it is on, covers them all.

- **Channel points spam.** Redeem a channel's custom reward several times in a row. Pick a
  channel from your list, or any channel found with the Twitch search: its rewards show
  with the account's balance, read live. Set the quantity (up to 25, within the balance),
  then “Redeem”. The result shows when the burst ends, and each burst has its line in the
  Journal. “Try on DropsAlerts” picks a channel to try it on, whose rewards cost 1 channel point,
  and opens it on Twitch: follow it to get the channel points to try with.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/spam-points.avif"><img src="../media/en/spam-points.avif" alt="Channel points spam: a channel picked, 10 × a reward with a message redeemed, the redemptions landing in the channel's Twitch chat, then the Journal line"></a>

## Bonus chests, raids, moments and predictions

Like other farming tools: bonus chests, raids, moments, community goals, predictions (strategies, when to bet, conditions), watch streaks and subscribed channels first, and chat presence (can be turned off).

## How many channel points per hour?

It depends on Twitch and on each channel. Twitch Miner earns what Twitch gives a viewer:
watch-time channel points, bonus chests (about one every 15 minutes) and the watch streak
bonus. A subscription multiplies them, from ×1.2 to ×2 depending on the tier, and the
“Subscribed channels first” rule of the watch order, on by default, puts those channels
before the rest of your list. The Home page shows the channel points earned, and the Journal
each gain.

## Are bets risky?

Yes, channel points can be lost. No channel is bet on by default. You choose the channels
of each strategy, how it picks a side, when to bet, the stake (5% of the balance by default, 50,000 points at most), a
minimum balance and, if you want, a condition, such as odds of at least 1.5. Keep the
stake small. With “Farm channel points” off, no bet is placed on any channel.

<a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/predictions.avif"><img src="../media/en/predictions.avif" alt="The betting strategies, a new one made from a betting table, then the history of the bets"></a>

What you can set in a strategy, all off by default:

- **“Keep minimum odds after my bet”.** Your own bet lowers the odds. The stake is cut so that they
  are at your minimum when the bet is placed, the bets of your other accounts counted in. The
  bets of other people may still move them until voting ends.
- **“Loss limit on each channel”.** The most the bets of one channel can lose: a stake is cut to what is
  left, the bets still open counted in, and betting stops once nothing is left. Wins bring the count
  down, and only you turn betting back on: the losses then count from 0 again. A bet whose result
  never came counts as lost.
- **“My betting table”.** Each line gives a stake for a share of the channel points, with its own
  maximum and an optional chance. ≤ bets on the side with the fewest channel points, ≥ on the
  side with the most. The first line that fits places the bet, once the minimum of bettors is
  reached. “Copy as text” shares the table, and “Paste a table” takes someone else's.
- **“As soon as the conditions are met”**, in “When to bet”, bets after a minimum time, one minute by
  default, once every condition is met. When voting ends without that, the Journal says why no bet
  was placed.
- **“The outcome with an accepted title”** bets on the outcome with one of your “Accepted titles”. Each
  title “equals” the whole title, or is a word it “contains”: a click changes which. Case, accents,
  emoji and end punctuation do not count, unless an outcome has your title exactly as you wrote it.
  If several outcomes have an accepted title, no bet is placed. “Add a list” adds ready lists of yes
  and no, and the titles of your other strategies.
- **“Only predictions whose title contains”** one of your texts, as many as you like.
- **“No bet when nobody has staked on another side”** is on by default: such a bet could win nothing.
  Turned off, the bet is placed all the same.

The stake is a share of your balance, from **0.1%** to 100%, by tenths, rounded down to a whole point.

A bet under 10 channel points is never placed. “As soon as voting opens” bets first, before anybody has
staked on another side, unless you use a betting table.

## Strategies

The **Bets** tab of an account's Channel points page holds its strategies. Each one has a name, its
settings and its channels, and is **Virtual** or **Real**:

- **Virtual** bets channel points that do not exist on the channels' real predictions. No real channel
  point is ever spent. Its virtual stake counts in the odds it would have been paid, and it follows
  the rules of a real bet: none on a paused account, an excluded live or with “Farm channel points”
  off. A channel can try 5 of them side by side, each with its own balance there.
- **Real** bets the account's channel points. One press changes it, after a question that says so.
  Only one strategy bets for real on a channel: a second one takes the place of the first there.

A channel no strategy lists gets no bet. The channels added by “Add the channels I follow” take the
strategies you choose in its options, none at first. In a channel's options, “Bets” names its
strategies and opens the tab.

**History**, beside **Settings**, lists every bet with its prediction, side, odds, stake and gain,
the virtual ones and the real ones never together, by strategy, channel, period and result, with the
predictions let go and why. Bets paid back are counted apart: they are neither won nor lost. “Export
the bets” saves what is shown as CSV or JSON. A removed strategy takes its bets with it. A channel you
take out keeps them.

After an update from a version where each channel had its own bets, every channel keeps exactly its
settings. The channels that had the same ones share a strategy, named after its settings until you
name it, and the virtual strategies keep their name, balance and bets.

## A channel is not being watched

Only channels that are turned on and live are watched, and only in a free slot: during a
campaign, one of the two serves it, unless “1 campaign + 2 channels for channel points” gives
the Drop a third stream of its own, and “A single channel” watches one channel at a time; with “Farm channel points” off, no channel is watched
for its channel points; a paused account
watches nothing. The slots follow the **Watch order**, shown as a badge on each watched
channel: a watch streak at risk or its bonus, “Goal under way”, “Subscribed”, “Balance”, “List order”, a channel whose
goal is reached when its goal says so, “Followed channel” when that option is on, then
the “Support” badge of DropsAlerts. Move the channel up the list, or drag or switch off a rule of the
watch order.
