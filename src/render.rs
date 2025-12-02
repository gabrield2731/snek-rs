//! Rendering module for the terminal-based Snake game.
//!
//! This module handles all visual output using the `ratatui` library. It renders:
//! - The game header (title, pause status, game over message)
//! - The game board with snake and food
//! - The footer with score, speed, and wrap status
//!
//! The rendering is designed to adapt to different terminal sizes and ensures
//! that game elements are always visible when possible.

use crate::game::Game;
use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

/// Renders the complete game interface to the terminal frame.
///
/// The frame is divided into three sections:
/// - Header: Shows game title, pause status, or game over message
/// - Game area: The main board with snake and food
/// - Footer: Displays score, speed, and wrap status
///
/// # Arguments
///
/// * `frame` - The terminal frame to render to
/// * `game` - The current game state
/// * `speed` - The current game speed (frames per second)
pub fn render(frame: &mut Frame, game: &Game, speed: u8) {
    let size = frame.size();

    let chunks = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(size);

    render_header(frame, chunks[0], game);
    render_game_area(frame, chunks[1], game);
    render_footer(frame, chunks[2], game, speed);
}

/// Renders the game header with title and status information.
///
/// The header displays different messages based on game state:
/// - "GAME OVER - Press Q to Quit" when the game has ended (red)
/// - "PAUSED - Press P to Resume" when paused (yellow)
/// - "snek-rs" during normal gameplay (green)
///
/// # Arguments
///
/// * `frame` - The terminal frame to render to
/// * `area` - The rectangular area allocated for the header
/// * `game` - The current game state
fn render_header(frame: &mut Frame, area: Rect, game: &Game) {
    let title = if game.game_over {
        "GAME OVER - Press Q to Quit"
    } else if game.paused {
        "PAUSED - Press P to Resume"
    } else {
        "snek-rs"
    };

    let title_style = if game.game_over {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    } else if game.paused {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD)
    };

    let paragraph = Paragraph::new(title)
        .style(title_style)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(paragraph, area);
}

/// Renders the main game board area with borders and game elements.
///
/// Creates a centered game board with borders, then renders the snake and food
/// within the inner area. The board is sized to fit the game dimensions while
/// adapting to the available terminal space.
///
/// # Arguments
///
/// * `frame` - The terminal frame to render to
/// * `area` - The rectangular area allocated for the game board
/// * `game` - The current game state
fn render_game_area(frame: &mut Frame, area: Rect, game: &Game) {
    let game_area = centered_rect(area, game.width + 2, game.height + 2);

    let block = Block::default()
        .borders(Borders::ALL)
        .title("Game Board")
        .title_style(Style::default().fg(Color::Cyan));

    frame.render_widget(block, game_area);

    let inner_area = Rect {
        x: game_area.x + 1,
        y: game_area.y + 1,
        width: game_area.width.saturating_sub(2),
        height: game_area.height.saturating_sub(2),
    };

    // Render food first, then snake (so snake can be seen moving over food if needed)
    // But actually, we want food to be visible, so render it after snake
    render_snake(frame, inner_area, game);
    // Render food after snake to ensure it's always visible (unless snake head is on it)
    render_food(frame, inner_area, game);
}

/// Renders the snake body segments on the game board.
///
/// The snake head is rendered with a dark gray background to distinguish it
/// from the body segments. Only segments within the visible area are rendered,
/// handling cases where the terminal is smaller than the game board.
///
/// # Arguments
///
/// * `frame` - The terminal frame to render to
/// * `area` - The inner game area rectangle (excluding borders)
/// * `game` - The current game state
fn render_snake(frame: &mut Frame, area: Rect, game: &Game) {
    // Use min to handle cases where terminal is smaller than game board
    let max_x = area.width.min(game.width);
    let max_y = area.height.min(game.height);

    for (i, pos) in game.snake.body().iter().enumerate() {
        if pos.x < max_x && pos.y < max_y {
            let x = area.x + pos.x;
            let y = area.y + pos.y;

            let style = if i == 0 {
                Style::default().fg(Color::Green).bg(Color::DarkGray)
            } else {
                Style::default().fg(Color::Green).bg(Color::Green)
            };

            frame
                .buffer_mut()
                .get_mut(x, y)
                .set_char('█')
                .set_style(style);
        }
    }
}

/// Renders the food item on the game board.
///
/// The food is rendered as a red '@' character. This function performs
/// multiple validation checks to ensure the food is within bounds and
/// visible before rendering. Food is rendered after the snake to ensure
/// visibility unless the snake head is directly on top of it.
///
/// # Arguments
///
/// * `frame` - The terminal frame to render to
/// * `area` - The inner game area rectangle (excluding borders)
/// * `game` - The current game state
fn render_food(frame: &mut Frame, area: Rect, game: &Game) {
    let pos = game.food;

    // Basic validation: food must be within game bounds
    if pos.x >= game.width || pos.y >= game.height {
        return;
    }

    // Calculate the actual visible area (may be smaller than game dimensions if terminal is small)
    // Use the minimum of game dimensions and render area dimensions
    let visible_width = area.width.min(game.width);
    let visible_height = area.height.min(game.height);

    // Check if food is within the visible area
    if pos.x >= visible_width || pos.y >= visible_height {
        return; // Food is outside visible area
    }

    // Calculate screen coordinates - food position is relative to game board (0,0)
    // area.x and area.y are the top-left of the inner game area
    let screen_x = area.x + pos.x;
    let screen_y = area.y + pos.y;

    // Final safety check: ensure screen coordinates are within frame bounds
    let frame_size = frame.size();
    if screen_x >= frame_size.width || screen_y >= frame_size.height {
        return;
    }

    // Render food unconditionally - food generation ensures valid position
    // Snake head rendering will naturally cover food when eating
    let style = Style::default().fg(Color::Red).add_modifier(Modifier::BOLD);
    let cell = frame.buffer_mut().get_mut(screen_x, screen_y);
    cell.set_char('@');
    cell.set_style(style);
}

/// Renders the game footer with score, speed, and wrap status.
///
/// Displays three pieces of information separated by dividers:
/// - Score: Current points (white)
/// - Speed: Current game speed in FPS (cyan)
/// - Wrap: Wall wrapping status ON/OFF (magenta)
///
/// # Arguments
///
/// * `frame` - The terminal frame to render to
/// * `area` - The rectangular area allocated for the footer
/// * `game` - The current game state
/// * `speed` - The current game speed (frames per second)
fn render_footer(frame: &mut Frame, area: Rect, game: &Game, speed: u8) {
    let score_text = format!("Score: {}", game.score);
    let speed_text = format!("Speed: {}", speed);
    let wrap_text = if game.wrap { "Wrap: ON" } else { "Wrap: OFF" };

    let text = Line::from(vec![
        Span::styled(score_text, Style::default().fg(Color::White)),
        Span::raw(" | "),
        Span::styled(speed_text, Style::default().fg(Color::Cyan)),
        Span::raw(" | "),
        Span::styled(wrap_text, Style::default().fg(Color::Magenta)),
    ]);

    let paragraph = Paragraph::new(text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(paragraph, area);
}

/// Calculates a centered rectangle within the given area.
///
/// Creates a rectangle of the specified dimensions, centered both horizontally
/// and vertically within the provided area. If the requested dimensions are
/// larger than the available area, the rectangle is clamped to fit.
///
/// # Arguments
///
/// * `area` - The parent area to center within
/// * `width` - The desired width of the centered rectangle
/// * `height` - The desired height of the centered rectangle
///
/// # Returns
///
/// A `Rect` representing the centered rectangle, possibly clamped to fit
/// within the parent area.
fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);

    let x = area.x + (area.width.saturating_sub(width)) / 2;
    let y = area.y + (area.height.saturating_sub(height)) / 2;

    Rect {
        x,
        y,
        width,
        height,
    }
}
