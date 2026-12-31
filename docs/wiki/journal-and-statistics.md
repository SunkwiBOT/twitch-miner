# Journal & statistics

The Journal of every event and request, the Statistics page, pauses, exports, the prediction history,
and what an account's error messages mean.

- **A journal of everything, and every request.** The Journal has two tabs. **Activity**
  keeps every event: drops, channel points earned and spent, chests, bets, raids, streams
  going live… Filter it by account, by level, by mining type (Drops, Badges & quests, Channel
  points, Other) and by type, each line in your language. **Technical logs** adds the
  app's logs and every request sent to Twitch and to other services, with its result and
  how long it took. None of it contains a token or secret: “Copy” copies what the list
  shows, ready to paste into a bug report on
  [GitHub](https://github.com/SunkwiBOT/twitch-miner/issues) or
  [Discord](https://discord.gg/support-bots-891685895781113886).

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/journal-requests.avif"><img src="../media/en/journal-requests.avif" alt="The Journal's Technical logs tab, filtered"></a>

- **“Every prediction”**, a switch at the top of the Activity tab, shows each
  prediction once its vote is closed, with its sides, their channel points, its winner once it is
  known, and why no bet was placed on it. It lists the accounts whose “Prediction history” is on (see below),
  and is on by itself for them. These predictions say “Recorded”: the account placed no bet on them.

- **A Statistics page.** Channel points earned, Drops claimed, time watched and predictions
  won over 7, 30 or 90 days, with the top channel or category behind each number. A
  per-channel curve shows the balance over time, with markers for streaks, raids, moments and
  predictions and a tooltip on each.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/stats.avif"><img src="../media/en/stats.avif" alt="The Statistics tiles over 30 days, then a channel's points curve with a marker"></a>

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
  its settings. “Detailed prediction history” adds each prediction's numbers over time, the balances around the
  bet, the settings and the checks behind it, in the JSON export, and “Keep predictions for”
  gives them a time of their own, the Journal's until you choose another. “Except on these channels”
  leaves out the channels you name.

## An account shows a problem

When Twitch has a problem on its side, the account says so in full: what Twitch no longer gives (the
sign-in check, the Drops inventory or which channels are live), since when, what goes on meanwhile,
and when Twitch Miner tries again. The streams under way are still watched and earn their channel
points, and the next try comes by itself. A failure that passes within 5 minutes only shows in the
technical logs.

- **“Twitch has had a problem on its side”** or **“Twitch has been refusing to answer”**: you have
  nothing to do. If it lasts, check the account's proxy or install the latest update.
- **“`gql.twitch.tv` does not answer from here”**: the rest of Twitch answers. Either Twitch has a
  problem at that address, and it comes back by itself, or your network blocks it, and a VPN or a
  proxy solves it. The message has a button to the proxy setting.
- **An address “could not be reached several times in a row”**: Twitch no longer counts the minutes
  watched, so no channel points come in meanwhile, while Drops still progress. The account says it
  until a minute counts again.
- **“Nothing could be read on Twitch”**, on an account's overview: its campaigns and live channels
  show there as soon as Twitch answers.

“See the details in the logs”, at the end of an error message, opens the technical logs on that
account, with its errors and warnings only.
