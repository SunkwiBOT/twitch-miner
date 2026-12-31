# Notifications

Discord, Telegram, ntfy, webhooks, desktop and browser notifications.

- Discord, Telegram, ntfy and webhook notifications with images and a “Test” button for each, in a
  language of their own, turned on or off per account, sent on Discord under each account's
  name and picture, in full, compact or your own message per event (written with formatting
  buttons, links and variables, from a ready-made one in the notifications' language), Drop
  progress at the milestones you choose, and a live preview of each message as Discord,
  Telegram and ntfy show it, taking your accounts in turn.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/notifications.avif"><img src="../media/en/notifications.avif" alt="The message formats: normal, compact or custom"></a>

- **On your phone, with ntfy.** [ntfy](https://ntfy.sh) shows notifications on a phone with no account.
  Turn it on in **App settings › Notifications**: a random topic is ready. Install the ntfy app,
  subscribe to that topic, then press “Test”. On the official server, anyone who knows a topic's name
  can read what is sent to it, so keep the random one. With a server of your own, type its address (no
  path) and its access token if it asks for one. The topic and the token are stored encrypted.

- **Mentions on Discord.** A mention written in your own Discord message notifies a role, a member,
  @everyone or @here; the message editor says how to find a role's or a member's. A mention that comes
  from a channel name, a title or a chat message never notifies anyone.

- **Drop ready to claim**, for the accounts where “Claim Drops automatically” is off: a message
  for each Drop, or one when the whole campaign is ready, with the date it can be claimed until,
  then a single reminder 24 hours before the end if it is still not claimed.

- **Summary of the day**: one message a day, at the hour you choose, off by default. It tells the
  channel points, the time watched, the bets won and the Drops and badges of all your accounts, then
  what needs you: an account to sign in, a Drop or a badge to claim, a game account to link, a watch
  streak at risk. Discord and Telegram show it as a picture, like the app or as a short strip, or as
  text; ntfy, webhooks and your devices' notifications get the text. When nothing happened, nothing
  is sent. If the computer is off or asleep at that hour, it is sent once it is back, even the next
  day; after several days, only the last one is. An account whose notifications are off is not in
  it.
  “One summary per account” sends each account's own at the same hour, instead of one for all. “Virtual
  bets”, off by default, adds those of the strategies you tick, in a block of their own.

- 29 languages, dark and light themes, desktop notifications, a tray icon, start with the
  system. On a server, **Browser notifications** shows the chosen events in the browser
  while the dashboard is open, which browsers allow only over HTTPS (a reverse proxy) or on
  localhost.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/basics.avif"><img src="../media/en/basics.avif" alt="Languages, light and dark themes, a desktop notification and the tray icon"></a>

- **App settings › Notifications › Send through Twitch Alerts** picks the events Twitch Alerts
  turns into notifications on your phone, PC and extension: a badge obtained, a campaign
  finished, an account that needs you, a big channel points gain, a prediction started, ended,
  won or lost. See [Twitch Alerts account](twitch-alerts-account.md).
