# Synology DSM (Container Manager)

Written for DSM 7.2's Container Manager package and its
[**Project**](https://kb.synology.com/en-us/DSM/help/ContainerManager/docker_project)
feature, following [Synology's own documentation](https://kb.synology.com/en-us/DSM/help/ContainerManager/docker_project).

## Prerequisites

- An **amd64** (Intel/AMD) or **arm64** Synology model. Container Manager itself is not
  available on every Synology model; check **Package Center** first. Older ARM models
  (`armv7`) cannot run this image.
- Container Manager installed (**Package Center** → search "Container Manager" → **Install**).

## Create the project

1. Open **Container Manager** → **Project** → **Create**.
2. **Project name**: `twitch-miner`.
3. **Path**: pick (or create) a shared folder for it, e.g.
   `docker/twitch-miner`. Container Manager stores the compose file itself there; it is
   not where your farming data lives (see below).
4. **Source**: **Create docker-compose.yml**, and paste:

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

   Change `MINER_PASSWORD` before you continue. A **named volume** (`miner-data`) is
   used on purpose, not a mapped shared folder: see
   [the `/data` folder's ownership](README.md) in the overview. Container Manager's own
   volume management creates and owns it correctly, with no extra step.
5. Click through the wizard (**Next**, review the port and the Web Portal setting if
   offered, **Done**). Container Manager pulls the image and starts the project.

## First sign-in

**Container Manager** → **Container** → `twitch-miner` shows its status. Open
`http://<nas-address>:8080` and enter the password from step 4.

## Updates

**Project** → `twitch-miner` → **Action** → **Build** (or **Update**, wording varies by
DSM version) re-pulls `:latest` and recreates the container; the named volume, and your
data in it, is untouched.

## Backups

Synology's own **Hyper Backup** can include Docker shared folders, but the named volume
here is **not** a shared folder you point Hyper Backup at directly: it lives under
Container Manager's own storage. Either:

- Switch the compose file's volume to a shared-folder bind mount instead of a named
  volume, after first `chown`-ing it to `65532:65532` from a **Task Scheduler** script or
  SSH (**Control Panel** → **Terminal & SNMP** → enable SSH), e.g.
  `sudo chown -R 65532:65532 /volume1/docker/twitch-miner-data`; or
- Stop the project, use **Container Manager**'s own volume backup/export if your DSM
  version offers one, then restart it.

This follows Synology's documentation and was not tried on a DSM; the generic steps in
the [overview](README.md#backups) always work as a fallback (stop the container, copy the
files, restore by copying them back).
