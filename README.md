[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/A2XMx1Wt)

# snek-rs — A Terminal Snake Game in Rust

## Description

snek-rs is a fast, minimalistic Snake game that runs directly in your terminal. The goal of the project is to recreate the classic Snake experience in a clean, testable, and idiomatic Rust codebase. The game demonstrates concepts such as game loops, keyboard input handling, and fixed-timestep updates — all implemented using safe Rust without external engines.

The code is structured to separate pure game logic (movement, collisions, scoring) from rendering and input, making it easy to test and maintain. Players control a snake that moves around the board to collect food (apples), growing longer with each bite and ending the game when it collides with itself or the walls. The game automatically adapts to your terminal size to ensure optimal gameplay and food visibility.

## Third-Party Crates

```
ratatui    - to draw the game interface in the terminal
crossterm  - for keyboard input and terminal control
clap       - for parsing command-line arguments
rand       - for random food placement
anyhow     - for simplified error handling
```

## Installation

First, make sure you have Rust installed. If you don't have Rust, install it from [rustup.rs](https://rustup.rs/).

Then clone the repository and build:

```bash
git clone https://github.com/rustvu-2025f/project-gabrield2731.git
cd project-gabrield2731
cargo build --release
```

This will create an optimized binary at `target/release/snek-rs`.

## How to use

### Running the Game

Run the game with default settings (30x20 board, speed 8):

```bash
cargo run --release
```

Or run the built binary:

```bash
./target/release/snek-rs
```

### Customizing the Game

You can customize the game board size, speed, and enable wall wrapping:

```bash
./target/release/snek-rs --width 40 --height 20 --speed 10 --wrap
```

**Command-line options:**

- `--width <number>` - Set the game board width (default: 30, minimum: 10)
- `--height <number>` - Set the game board height (default: 20, minimum: 10)
- `--speed <number>` - Set the game speed in frames per second (default: 8, range: 1-20)
- `--wrap` - Enable wall wrapping (snake wraps around edges instead of hitting walls)

**Note:** The game automatically adjusts the board size to fit your terminal if it's too small. The minimum playable size is 10x10. If your terminal is smaller than the requested dimensions, the game will automatically scale down to fit.

## Controls

| Key    | Action                    |
| ------ | ------------------------- |
| ↑ / W  | Move up                   |
| ↓ / S  | Move down                 |
| ← / A  | Move left                 |
| → / D  | Move right                |
| P      | Pause / Resume            |
| M      | Toggle wall wrap (on/off) |
| + / =  | Increase speed            |
| - / \_ | Decrease speed            |
| Q      | Quit the game             |

**Note:** You can use either arrow keys or WASD for movement. The game supports both uppercase and lowercase letters.
