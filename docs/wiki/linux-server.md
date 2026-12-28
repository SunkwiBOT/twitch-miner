# Linux server

The server alone, without Docker, as a systemd service.

On a Linux server without Docker, the release also has the server as a single file, with
the dashboard inside: `twitch-miner-server_linux_x64` or
`twitch-miner-server_linux_arm64`. It is the program the Docker image runs,
statically linked: nothing else to install, besides the system's CA certificates it reads
for HTTPS (the Docker image copies them in for the same reason). It takes the same variables.

```bash
# ARM64: twitch-miner-server_linux_arm64
sudo install -m 755 twitch-miner-server_linux_x64 /usr/local/bin/twitch-miner
sudo install -m 600 /dev/null /etc/twitch-miner.env
```

`/etc/twitch-miner.env`, which only root can read, holds the server's
[variables](docker.md#variables), one `NAME=value` a line. It can stay empty.

Then the service, in `/etc/systemd/system/twitch-miner.service`:

```ini
[Unit]
Description=Twitch Miner
Wants=network-online.target
After=network-online.target

[Service]
ExecStart=/usr/local/bin/twitch-miner
EnvironmentFile=/etc/twitch-miner.env
Environment=DATA_DIR=/var/lib/twitch-miner
DynamicUser=yes
StateDirectory=twitch-miner
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now twitch-miner
```

systemd creates `/var/lib/twitch-miner` for the data and runs the server under its own
user, never as root. Open `http://<the server's address>:8080` at once: the first person
who opens it [chooses the password](docker.md#the-password). Forgotten:
`sudo touch /var/lib/twitch-miner/choose-password`, `sudo systemctl restart twitch-miner`, then choose a
[new one](docker.md#choose-again) at once. The logs are in
`journalctl -u twitch-miner`.

This file does not update itself. When the dashboard shows a new version, it gives the
commands for this server: they download the file of that version, replace the
old one and restart:

```bash
# ARM64: twitch-miner-server_linux_arm64; <version>: the one the dashboard shows
curl -LO https://github.com/SunkwiBOT/twitch-miner/releases/download/v<version>/twitch-miner-server_linux_x64
sudo install -m 755 twitch-miner-server_linux_x64 /usr/local/bin/twitch-miner
sudo systemctl restart twitch-miner
```
