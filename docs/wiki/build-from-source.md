# Build from source

Build the dashboard, the server and the desktop app yourself.

**Prerequisites:** Rust, Node.js and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```bash
npm ci
npm run build          # dashboard
cargo build --release -p miner-server   # server: target/release/twitch-miner
npm run bundle:linux   # desktop bundles (Tauri's Linux dependencies required)
```

`npm ci` comes first: it also downloads [miner-kit](https://github.com/SunkwiBOT/miner-kit), the
code shared with Kick Miner, and `cargo` reads its Rust half from `node_modules/miner-kit`.

Code checks:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The TypeScript types of the interface are generated from the Rust types with
[ts-rs](https://github.com/Aleph-Alpha/ts-rs) into `ui/src/lib/bindings`. After changing a
type the interface sees, run `npm run bindings`.
