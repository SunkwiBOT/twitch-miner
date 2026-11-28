// ! `import.meta.env.BASE_URL` is Vite's own base path (`/` normally, `/twitch-miner/demo/` in
// demo mode, always with a trailing slash): a file of `ui/public/` keeps resolving under it,
// wherever the build is served from.
export const publicAsset = (path: string): string =>
  `${import.meta.env.BASE_URL}${path.replace(/^\//, "")}`;
