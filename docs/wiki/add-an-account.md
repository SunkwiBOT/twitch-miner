# Add an account

Sign in to Twitch with a code, set each new account up, import a list of tokens, and change several accounts at once.

## Sign in

No Twitch password: “Add an account” shows a code and its link to `twitch.tv/activate`. Open it in
your browser, check that Twitch shows the same code, then authorize: the account appears in
Twitch Miner, which offers to set it up. The session is encrypted on disk, and you can revoke it in
your [Twitch settings](https://www.twitch.tv/settings/connections).

## Accounts

- **As many accounts as you want in one app.** Each account farms on its own what its switches
  leave on: “Farm Drops”, “Farm badges & quests” and “Farm creator badges” on its Drops & badges page,
  “Farm channel points” at the top of its Channel points page; with all of them off, it farms
  nothing and stays signed in.
  With “1 campaign + 2 channels for channel points”, the default choice of its “Channels watched
  at once”, a Drop farmed outside your 2 best channels gets its video alone, and those 2
  channels earn channel points at the same time: 3 streams instead of 2.
  Each account's **Overview** page shows what it watches now, what comes next and why, with a
  “Why?” for every campaign and channel.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/accounts-mining.avif"><img src="../media/en/accounts-mining.avif" alt="Several accounts farming at the same time, on the Home page"></a>

- **A nickname and a picture for each account.** On the account's settings page, or in the Home page's
  selection mode, the pencil gives it a nickname and the picture button draws one: “Shuffle” draws
  another, until you save. Both replace Twitch's own in the app and in your notifications; nothing
  changes on Twitch, and “Use the Twitch picture” brings it back. The app draws the picture itself, with no
  request. Discord takes the picture of a message's sender from the Internet only: there, a drawn
  picture shows beside the account's name at the bottom of the message, and the app's logo at the top.

- **A wizard for each new account.** After signing in, start from the default settings or
  from another account's. Choose what it farms, the campaigns, its Drops settings and the
  channels, then “Start farming” or “Save and start later”.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/account-setup.avif"><img src="../media/en/account-setup.avif" alt="The setup wizard of a new account, step by step"></a>

- **One change applied to other accounts in one click.** After you change how an account
  farms (a switch, a choice, a channel's options, the farm list), the confirmation message
  offers “Apply to other accounts”. Only that change is made again on the accounts you tick,
  and they keep the rest of their settings; an account that already has it shows “Nothing to
  change on this account”.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/apply-to-accounts.avif"><img src="../media/en/apply-to-accounts.avif" alt="A change made again on other accounts with “Apply to other accounts”"></a>

- **“Copy from another account”**, in an account's settings, copies another account's Drops settings,
  its channel points settings, or both, in one go. It says what it replaces before it does: the
  order and the exclusions for Drops, the whole channel list with its goals and bets for channel
  points. The account's own channel is left out of that list.

- **Settings in a file.** On the Home page, tick accounts, then “More actions” › “Export the
  settings…” writes a file with the accounts and the settings you choose, never their sign-in
  nor their proxy. “Import settings…” reads it back, here or on another computer: it says what the
  file holds, and changes nothing else. An account's own channel is left out. A damaged file is refused, and says so. Files made by an
  older version still work.

None of these changes “Keep predictions for”, nor do the steps of adding an account: a shorter time
would erase predictions the account already keeps.

## Import a list of tokens

- **Import a list of tokens.** Already signed in elsewhere? Paste a list of access
  tokens, one per line (up to 50); each is checked live, with a “Checked: n/N”
  counter and a retry for any line that failed, then one settings step applies to the
  whole batch. The import itself runs in the background with live per-account
  progress, can be cancelled mid-way, and a later retry only resends the accounts
  that failed. Removing an account imported this way offers to revoke its token on
  Twitch too.
