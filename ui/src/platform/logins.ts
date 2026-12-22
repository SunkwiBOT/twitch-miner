// ! A channel's address on Twitch, and the login it names.
export const PLATFORM_CHANNEL_HOST = "twitch.tv/";

// ! Same rules as `util::normalize_login` in the core.
export const PLATFORM_LOGIN_PATTERN = /^[a-z0-9_]{1,25}$/;

// ! The login an address's path names: a channel's pop-out or moderator view names it second.
export const loginInPath = (parts: string[]): string => {
  const first = parts.at(0);

  return (first === "popout" || first === "moderator" ? parts.at(1) : first) ?? "";
};
