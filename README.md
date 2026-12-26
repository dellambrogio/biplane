# Triple Action: Biplanes (Rust)

A faithful Rust recreation of **Biplanes** from the 1981 Mattel Intellivision cartridge *Triple Action*, built with [`macroquad`](https://macroquad.rs/) and procedural retro audio.

![Title screen](docs/title.png)

## Screenshots & Video

| Gameplay | Dogfight |
| --- | --- |
| ![Gameplay](docs/gameplay.png) | ![Action](docs/action.png) |

Gameplay video: [`docs/gameplay.mp4`](docs/gameplay.mp4)

## Features

- **Authentic Intellivision look**: Periwinkle sky, bright orange border, two drifting white oval clouds (real cover!), minimalist black silhouette control tower, rising orange hot air balloon, white square bullets, expanding pixel-ring explosions, and crisp top-corner white scores.
- **Classic flight & stall physics**: Energy-based climbing and diving — gentle climbs hold speed, steep vertical climbs drain momentum into a silent manual stall (turn nose down/level to recover). Touching the ground or tower destroys the plane.
- **Three modes**:
  - `0: PRACTICE` — fly solo, test loops and stalls, shoot the rising balloon
  - `1: 1P VS AI` — dogfight with `Easy`, `Normal`, or `Ace` AI
  - `2: 2P LOCAL` — classic couch duel on one keyboard (first to **15** points)
- **Procedural retro audio**: Continuous low propeller hum while playing, crisp white-noise gunshots, and static white-noise explosion bursts (zero external asset files).

## Quick Start

Requires Rust (`cargo`). Using [`just`](https://github.com/casey/just):

```bash
just run       # Run optimized release build
just dev       # Run debug build
just test      # Run unit tests & flight telemetry
just lint      # Run clippy (-D warnings)
```

Or directly with Cargo:

```bash
cargo run --release
```

## Controls

### Menus (Title, Pause, Game Over)
- `Up` / `Down` (or `W` / `S`) — navigate options
- `Left` / `Right` (or `D`) — cycle AI difficulty (on Title screen) / toggle option (on Game Over)
- `Enter` / `Space` — confirm / start
- Quick keys: `0` Practice, `1` 1P vs AI, `2` 2P Local, `P`/`Esc` Pause/Resume, `R` Restart, `Q` Quit to menu, `M` Mute/Unmute

### In-Game
| Action | P1 (Red, Left) | P2 (Green, Right) |
| --- | --- | --- |
| Steer / Climb / Dive | `W` `A` `S` `D` *(Arrows also work in Practice & 1P)* | `Arrow Keys` |
| Reverse Loop | Hold `W` (over the top) or `S` (underneath) | Hold `Up` or `Down` |
| Fire | `Space`, `F`, `;`, `Left Shift` *(or `Enter` in Practice & 1P)* | `Enter`, `Right Shift`, `/` |

## Project Structure

- `src/main.rs` — fixed-timestep loop, input latch for reverse loops, menu navigation
- `src/game.rs` — flight/stall physics, collisions, scoring, balloon & cloud simulation, unit tests
- `src/ai.rs` — AI pilot (`Easy` / `Normal` / `Ace`)
- `src/render.rs` — Intellivision-style pixel renderer and built-in 5×7 bitmap font
- `src/audio.rs` — in-memory procedural WAV sound synthesizer
- `justfile` — convenience build/run/test commands

## License

[MIT](LICENSE)
