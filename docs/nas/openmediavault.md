# OpenMediaVault (Compose plugin)

Verified against the [`openmediavault-compose` plugin wiki](https://wiki.omv-extras.org/doku.php?id=omv8:omv8_plugins:docker_compose)
for OMV 8 (the same workflow applies to OMV 7, same plugin, same UI shape). Needs [OMV-Extras](https://wiki.omv-extras.org/doku.php?id=misc_docs:omv_extras)
and Docker already installed, which OMV-Extras' own
[Docker in OMV](https://wiki.omv-extras.org/doku.php?id=omv8:docker_in_omv) page covers.

## Prerequisites

- An **amd64** or **arm64** OMV install with OMV-Extras, Docker, and the
  **openmediavault-compose** plugin installed (**System** → **OMV-Extras**, enable the
  Docker repository, then install `openmediavault-compose` from the plugin list).
- A shared folder already set aside for compose files (the plugin asks for this once, in
  **Services** → **Compose** → **Settings** → **Compose Files**).

## Create the container

1. **Services** → **Compose** → **Files** → **+** → **Add**.
2. **Name**: `twitch-miner`. This also names the subfolder the plugin creates for it.
3. **File**, paste:

   ```yaml
   services:
     miner:
       image: ghcr.io/sunkwibot/twitch-miner:latest
       container_name: twitch-miner
       restart: unless-stopped
       ports:
         - "8080:8080"
       environment:
         MINER_PASSWORD: "change-me-to-something-at-least-12-characters"
       volumes:
         - miner-data:/data

   volumes:
     miner-data:
   ```

   Change `MINER_PASSWORD` to a real one, 12 characters or more. The named volume
   `miner-data` is deliberate, not a shared-folder bind mount: see
   [the `/data` folder's ownership](README.md) in the overview. A named Docker volume is
   created and owned correctly by Docker itself, with no extra `chown` step, which a
   shared folder you point at directly would need (the compose plugin's own
   **Owner of Directories and Files** setting only governs the compose/`.env` files
   themselves, not what a container writes inside a volume).
4. **Save**, then select the new entry in the file list and click **Up** to pull the
   image and start it.

## First sign-in

Open `http://<nas-address>:8080` and enter the password from step 3. The container also
shows up under **Services** → **Compose** → **Containers**, with its status.

## Updates

Select `twitch-miner` in the **Files** tab, then **Pull** (re-downloads `:latest`)
followed by **Up** again (recreates the container with the new image). The named volume,
and your data in it, is untouched.

## Backups

The plugin's own scheduled backup (**Settings** → **Backup**) includes named volumes by
default, as long as they stay under its 1 GB default size limit. Raise **Max Size** (or
set it to `0` for unlimited) if your farming history grows past that, or add
`# BACKUP` at the end of the volume's line in the compose file to force it in regardless
of size. Stop the container first for a perfectly consistent backup of the SQLite
database inside.
