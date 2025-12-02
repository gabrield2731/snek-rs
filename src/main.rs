//! Main entry point for the Snake game application.
//!
//! This module handles:
//! - Terminal initialization and cleanup
//! - Command-line argument parsing
//! - The main game loop with fixed timestep updates
//! - Input handling and event processing
//! - Rendering coordination
//!
//! The game loop runs at a configurable speed (frames per second) and handles
//! user input, game state updates, and rendering in a coordinated manner.

mod config;
mod game;
mod input;
mod render;

use anyhow::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::time::{Duration, Instant};

use clap::Parser;
use config::Config;
use game::Game;
use input::InputEvent;

/// Main entry point for the Snake game.
///
/// Initializes the terminal, parses command-line arguments, adjusts game dimensions
/// to fit the terminal, and runs the main game loop until the user quits.
fn main() -> Result<()> {
    let config = Config::parse();

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Get terminal size and adjust game board to fit if needed
    let terminal_size = terminal.size()?;
    // Account for header (3 lines), footer (3 lines), and game area borders (2 lines total)
    // Also account for centered_rect potentially making the area smaller
    let available_height = terminal_size.height.saturating_sub(8);
    let available_width = terminal_size.width.saturating_sub(4); // Account for borders (2 on each side)

    // Clamp game dimensions to fit terminal (ensures food always renders)
    // Use minimum of requested size and available space
    // Be conservative to account for centered_rect clamping
    let game_width = config.width.min(available_width).max(10); // At least 10 wide
    let game_height = config.height.min(available_height).max(10); // At least 10 tall

    // Ensure dimensions don't exceed what can actually be rendered
    // The centered_rect will request game.width + 2, so we need to be conservative
    let max_safe_width = available_width; // Already accounts for borders
    let max_safe_height = available_height; // Already accounts for borders
    let game_width = game_width.min(max_safe_width);
    let game_height = game_height.min(max_safe_height);

    let mut game = Game::new(game_width, game_height, config.wrap);
    let mut speed = config.speed;
    let mut frame_duration = Duration::from_millis(1000 / speed as u64);
    let mut last_update = Instant::now();
    let mut running = true;

    while running {
        terminal.draw(|f| render::render(f, &game, speed))?;

        match input::handle_input()? {
            InputEvent::Direction(dir) => {
                game.snake.set_direction(dir);
            }
            InputEvent::Pause => {
                game.toggle_pause();
            }
            InputEvent::ToggleWrap => {
                game.toggle_wrap();
            }
            InputEvent::Quit => {
                running = false;
            }
            InputEvent::SpeedUp => {
                speed = (speed + 1).min(20);
                frame_duration = Duration::from_millis(1000 / speed as u64);
            }
            InputEvent::SpeedDown => {
                speed = (speed.saturating_sub(1)).max(1);
                frame_duration = Duration::from_millis(1000 / speed as u64);
            }
            InputEvent::None => {}
        }

        if last_update.elapsed() >= frame_duration {
            game.update();
            last_update = Instant::now();
        }

        std::thread::sleep(Duration::from_millis(10));
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}
