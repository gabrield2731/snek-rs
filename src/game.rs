//! Core game logic module for the Snake game.
//!
//! This module contains the fundamental game entities and mechanics:
//! - `Direction`: Represents the four cardinal directions for snake movement
//! - `Position`: A 2D coordinate on the game board
//! - `Snake`: The player-controlled snake entity with body segments and movement logic
//! - `Game`: The main game state manager that handles updates, scoring, and food generation
//!
//! The game logic is designed to be pure and testable, with all rendering and I/O
//! handled by separate modules.

use rand::Rng;

/// Represents the four cardinal directions for snake movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// Returns the opposite direction.
    ///
    /// # Examples
    ///
    /// ```
    /// use snek_rs::game::Direction;
    /// assert_eq!(Direction::Up.opposite(), Direction::Down);
    /// ```
    pub fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

/// Represents a 2D position on the game board.
///
/// Coordinates are zero-indexed, with (0, 0) at the top-left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    /// The x-coordinate (horizontal position)
    pub x: u16,
    /// The y-coordinate (vertical position)
    pub y: u16,
}

impl Position {
    /// Creates a new position with the given coordinates.
    pub fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }

    /// Moves this position in the specified direction, respecting board boundaries.
    ///
    /// # Arguments
    ///
    /// * `direction` - The direction to move
    /// * `width` - The width of the game board
    /// * `height` - The height of the game board
    /// * `wrap` - If `true`, positions wrap around edges; if `false`, movement stops at boundaries
    ///
    /// # Returns
    ///
    /// A new `Position` representing the result of the movement.
    pub fn move_in_direction(
        &self,
        direction: Direction,
        width: u16,
        height: u16,
        wrap: bool,
    ) -> Position {
        if wrap {
            match direction {
                Direction::Up => {
                    if self.y == 0 {
                        Position::new(self.x, height - 1)
                    } else {
                        Position::new(self.x, self.y - 1)
                    }
                }
                Direction::Down => {
                    if self.y + 1 >= height {
                        Position::new(self.x, 0)
                    } else {
                        Position::new(self.x, self.y + 1)
                    }
                }
                Direction::Left => {
                    if self.x == 0 {
                        Position::new(width - 1, self.y)
                    } else {
                        Position::new(self.x - 1, self.y)
                    }
                }
                Direction::Right => {
                    if self.x + 1 >= width {
                        Position::new(0, self.y)
                    } else {
                        Position::new(self.x + 1, self.y)
                    }
                }
            }
        } else {
            match direction {
                Direction::Up => Position::new(self.x, self.y.saturating_sub(1)),
                Direction::Down => Position::new(self.x, self.y + 1),
                Direction::Left => Position::new(self.x.saturating_sub(1), self.y),
                Direction::Right => Position::new(self.x + 1, self.y),
            }
        }
    }
}

/// Represents the snake entity in the game.
///
/// The snake consists of a body (vector of positions) and maintains both its current
/// direction and the next direction to allow for queued direction changes that prevent
/// immediate reversal.
pub struct Snake {
    /// The body segments of the snake, with the head at index 0
    body: Vec<Position>,
    /// The current direction of movement
    direction: Direction,
    /// The next direction to move (queued to prevent instant reversal)
    next_direction: Direction,
}

impl Snake {
    /// Creates a new snake at the given starting position with the specified initial length.
    ///
    /// The snake body is created vertically downward from the start position.
    ///
    /// # Arguments
    ///
    /// * `start_pos` - The initial position of the snake's head
    /// * `initial_length` - The number of body segments (including the head)
    pub fn new(start_pos: Position, initial_length: usize) -> Self {
        let mut body = vec![start_pos];
        for i in 1..initial_length {
            body.push(Position::new(start_pos.x, start_pos.y + i as u16));
        }
        Self {
            body,
            direction: Direction::Up,
            next_direction: Direction::Up,
        }
    }

    /// Returns the position of the snake's head.
    pub fn head(&self) -> Position {
        *self.body.first().unwrap()
    }

    /// Returns a slice of all body segment positions.
    pub fn body(&self) -> &[Position] {
        &self.body
    }

    /// Sets the snake's direction, preventing immediate reversal.
    ///
    /// If the new direction is opposite to the current direction, the change is ignored
    /// to prevent the snake from accidentally killing itself.
    pub fn set_direction(&mut self, direction: Direction) {
        if direction != self.direction.opposite() {
            self.next_direction = direction;
        }
    }

    /// Moves the snake forward one step in its current direction.
    ///
    /// # Arguments
    ///
    /// * `width` - The width of the game board
    /// * `height` - The height of the game board
    /// * `wrap` - Whether positions should wrap around edges
    /// * `grow` - If `true`, the snake grows by one segment; if `false`, the tail is removed
    pub fn move_forward(&mut self, width: u16, height: u16, wrap: bool, grow: bool) {
        self.direction = self.next_direction;
        let new_head = self
            .head()
            .move_in_direction(self.direction, width, height, wrap);
        self.body.insert(0, new_head);
        if !grow {
            self.body.pop();
        }
    }

    /// Checks if the snake has collided with walls or itself.
    ///
    /// # Arguments
    ///
    /// * `width` - The width of the game board
    /// * `height` - The height of the game board
    /// * `wrap` - Whether wall wrapping is enabled (wall collisions are ignored if `true`)
    ///
    /// # Returns
    ///
    /// `true` if a collision is detected, `false` otherwise.
    pub fn check_collision(&self, width: u16, height: u16, wrap: bool) -> bool {
        let head = self.head();

        if !wrap && (head.x >= width || head.y >= height) {
            return true;
        }

        for segment in self.body.iter().skip(1) {
            if *segment == head {
                return true;
            }
        }

        false
    }
}

/// The main game state structure.
///
/// Manages the snake, food placement, scoring, and game state (paused, game over).
/// The game logic is updated through the `update()` method, which handles movement,
/// collision detection, food consumption, and score updates.
pub struct Game {
    /// The player's snake
    pub snake: Snake,
    /// The current food position
    pub food: Position,
    /// The width of the game board
    pub width: u16,
    /// The height of the game board
    pub height: u16,
    /// The current score (increases by 10 for each food eaten)
    pub score: u32,
    /// Whether wall wrapping is enabled
    pub wrap: bool,
    /// Whether the game is currently paused
    pub paused: bool,
    /// Whether the game has ended
    pub game_over: bool,
}

impl Game {
    /// Creates a new game with the specified dimensions and wrap setting.
    ///
    /// The snake is initialized at the center of the board with a length of 3,
    /// and food is placed at a random position not occupied by the snake.
    ///
    /// # Arguments
    ///
    /// * `width` - The width of the game board
    /// * `height` - The height of the game board
    /// * `wrap` - Whether wall wrapping should be enabled
    pub fn new(width: u16, height: u16, wrap: bool) -> Self {
        let start_pos = Position::new(width / 2, height / 2);
        let snake = Snake::new(start_pos, 3);
        let food = Self::generate_food(&snake, width, height);

        Self {
            snake,
            food,
            width,
            height,
            score: 0,
            wrap,
            paused: false,
            game_over: false,
        }
    }

    /// Updates the game state by one frame.
    ///
    /// This method:
    /// - Moves the snake forward
    /// - Checks for collisions (wall or self)
    /// - Handles food consumption (grows snake, increases score, spawns new food)
    /// - Detects when the board is full (victory condition)
    ///
    /// Does nothing if the game is paused or already over.
    pub fn update(&mut self) {
        if self.paused || self.game_over {
            return;
        }

        // Check if snake will eat food before moving
        let will_eat_food = {
            let next_head = self.snake.head().move_in_direction(
                self.snake.next_direction,
                self.width,
                self.height,
                self.wrap,
            );
            next_head == self.food
        };

        // Move forward, growing if food will be eaten
        self.snake
            .move_forward(self.width, self.height, self.wrap, will_eat_food);

        if self
            .snake
            .check_collision(self.width, self.height, self.wrap)
        {
            self.game_over = true;
            return;
        }

        // If food was eaten, update score and spawn new food
        if will_eat_food {
            self.score += 10;
            let total_cells = (self.width as usize) * (self.height as usize);
            // Check if board is full (snake length equals total cells)
            if self.snake.body().len() >= total_cells {
                self.game_over = true;
                return; // Board is full, game over
            }
            self.food = Self::generate_food(&self.snake, self.width, self.height);
        }
    }

    /// Generates a new food position that is not occupied by the snake.
    ///
    /// Uses an efficient algorithm that switches between random and sequential search
    /// based on how full the board is. For sparse boards, random generation is faster.
    /// For dense boards (more than 50% full), sequential search is more efficient.
    ///
    /// # Arguments
    ///
    /// * `snake` - The current snake to avoid placing food on
    /// * `width` - The width of the game board
    /// * `height` - The height of the game board
    ///
    /// # Returns
    ///
    /// A valid position for food that is not occupied by the snake.
    fn generate_food(snake: &Snake, width: u16, height: u16) -> Position {
        let mut rng = rand::thread_rng();
        let snake_body = snake.body();
        let total_cells = (width as usize) * (height as usize);

        // If snake takes up most of the board, use a more efficient method
        if snake_body.len() > total_cells / 2 {
            // Try each position sequentially until we find an empty one
            for y in 0..height {
                for x in 0..width {
                    let pos = Position::new(x, y);
                    if !snake_body.contains(&pos) {
                        return pos;
                    }
                }
            }
        }

        // Otherwise, use random generation (faster for sparse boards)
        // If board is more than 70% full, use sequential search directly
        let snake_ratio = (snake_body.len() as f64) / (total_cells as f64);
        if snake_ratio > 0.7 {
            // Board is getting full, use sequential search for efficiency
            for y in 0..height {
                for x in 0..width {
                    let pos = Position::new(x, y);
                    if !snake_body.contains(&pos) {
                        return pos;
                    }
                }
            }
            // Board is full (shouldn't happen in normal gameplay)
            return Position::new(0, 0);
        }

        // Random generation for sparse boards
        let mut attempts = 0;
        loop {
            let pos = Position::new(rng.gen_range(0..width), rng.gen_range(0..height));
            if !snake_body.contains(&pos) {
                return pos;
            }
            attempts += 1;
            // Fallback to sequential search if random search takes too long
            if attempts > 50 {
                for y in 0..height {
                    for x in 0..width {
                        let pos = Position::new(x, y);
                        if !snake_body.contains(&pos) {
                            return pos;
                        }
                    }
                }
                // Board is full (shouldn't happen in normal gameplay)
                return Position::new(0, 0);
            }
        }
    }

    /// Toggles the pause state of the game.
    ///
    /// Has no effect if the game is already over.
    pub fn toggle_pause(&mut self) {
        if !self.game_over {
            self.paused = !self.paused;
        }
    }

    /// Toggles the wall wrapping setting.
    ///
    /// Has no effect if the game is already over.
    pub fn toggle_wrap(&mut self) {
        if !self.game_over {
            self.wrap = !self.wrap;
        }
    }
}
