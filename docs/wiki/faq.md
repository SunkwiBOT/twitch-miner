# FAQ

Risks, the video, the two channels, and the app password.

## Risks and Twitch

**Could my account get banned?**\
Nobody can promise it won't. This project is not affiliated with Twitch, and automating an
account may break its terms or a campaign's rules. Twitch Miner watches at most two channels
per account, Twitch's limit, without downloading any video. It's your call.

**Is the video really watched?**\
No, no video is downloaded. For Drops, every 15 seconds Twitch Miner reads the stream's
playlist at the lowest quality and only requests the header of each new segment. For
channel points, it sends Twitch's “minute watched” signal every minute. Each watched channel shows
how many segments were requested.

**Why two channels at most?**\
That is Twitch's limit: it only credits two channels watched at the same time per account,
and only one Drops campaign at a time. During a campaign, one channel serves it and the other
your channels, or 2 of them beside its video with “1 campaign + 2 channels for channel points”.
“A single channel”, in the account settings' “Channels watched at once”, is quieter.

## I forgot the app password

It cannot be recovered: it is what encrypts your Twitch sessions. Quit the app, delete the
data folder, then add your accounts again; their settings have to be set up again.

On a server, the dashboard password locks nothing away: see
[The password](docker.md#the-password) to choose a new one.
