# Update

How Twitch Miner tells you about a new version, how to install it, and how to go back.

- **Signed updates, never automatic.** An “Update” badge with the version number appears
  in the top bar, and a desktop notification tells you too, on by default (a switch in
  **App settings › Notifications** turns it off; in a browser, click “Allow” when it asks).
  “Install and restart” first asks you to confirm, then the app installs the version and
  restarts. With an app password, it restarts locked: type it again to resume farming. Only
  a version signed by the project is installed. The Docker dashboard and the systemd
  binary tell you too, with the commands to run.

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/updates.avif"><img src="../media/en/updates.avif" alt="The “Update” badge, the confirmation, then the install"></a>

## How do I update?

The desktop app checks for a new version when it starts, then every hour (you can change
this in **App settings › Update**), and can notify you when it finds one. Click the “Update”
badge, then “Install and restart”. With Docker, the dashboard tells you too: run
`docker compose pull`, then `docker compose up -d`. Without Docker, the dashboard tells
you the same way: see [Without Docker](linux-server.md) to replace the file and restart the
service. The app lists what changed in every version since yours, newest first; each
version's notes are also on its GitHub release.

## From 1.x to 2.0

Two server settings are stricter. A `MINER_PASSWORD` that starts with `change-me`, like
every example value of the documentation (`change-me-12-characters-minimum` included), now
stops the start: set your own, 12 characters or more, before you update. Without
`MINER_PUBLIC_URL`, the dashboard answers at an IP address, `localhost`, a name without a
dot or a name ending in `.local`, `.home.arpa` or `.internal`: any other name you open it
at (`nas.lan`, a Tailscale `*.ts.net` name, a dynamic DNS name) goes in
`MINER_ALLOWED_HOSTS`, or the dashboard answers with a page saying so.

## Going back to an older version

The first time a version that stores your data another way (a new major number, such as 2.0 after
1.x, or the first one with named betting strategies) opens the data folder, it first keeps a copy of it, the database and the key files, in `backups/<old version>-<date>`
inside it, and its log says where. To go back: close the app, delete `miner.db-wal` and
`miner.db-shm` from the data folder if they are there, copy the files of
`backups/<old version>-<date>` over the ones in the data folder, then start the older
version again. With Docker: `docker compose down`, then
`docker run --rm -v <volume>:/data busybox sh -c 'rm -f /data/miner.db-wal /data/miner.db-shm && cp /data/backups/1.18.2-*/* /data/'`,
then set `image: ghcr.io/sunkwibot/twitch-miner:1.18.2` and `docker compose up -d`. The
copy holds the folder as the older version left it: what you did under the new version
(accounts added, settings changed, journal) is not in it. Twitch may ask you to sign in to
your accounts again: the copy holds the sign-ins of the day it was made.
The copy holds that version's data unencrypted, so it is deleted on its own 30 days later.
