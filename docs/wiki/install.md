# Install

Download and install Twitch Miner on Windows, macOS and Linux, or as a server, and where it keeps its data.

- **The same interface everywhere.** The desktop app (Linux, Windows, macOS) and the
  Docker image show the same dashboard. Docker runs on a VPS, a NAS or a Raspberry Pi,
  with no screen or browser on that machine: the dashboard opens in any browser.
  On a phone, the dashboard fits the screen, and over HTTPS it installs like an app.
- **Light.** About 80 MB of memory with 5 accounts, almost no CPU, and a small Docker image.
- **Interface size.** The desktop app's **Interface size** setting makes the whole window larger
  or smaller, from 80 % to 150 %; Ctrl with + or - changes it a step at a time and Ctrl with 0
  puts it back to 100 %. In a browser, the dashboard follows the browser's own zoom.
- **Awake while it farms.** The desktop app keeps the computer from going to sleep on its own while
  an account farms. The screen can still turn off, and you can still put the computer to sleep
  yourself. Where keeping it awake would block one of these, as on XFCE, or on GNOME 49 and older
  with a recent system, the app does not do it and tells you. It lets go when every account is
  paused, when nothing is left to watch for 5 minutes and when the app closes. On battery the
  computer sleeps as usual, unless you turn **Not on battery** off. **Keep the computer awake**, in
  **App settings › General**, turns it all off.

## Download

Download the file for your system from the
[latest release](https://github.com/SunkwiBOT/twitch-miner/releases/latest).

| System | Package |
|---|---|
| **Windows** · x64 | [Installer](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64-setup.exe) or [portable executable](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_x64_portable.exe) |
| **Windows** · ARM64 | [Installer](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64-setup.exe) or [portable executable](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_windows_arm64_portable.exe) |
| **macOS** 13 or later · universal: Intel and Apple Silicon | [Disk image](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_macos_universal.dmg) (`.dmg`) |
| **Linux** · x86-64 | [`.AppImage`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage), [`.deb`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb) (Debian, Ubuntu) or [`.rpm`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm) (Fedora, openSUSE) |
| **Linux** · ARM64 | [`.AppImage`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.AppImage), [`.deb`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.deb) (Debian, Ubuntu, Raspberry Pi OS) or [`.rpm`](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_arm64.rpm) (Fedora, openSUSE) |
| **Linux server** · x86-64 or ARM64 | The server alone, without Docker ([x86-64](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner-server_linux_x64) or [ARM64](https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner-server_linux_arm64)): see [Without Docker](linux-server.md) |

On Linux, you can also install from a terminal. On ARM64, replace `x64` with `arm64` in
the commands.

Debian, Ubuntu, Raspberry Pi OS:

```bash
curl -LO https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.deb
sudo apt install ./twitch-miner_linux_x64.deb
```

Fedora, openSUSE:

```bash
curl -LO https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.rpm
sudo dnf install ./twitch-miner_linux_x64.rpm
# openSUSE: sudo zypper install ./twitch-miner_linux_x64.rpm
```

AppImage:

```bash
curl -LO https://github.com/SunkwiBOT/twitch-miner/releases/latest/download/twitch-miner_linux_x64.AppImage
chmod +x twitch-miner_linux_x64.AppImage
./twitch-miner_linux_x64.AppImage
```

The same commands update an existing install: the file names do not change.

The desktop app needs WebKitGTK 4.1 and glibc 2.35 or newer: Ubuntu 22.04, Debian 12, Fedora or
later. Red Hat Enterprise Linux, Rocky Linux and AlmaLinux 9 do not have them: there, run
the server file ([Without Docker](linux-server.md)) or [Docker](docker.md), and open the
dashboard in a browser.

The macOS build is not notarized. The first time, open the app: macOS blocks it. Then go
to **System Settings › Privacy & Security** and click **Open Anyway**.

Updates are signed. The app checks for a new version when it starts, then every hour
(you can change how often in **App settings › Update › About**). It never installs one by itself: you
install it in one click, from the message that appears or from **App settings › Update › About**.

Data lives in the user data folder:

- Linux: `~/.local/share/twitch-miner`
- Windows: `%APPDATA%\twitch-miner`
- macOS: `~/Library/Application Support/twitch-miner`

## Desktop app or Docker?

The desktop app farms while your PC is on, with its tray icon, an optional password and
one-click updates. Docker farms day and night on a machine that is always on (VPS, NAS,
Raspberry Pi); you open it in a browser, protected by a password you choose. The interface is the
same.

## Your data

In the data folder: `~/.local/share/twitch-miner` on Linux,
`%APPDATA%\twitch-miner` on Windows,
`~/Library/Application Support/twitch-miner` on macOS, and the `/data` volume
with Docker. On the desktop, **App settings › General** opens it in one click. It holds
`miner.db` (accounts, settings, journal), `master.key` (the session key, when no app
password is set), `settings.key` (seals proxies and notification credentials),
`local-api.key` (hashes the local API tokens: without it, every token is signed out),
`dashboard-password` (on a server, the password chosen on the dashboard, hashed: without it, the
server refuses to start), the logs, and `backups/`, the copies kept before a major update. Back up
the whole folder, not only `miner.db`: without its key files, the sealed values in it can never be
read again, by this app or any other copy of it.
On Windows, uninstalling the app keeps this folder: tick **Delete the application data** in
the uninstaller to delete it as well, `backups/` included.
