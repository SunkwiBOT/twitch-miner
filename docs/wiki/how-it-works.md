# How it works

How each account picks its channels, what Twitch credits, and when a campaign is set aside.

Every 20 seconds, each account picks its two channels: the best live channel for the top
campaign of its queue, then the channels of its channel points list, in its watch order. A
campaign with no live channel is skipped for the next one that has one (“No live channels” in
its queue); live channels are checked again every 90 seconds, and the account goes back to it
as soon as one of its channels goes live.

Twitch credits **one Drops campaign** and **two channels for channel points** at a time per
account. Since October 2026, a Drop can only be claimed when the publisher account is linked.
By default, Twitch Miner does not farm an unlinked campaign; the dashboard shows the link to
turn it on once the account is linked.

Channel points come from the minute-watched beacon, two channels at a time; a Drop's minutes
also come from the video alone, and Twitch moves the account's single Drops session to any
watched stream that fetches video for a campaign of its own (the sitewide Recap on Just
Chatting, for example). So while a Drop is farmed, only the Drop's channel fetches video:
channel points channels get the beacon alone, whatever the settings. With **1 campaign + 2
channels for channel points** (the default, in the account settings' **Channels watched at
once** section), a Drop farmed on a channel outside your 2 best channels gets only the
video, with no beacon, and those 2 channels the beacon: 3 streams, both channels at their full
rate and the Drop at its own. When the Drop's channel is one of your 2 best channels, it keeps
both and the account watches one more channel for channel points, as with **1 campaign + 1
channel for channel points**; a Twitch quest keeps both on its channel too. Twitch never says when it stops crediting a
stream, so Twitch Miner watches what it credits: a channel with no channel points for 15
minutes, or a Drop gaining under 70 minutes per 100 watched, sends the account back to 2
streams until one of its watched streams ends or starts a new broadcast. The Journal and the
account page say why. The Home page and the account page show each stream's role: channel
points, or “Video only, for the Drop”.

Twitch also credits a campaign's minutes to any watched stream that fetches its video, so a
channel streaming a campaign the account ignores or excludes is skipped, even while no
campaign is farmed: watching it would farm the excluded campaign.
An exclusion with its **Channel points** side on also skips a channel streaming its category,
or whose live title holds its word as a whole word; the channel keeps its place and comes
back once its stream changes. This holds for every channel, those of the list, the followed
channels and DropsAlerts alike. A channel in **Excluded channels** is never watched at all, for
Drops, badges and quests included, and a raid to it is not followed.

If Twitch's own progress on the top campaign hasn't moved after 30 minutes of real
watching, it is not crediting that campaign: the account sets it aside, the next-ranked
campaign gets the slot, and it is retried automatically 6 hours later, or 1 hour later if the campaign ends within 24 hours (never after it ends). It comes back sooner if progress
reappears first, though the retried campaign may still wait behind whichever one is being
farmed. Any progress resets the wait, and it applies to every campaign kind (Drops, badges,
quests). If Twitch credits another campaign of the same category instead and that one
finishes or is claimed, the set-aside lifts right away instead of waiting out the
full delay. Restarting the app or the server forgets every set-aside: a stuck campaign simply
gets a fresh 30 minutes.

The campaign list comes from the [Twitch Alerts](https://ttv-alerts.com) project
(refreshed every 2 minutes signed in, else at the public API's anonymous pace), because
Twitch hides it from the TV client.
