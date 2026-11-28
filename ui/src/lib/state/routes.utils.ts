import { ACCOUNT_PAGES, ACCOUNT_PATH, Page, PAGE_PATHS } from "./state.constants";

export type RouteType = { page: Page; login: string | null };

// ! `import.meta.env.BASE_URL` is `/` for the normal app and Tauri, `/twitch-miner/demo/` for the
// public demo (`vite.config.js`): every address the router writes or reads carries it, so a
// reload or a deep link lands back on the same page instead of a 404 outside the demo's own path.
const BASE_PATH = import.meta.env.BASE_URL.replace(/\/$/, "");

const withBase = (path: string): string =>
  BASE_PATH ? (path === "/" ? BASE_PATH : `${BASE_PATH}${path}`) : path;

const withoutBase = (pathname: string): string => {
  if (!BASE_PATH) {
    return pathname;
  }

  if (pathname === BASE_PATH) {
    return "/";
  }

  return pathname.startsWith(`${BASE_PATH}/`) ? pathname.slice(BASE_PATH.length) : pathname;
};

export const routePath = (page: Page, login: string | null): string => {
  if (!ACCOUNT_PAGES.has(page)) {
    return withBase(PAGE_PATHS[page]);
  }

  return withBase(`${ACCOUNT_PATH}/${encodeURIComponent(login ?? "")}${PAGE_PATHS[page]}`);
};

export const parseRoute = (path: string): RouteType | null => {
  const withoutPrefix = withoutBase(path);
  const clean = withoutPrefix.length > 1 ? withoutPrefix.replace(/\/+$/, "") : withoutPrefix;
  const prefix = `${ACCOUNT_PATH}/`;

  if (!clean.startsWith(prefix)) {
    const page = Object.values(Page).find(
      (candidate) => !ACCOUNT_PAGES.has(candidate) && PAGE_PATHS[candidate] === clean,
    );

    return page ? { page, login: null } : null;
  }

  const [encoded = "", ...rest] = clean.slice(prefix.length).split("/");
  let login: string;

  try {
    login = decodeURIComponent(encoded).toLowerCase();
  } catch {
    return null;
  }

  const tail = rest.length > 0 ? `/${rest.join("/")}` : "";
  const page = [...ACCOUNT_PAGES].find((candidate) => PAGE_PATHS[candidate] === tail);

  return login && page ? { page, login } : null;
};
