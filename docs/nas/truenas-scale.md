# TrueNAS Scale (custom app)

Verified against TrueNAS's own [Custom App Screens reference](https://www.truenas.com/docs/scale/26/apps/installcustomappscreens)
(TrueNAS 26). TrueNAS
Scale 24.10 and later run apps on Docker directly (no Kubernetes), which is what this
guide assumes; an older 24.04 or earlier install uses the retired Kubernetes app model
and is not covered here.

## Prerequisites

- An **amd64** TrueNAS Scale system (the only architecture TrueNAS itself ships for).
- At least one pool with a dataset for app storage, already set up the normal TrueNAS
  way (**Apps** asks for this the first time you open it, if not configured yet).

## Install the custom app

1. Go to **Apps** → **Discover Apps** → **Custom App**.
2. **Application Name**: `twitch-miner`.
3. **Image Configuration** → **Repository**: `ghcr.io/sunkwibot/twitch-miner`, **Tag**:
   `latest`.
4. **Container Configuration** → **Environment Variables**: nothing to add. To set the
   password before the first start, **Add** the **Name** `MINER_PASSWORD` with your own
   password as **Value**, 12 characters or more.
5. **Security Context Configuration** → check **Custom User**, and set **User ID** and
   **Group ID** to `65532` (the image's own fixed non-root user; TrueNAS's own default,
   `568`/apps, is not this image's user: see [the overview](README.md) for why this
   matters).
6. **Network Configuration** → **Ports** → **Add**: **Container Port** `8080`, **Host
   Port** whatever you want to reach it on (`8080` is fine unless already used; check
   [TrueNAS's own default ports list](https://www.truenas.com/docs/references/defaultports)
   first), **Protocol** `TCP`.
7. **Storage Configuration** → **Add**, **Mount Path** `/data`, then either:
   - **Host Path**: browse to a dataset/folder you created for this, and tick **Enable
     ACL** → **Add** an entry for **USER** `65532` with **Modify Access** (or
     **FULL_CONTROL Access**), so the container's user can write there without a manual
     `chown` over SSH; or
   - **ixVolume**: let TrueNAS create and manage the dataset, and use the same **Enable
     ACL** step to grant UID `65532` write access (TrueNAS's own default ownership for an
     ixVolume is the `568`/apps user, which this image never runs as).
8. **Portal Configuration** → **Add** (optional, for the **Discover Apps** card's launch
   button): **Protocol** `HTTP`, **Port** the host port from step 6, **Path** `/`.
9. Save/install. TrueNAS pulls the image and starts the app.

## First sign-in

**Apps** → **Installed** → `twitch-miner` shows its status; its portal button (if you
added one) opens it directly, or go to `http://<nas-address>:<host-port>` yourself. Do
it at once and choose the password: the first person who opens it chooses it.

## Updates

**Apps** → **Installed** → `twitch-miner` → **Update** checks for and applies a newer
image. Your `/data` storage (host path or ixVolume) is untouched.

## Backups

TrueNAS's own dataset snapshots (**Datasets** → the dataset you used, or the
auto-created ixVolume one under the apps pool) cover `/data` directly, on whatever
schedule you already use for the rest of your pool. Stop the app first for a perfectly
consistent snapshot of the SQLite database inside.
