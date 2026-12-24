# Pong CLI in Rust

https://github.com/user-attachments/assets/256deac3-65c5-441d-a695-2acca87cf06c

[Watch the 8 second promo](promo/promo.mp4)

Two players, one terminal. Keep the ball in play: the first player to miss loses the round. This is a standalone Rust remake of `ionisingTuna/pong-cli` with the original controls, three-cell paddles and 50 × 15 court.

## Screenshots

![An active Pong rally showing the court, two paddles, ball and keyboard controls](./terminal-pong.png)

## Play

Install stable Rust with Cargo, clone this repository, then run the following in a terminal at least 50 columns wide and 20 rows tall:

```sh
cargo run --locked --release
```

| Key | Action |
| --- | --- |
| Enter | Serve from the title screen or play again after a round |
| W / S | Move the left paddle up / down |
| Up / Down | Move the right paddle up / down |
| Q, Esc or Ctrl+C | Quit and restore the terminal |

The game pauses if the terminal gets too small and resumes when it fits again. Hold a direction to move repeatedly if your terminal sends key repeat. Some keyboards limit which keys can be held together.

## How it works

```mermaid
flowchart LR
    Keys[Keyboard / resize] --> Loop[Terminal event loop]
    Clock[100 ms ball tick] --> Loop
    Loop --> Rules[Game state and collision rules]
    Rules --> Frame[ASCII frame]
    Frame --> Screen[Alternate terminal screen]
```

`pong.rs` contains the game rules, engine tests and terminal interface. The rules do not need a terminal, and the app does not start a shell or use the network during play.

```sh
cargo test --locked
```

MIT licensed. See [LICENSE](LICENSE).
