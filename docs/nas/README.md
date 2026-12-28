# Twitch Miner on a NAS

Guides for running the [Docker image](../wiki/docker.md) on common NAS platforms.
Every platform here runs the same image, `ghcr.io/sunkwibot/twitch-miner`, built for
**amd64 and arm64 only** (no `armv7`/32-bit ARM, common on older NAS models; check your
NAS's CPU architecture before you start).

All five guides share the same two things the image itself needs, explained once here:

- **A password**, chosen the first time you open the dashboard. The first person who opens
  it chooses it, so open it as soon as the container runs, before exposing it to the
  Internet. `MINER_PASSWORD`, 12 characters or more, sets it before the first start instead.
  See [The password](../wiki/docker.md#the-password) to change it or when it is forgotten,
  and the [Variables table](../wiki/docker.md#variables) of the Docker page for every
  variable (a reverse proxy, forward-auth/SSO, a vault passphrase for data copied from
  the desktop app, log level, and more).
- **The `/data` folder's ownership.** The image runs as a fixed, non-root user,
  UID/GID `65532:65532` (`Dockerfile`, `USER 65532:65532`). A **named Docker volume**
  gets this right automatically: on its first use, Docker copies the image's own empty
  `/data` folder (already owned by `65532:65532`) into the new volume. A **host folder
  bind-mounted directly** (common on platforms without compose, or when you want the
  files reachable from the NAS's own file browser) does not get this treatment: create it
  yourself and `chown -R 65532:65532` it first, or the server fails to start with a
  permission error. Each guide below says which of the two its platform normally uses.

Where a platform's own interface may differ from what a guide describes, the guide says so
and points at the compose/CLI form instead, which always works as a fallback.

## Guides

- [Synology DSM](synology.md): Container Manager, a project (compose)
- [QNAP](qnap.md): Container Station
- [Unraid](unraid.md): Docker Compose Manager, or the Community Applications template
  ([`unraid/twitch-miner.xml`](unraid/twitch-miner.xml))
- [TrueNAS Scale](truenas-scale.md): a custom app
- [OpenMediaVault](openmediavault.md): the Compose plugin

## Common to all of them

### First sign-in

Open `http://<nas-address>:8080` (or whatever port you mapped) in a browser as soon
as the container runs, and choose the password.

### Updates

`ghcr.io/sunkwibot/twitch-miner:latest` always points at the newest release, and the
dashboard's own banner tells you when a new version is out. None of these platforms
updates a running container's image by itself: pull the new image, then recreate the
container, the way each guide below shows. Your data (`/data`) is untouched: it lives in
the volume, not the container.

### Backups

Back up the `/data` volume (the named Docker volume, or the host folder you bind-mounted)
the way you already back up the rest of your NAS: it holds every account's session,
settings and history as a SQLite database (`miner.db`) plus its key files
(`master.key`, `settings.key`, `local-api.key`): without them, the sealed data in
`miner.db` can never be read again. Stop the container before copying the files for a
perfectly consistent backup (SQLite tolerates a live copy reasonably well, but a stopped
container guarantees it), and restore by putting the files back before starting a fresh
container pointed at the same volume.
