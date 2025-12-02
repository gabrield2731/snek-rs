//! Configuration module for command-line argument parsing.
//!
//! Uses `clap` to parse and validate command-line arguments for game settings
//! such as board dimensions, game speed, and wall wrapping.

use clap::Parser;

/// Command-line configuration for the Snake game.
///
/// All fields have sensible defaults and can be customized via command-line flags.
#[derive(Parser, Debug)]
#[command(name = "snek-rs")]
#[command(about = "A terminal Snake game in Rust", long_about = None)]
pub struct Config {
    /// Width of the game board
    #[arg(long, default_value_t = 30)]
    pub width: u16,

    /// Height of the game board
    #[arg(long, default_value_t = 20)]
    pub height: u16,

    /// Game speed (frames per second)
    #[arg(long, default_value_t = 8)]
    pub speed: u8,

    /// Enable wall wrapping
    #[arg(long)]
    pub wrap: bool,
}
