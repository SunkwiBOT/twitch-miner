# QNAP (Container Station)

Verified against QNAP's own [Container Station 3 tutorial](https://www.qnap.com/en/how-to/tutorial/article/how-to-use-container-station-3)
(Container Station's UI keeps its "Applications" model since that tutorial).

## Prerequisites

- An **x86-64 (amd64)** or **ARM64** QNAP model with Container Station available (check
  **App Center** first; some entry-level models do not support it at all, and the
  oldest ARM models are 32-bit, which cannot run this image).
- Container Station installed from **App Center**.

## Create the application

1. Open **Container Station** → **Applications** (in the left menu) → **Create**.
2. Name it `twitch-miner`.
3. Switch to the **YAML editor** tab/mode and paste:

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

   Change `MINER_PASSWORD` to a real one. The named volume `miner-data` is deliberate:
   see [the `/data` folder's ownership](README.md) in the overview. Container Station
   creates and owns it correctly with no extra step, the way any named Docker volume
   does.
4. Click **Validate YAML** (Container Station checks the syntax before it lets you
   continue), then **Create**. It pulls the image and starts the application.

## First sign-in

**Container Station** → **Containers** shows `twitch-miner` running, with its mapped
port. Open `http://<nas-address>:8080` and enter the password from step 3.

## Updates

**Applications** → `twitch-miner` → **Action** (or the ⋮ menu) → **Pull** (re-downloads
`:latest`), then **Recreate** to restart the application with the new image. The named
volume, and your data in it, is untouched by this.

## Backups

The named volume is managed by Container Station, under **Resource Management** →
**Volumes**; it is not automatically part of a QNAP "Backup Station" NAS backup job the
way a shared folder is. Either:

- Replace `miner-data:/data` in the compose file with a bind mount to a shared folder
  (e.g. `/share/Container/twitch-miner-data:/data`) you already include in your NAS
  backup plan, after creating that folder and running, over SSH (**Control Panel** →
  **Telnet/SSH**), `chown -R 65532:65532 /share/Container/twitch-miner-data` (the image's
  own non-root user, see the [overview](README.md)); or
- Stop the application first, then use Container Station's own volume export (if your
  version offers one) before restarting.

This follows QNAP's documentation and was not tried on a Container Station 3 (QNAP's
tutorial does not cover volume backup specifically); the generic steps in the
[overview](README.md#backups) (stop, copy the files, restore by copying them back) always
work.
