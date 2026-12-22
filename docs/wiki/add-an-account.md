# Add an account

Sign in to Twitch with a code, set each new account up, import a list of tokens, and change several accounts at once.

## Sign in

No Twitch password: “Add an account” shows a code and its link to `twitch.tv/activate`. Open it in
your browser, check that Twitch shows the same code, then authorize: the account appears in
Twitch Miner, which offers to set it up. The session is encrypted on disk, and you can revoke it in
your [Twitch settings](https://www.twitch.tv/settings/connections).

## Accounts

- **As many accounts as you want in one app.** Each account farms on its own what its switches
  leave on: “Farm Drops” and “Farm badges” on its Drops & badges page, “Farm channel points” at
  the top of its Channel points page; with all three off, it farms nothing and stays signed in.
  With “1 campaign + 2 channels for channel points”, the default choice of its “Channels watched
  at once”, a Drop farmed outside your 2 best channels gets its video alone, and those 2
  channels earn channel points at the same time: 3 streams instead of 2.
  Each account's **Overview** page shows what it watches now, what comes next and why, with a
  “Why?” for every campaign and channel.

  <img src="../media/en/accounts-mining.avif" alt="Several accounts farming at the same time, on the Home page">

- **A wizard for each new account.** After signing in, start from the default settings or
  from another account's. Choose what it farms, the campaigns and the channels, then
  “Start farming” or “Save and start later”.

  <img src="../media/en/account-setup.avif" alt="The setup wizard of a new account, step by step">

- **One change applied to other accounts in one click.** After you change how an account
  farms (a switch, a choice, a channel's options, the farm list), the confirmation message
  offers “Apply to other accounts”. Only that change is made again on the accounts you tick,
  and they keep the rest of their settings; an account that already has it shows “Nothing to
  change on this account”.

  <img src="../media/en/apply-to-accounts.avif" alt="A change made again on other accounts with “Apply to other accounts”">

## Import a list of tokens

- **Import a list of tokens.** Already signed in elsewhere? Paste a list of access
  tokens, one per line (up to 50); each is checked live, with a “Checked: n/N”
  counter and a retry for any line that failed, then one settings step applies to the
  whole batch. The import itself runs in the background with live per-account
  progress, can be cancelled mid-way, and a later retry only resends the accounts
  that failed. Removing an account imported this way offers to revoke its token on
  Twitch too.
