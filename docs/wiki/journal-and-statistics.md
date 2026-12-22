# Journal & statistics

The Journal of every event and request, the Statistics page, pauses, exports and the prediction history.

- **A journal of everything, and every request.** The Journal has two tabs. **Activity**
  keeps every event: drops, channel points earned and spent, chests, bets, raids, streams
  going live… Filter it by account, by level, by mining type (Drops, Badges, Channel
  points, Other) and by type, each line in your language. **Technical logs** adds the
  app's logs and every request sent to Twitch and to other services, with its result and
  how long it took. None of it contains a token or secret: “Copy” copies what the list
  shows, ready to paste into a bug report on
  [GitHub](https://github.com/SunkwiBOT/twitch-miner/issues) or
  [Discord](https://discord.gg/support-bots-891685895781113886).

  <img src="../media/en/journal-requests.avif" alt="The Journal's Technical logs tab, filtered">

- **A Statistics page.** Channel points earned, Drops claimed, time watched and predictions
  won over 7, 30 or 90 days, with the top channel or category behind each number. A
  per-channel curve shows the balance over time, with markers for streaks, raids, moments and
  predictions and a tooltip on each.

  <img src="../media/en/stats.avif" alt="The Statistics tiles over 30 days, then a channel's points curve with a marker">

- **Pause and a daily pause.** One pause button, for one account or for all of them: pause
  until you resume, or for 30 minutes, 1 hour, 4 hours, until tomorrow at 09:00, or a custom
  date and time; while paused, the same button reads “Resume”. A badge shows the time a
  timed pause ends, and each account in the sidebar shows its state: running, paused, or a
  problem to look at. A daily pause stops farming on every account every day between two
  times, in the time zone you choose, and resumes it once it ends, with its own badge in the
  top bar.
- **Exports.** Each tab of the Journal exports the entries it shows, with its filters
  applied: CSV, one row per entry, or JSON, the same fields with the ids and the raw data.
  The desktop app saves the file through a save dialog; the web dashboard downloads it.
  The Statistics page shows the Drops claimed by category.
- **Prediction history.** Every prediction seen, bet on or not, with each side's points,
  bettors and odds at the bet time and at closure, exported as CSV or JSON from the
  Statistics page. Off by default; turned on per account in the **Channel points** section of
  its settings.
