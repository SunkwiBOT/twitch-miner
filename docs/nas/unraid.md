# Unraid

Two ways to run it: the **Community Applications template** (this repo's own
[`unraid/twitch-miner.xml`](unraid/twitch-miner.xml), the classic per-container Unraid
way), or **Compose Manager Plus** if you already manage stacks with Docker Compose.
Written from Compose Manager Plus's own docs (for Unraid 7.2.3 and later,
[ca.unraid.net/apps/compose-manager-plus](https://ca.unraid.net/apps/compose-manager-plus-0wft8je0ra0zhy))
and Unraid's own Docker page conventions.

## Prerequisites

- An **x86-64 (amd64)** Unraid server (the common case), or an **ARM64** one if you run
  Unraid on ARM hardware. Unraid itself ships for x86-64; if
  yours is x86-64, use the `amd64` image (the template and the compose example below
  already pick it automatically through the multi-arch manifest).
- Community Applications (CA) installed (ships with most Unraid installs already; if
  not, add it from **Plugins** → **Install Plugin** with CA's own URL).

## Option A: Community Applications template

1. In Unraid, go to **Apps**, search "Twitch Miner". If it is not listed yet (a new
   template takes time to appear in CA's index after publishing), add the template
   manually instead: **Docker** tab → **Add Container** → toggle to the XML view, or use
   **Apps** → **Template Repositories** and add this repository's raw URL for
   [`unraid/twitch-miner.xml`](unraid/twitch-miner.xml).
2. Leave **MINER_PASSWORD** empty to choose the password on the dashboard's first page, or set
   it there, 12 characters or more.
3. Before clicking **Apply**, create and fix the ownership of the data folder from the
   Unraid terminal (**Tools** → **Terminal**, or SSH), so the image's non-root user
   (`65532:65532`, see [the overview](README.md)) can write to it. The template's
   **Host Path 1** must point at this exact folder, e.g.:

   ```bash
   mkdir -p /mnt/user/appdata/twitch-miner
   chown -R 65532:65532 /mnt/user/appdata/twitch-miner
   ```

   Skip this and the server refuses to start with a permission error: Unraid's own
   template fields have no built-in way to chown a path for you, unlike the `PUID`/`PGID`
   pattern some other images use (this image's user is fixed, not configurable).
4. Click **Apply**. Unraid pulls the image and starts the container.

## Option B: Compose Manager Plus

1. Install **Compose Manager Plus** from **Apps** (Community Applications), or
   **Plugins** → **Install Plugin** with its own `.plg` URL if you prefer a manual
   install (see its own listing for the exact URL).
2. **Settings → Compose** → create a new stack, named `twitch-miner`, with:

   ```yaml
   services:
     miner:
       image: ghcr.io/sunkwibot/twitch-miner:latest
       container_name: twitch-miner
       restart: unless-stopped
       ports:
         - "8080:8080"
       volumes:
         - /mnt/user/appdata/twitch-miner:/data

   ```

   Unlike the Synology/QNAP guides, this one uses a **bind mount** to
   `/mnt/user/appdata/twitch-miner` (the conventional Unraid appdata location), not a
   named volume: Unraid's own community conventions favor appdata paths users can browse
   and back up directly. Create the folder once and fix its ownership before the first
   start, from the Unraid terminal:

   ```bash
   mkdir -p /mnt/user/appdata/twitch-miner
   chown -R 65532:65532 /mnt/user/appdata/twitch-miner
   ```

   Skip this and the server refuses to start with a permission error (see
   [the overview](README.md) for why).
3. **Up** the stack from Compose Manager Plus's UI.

## First sign-in

Open `http://<unraid-address>:8080` at once and choose the password: the first person who opens
it chooses it. With **MINER_PASSWORD** set, enter that one.

## Updates

- **Template**: **Docker** tab → the container shows an update arrow when `:latest`
  moved; click it, or use **Apps** → **Check for Updates**.
- **Compose Manager Plus**: its own **Auto-Updates** feature can check and pull on a
  schedule, or use **Update & Rebuild** from the stack's context menu.

Either way, your data folder is untouched: only the image is replaced.

## Backups

`/mnt/user/appdata/twitch-miner` (or the template's own data path) is a regular folder on
your array/cache, so any Unraid backup plugin that covers appdata (the community
"Appdata Backup" plugin is the common choice) already covers it. Stop the container
first for a perfectly consistent backup of the SQLite database inside.
