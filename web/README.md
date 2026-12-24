# Browser edition

The Rust game rules and ASCII frames are shared with the native CLI. xterm.js draws the 50-column, 20-row terminal, and the browser handles keys and timing. Two players share one physical keyboard. There is no shell, server, account, or remote multiplayer.

## Build and preview

With stable Rust, Node 22 or later, and Python 3 (for the local preview only), run from the repository root:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cd web
npm ci
npm run build
npm run preview
```

Open `http://127.0.0.1:8000`. Use **Play** or focus the terminal and press **Enter**. Hold **W/S** for player 1 or **↑/↓** for player 2. Press **Enter** to replay or **Esc** to exit the rally. Leaving the court or switching tabs pauses the game.

## Static hosting

The build emits `web/dist/`. To release after review, upload that directory to Cloudflare Pages as a static site. No Pages Functions or Worker script are needed. The native CLI still builds and runs from the repository root with `cargo run --locked --release`.
