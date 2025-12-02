//! Input handling module for keyboard events.
//!
//! This module processes keyboard input from the terminal and converts it into
//! game events that can be handled by the main game loop.

use crate::game::Direction;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};

/// Represents different types of input events that can occur during gameplay.
pub enum InputEvent {
    /// A direction change input (arrow keys or WASD)
    Direction(Direction),
    /// Pause/unpause the game (P key)
    Pause,
    /// Toggle wall wrapping mode (M key)
    ToggleWrap,
    /// Quit the game (Q key)
    Quit,
    /// Increase game speed (+ or = key)
    SpeedUp,
    /// Decrease game speed (- or _ key)
    SpeedDown,
    /// No input event occurred
    None,
}

/// Polls for keyboard input and returns the corresponding input event.
///
/// This function uses a non-blocking poll with a 10ms timeout to check for
/// keyboard events. If no event is available, returns `InputEvent::None`.
///
/// # Returns
///
/// An `InputEvent` representing the user's input, or `InputEvent::None` if no
/// input was detected.
///
/// # Errors
///
/// Returns an error if there's a problem reading from the terminal.
pub fn handle_input() -> anyhow::Result<InputEvent> {
    if event::poll(std::time::Duration::from_millis(10))? {
        if let Event::Key(key_event) = event::read()? {
            if key_event.kind == KeyEventKind::Press {
                return Ok(match key_event.code {
                    KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                        InputEvent::Direction(Direction::Up)
                    }
                    KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                        InputEvent::Direction(Direction::Down)
                    }
                    KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                        InputEvent::Direction(Direction::Left)
                    }
                    KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                        InputEvent::Direction(Direction::Right)
                    }
                    KeyCode::Char('p') | KeyCode::Char('P') => InputEvent::Pause,
                    KeyCode::Char('m') | KeyCode::Char('M') => InputEvent::ToggleWrap,
                    KeyCode::Char('q') | KeyCode::Char('Q') => InputEvent::Quit,
                    KeyCode::Char('+') | KeyCode::Char('=') => InputEvent::SpeedUp,
                    KeyCode::Char('-') | KeyCode::Char('_') => InputEvent::SpeedDown,
                    _ => InputEvent::None,
                });
            }
        }
    }
    Ok(InputEvent::None)
}
