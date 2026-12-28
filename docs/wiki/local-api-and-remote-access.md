# Local API & remote access

Scripts and other apps that read and control Twitch Miner, and the dashboard on your phone.

- **Local API and remote access.** Scripts and other apps read and control Twitch Miner
  with tokens of their own (permissions, expiry, allowed addresses), and receive its
  events as signed webhooks or a live stream: see
  [`docs/LOCAL-API.md`](../LOCAL-API.md). On the desktop, the local API answers on a port
  of its own, set in **App settings › Security & proxy › Local API** (1024 to 65535),
  reachable from this computer only or from the local network; on a server, at the
  dashboard's address. **App settings › Security & proxy › Remote access** opens the
  dashboard on your phone through Cloudflare Quick Tunnel or Tailscale, with a QR code: see
  [Open the dashboard on your phone](phone.md).

  <a href="https://raw.githubusercontent.com/SunkwiBOT/twitch-miner/refs/heads/main/docs/media/en/remote-access.avif"><img src="../media/en/remote-access.avif" alt="Remote access opened through a Cloudflare Quick Tunnel, with its address and QR code"></a>
