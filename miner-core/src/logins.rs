// ! Twitch's own pages share the channel URL shape: a login is never one of these.
const TWITCH_PAGES: [&str; 14] = [
    "videos",
    "directory",
    "settings",
    "search",
    "downloads",
    "drops",
    "inventory",
    "wallet",
    "subscriptions",
    "friends",
    "messages",
    "prime",
    "turbo",
    "activate",
];

pub fn normalize_login(input: &str) -> Option<String> {
    let text = input.trim().to_ascii_lowercase();

    let login = match text.find("twitch.tv/") {
        Some(at) => {
            let mut parts = text[at + "twitch.tv/".len()..]
                .split(['/', '?', '#'])
                .filter(|part| !part.is_empty());
            match parts.next() {
                Some("popout" | "moderator") => parts.next().unwrap_or(""),
                Some(page) if TWITCH_PAGES.contains(&page) => "",
                Some(part) => part,
                None => "",
            }
        }
        None => text
            .trim_start_matches('@')
            .split('?')
            .next()
            .unwrap_or("")
            .trim_end_matches('/'),
    };

    let trimmed = login.to_owned();

    if trimmed.is_empty()
        || trimmed.len() > 25
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        return None;
    }

    Some(trimmed)
}
