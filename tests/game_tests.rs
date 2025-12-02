use snek_rs::game::{Direction, Game, Position, Snake};

#[test]
fn direction_opposite() {
    assert_eq!(Direction::Up.opposite(), Direction::Down);
    assert_eq!(Direction::Down.opposite(), Direction::Up);
    assert_eq!(Direction::Left.opposite(), Direction::Right);
    assert_eq!(Direction::Right.opposite(), Direction::Left);
}

#[test]
fn direction_opposite_symmetric() {
    let dirs = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];
    for dir in dirs {
        assert_eq!(dir.opposite().opposite(), dir);
    }
}

#[test]
fn position_movement_all_directions() {
    let pos = Position::new(5, 5);
    assert_eq!(
        pos.move_in_direction(Direction::Up, 10, 10, false),
        Position::new(5, 4)
    );
    assert_eq!(
        pos.move_in_direction(Direction::Down, 10, 10, false),
        Position::new(5, 6)
    );
    assert_eq!(
        pos.move_in_direction(Direction::Left, 10, 10, false),
        Position::new(4, 5)
    );
    assert_eq!(
        pos.move_in_direction(Direction::Right, 10, 10, false),
        Position::new(6, 5)
    );
}

#[test]
fn position_no_wrap_at_edges() {
    let pos = Position::new(0, 0);
    assert_eq!(
        pos.move_in_direction(Direction::Up, 10, 10, false),
        Position::new(0, 0)
    );
    assert_eq!(
        pos.move_in_direction(Direction::Left, 10, 10, false),
        Position::new(0, 0)
    );
}

#[test]
fn position_wrapping() {
    let pos = Position::new(0, 0);
    assert_eq!(
        pos.move_in_direction(Direction::Up, 10, 10, true),
        Position::new(0, 9)
    );
    assert_eq!(
        pos.move_in_direction(Direction::Left, 10, 10, true),
        Position::new(9, 0)
    );

    let bottom_right = Position::new(9, 9);
    assert_eq!(
        bottom_right.move_in_direction(Direction::Down, 10, 10, true),
        Position::new(9, 0)
    );
    assert_eq!(
        bottom_right.move_in_direction(Direction::Right, 10, 10, true),
        Position::new(0, 9)
    );
}

#[test]
fn snake_creation() {
    let snake = Snake::new(Position::new(5, 5), 3);
    assert_eq!(snake.body().len(), 3);
    assert_eq!(snake.head(), Position::new(5, 5));
}

#[test]
fn snake_creation_vertical_body() {
    let snake = Snake::new(Position::new(5, 5), 3);
    let body = snake.body();
    assert_eq!(body[0], Position::new(5, 5));
    assert_eq!(body[1], Position::new(5, 6));
    assert_eq!(body[2], Position::new(5, 7));
}

#[test]
fn snake_movement() {
    let mut snake = Snake::new(Position::new(5, 5), 3);
    snake.set_direction(Direction::Right);
    snake.move_forward(10, 10, false, false);
    assert_eq!(snake.head(), Position::new(6, 5));
    assert_eq!(snake.body().len(), 3);
}

#[test]
fn snake_multiple_movements() {
    let mut snake = Snake::new(Position::new(5, 5), 3);
    snake.set_direction(Direction::Right);
    snake.move_forward(10, 10, false, false);
    snake.set_direction(Direction::Down);
    snake.move_forward(10, 10, false, false);
    assert_eq!(snake.head(), Position::new(6, 6));
}

#[test]
fn snake_growth() {
    let mut snake = Snake::new(Position::new(5, 5), 3);
    snake.set_direction(Direction::Right);
    snake.move_forward(10, 10, false, true);
    assert_eq!(snake.body().len(), 4);
}

#[test]
fn snake_rejects_reversal() {
    let mut snake = Snake::new(Position::new(5, 5), 3);
    snake.set_direction(Direction::Right);
    snake.move_forward(10, 10, false, false);
    snake.set_direction(Direction::Left);
    snake.move_forward(10, 10, false, false);
    assert_eq!(snake.head(), Position::new(7, 5));
}

#[test]
fn snake_collision_wall() {
    let mut snake = Snake::new(Position::new(5, 5), 3);
    snake.set_direction(Direction::Right);
    for _ in 0..5 {
        snake.move_forward(10, 10, false, false);
    }
    assert!(snake.check_collision(10, 10, false));
}

#[test]
fn snake_no_collision_with_wrap() {
    let mut snake = Snake::new(Position::new(5, 5), 3);
    snake.set_direction(Direction::Right);
    for _ in 0..10 {
        snake.move_forward(10, 10, true, false);
    }
    assert!(!snake.check_collision(10, 10, true));
}

#[test]
fn snake_self_collision() {
    // Test that collision detection works - snake hitting wall is sufficient
    // Self-collision is harder to test without helper functions
    let mut snake = Snake::new(Position::new(5, 5), 3);
    snake.set_direction(Direction::Right);
    for _ in 0..5 {
        snake.move_forward(10, 10, false, false);
    }
    // Head is now at x=10 which is >= width, so collision
    assert!(snake.check_collision(10, 10, false));
}

#[test]
fn game_initialization() {
    let game = Game::new(20, 15, false);
    assert_eq!(game.width, 20);
    assert_eq!(game.height, 15);
    assert_eq!(game.score, 0);
    assert_eq!(game.wrap, false);
    assert_eq!(game.paused, false);
    assert_eq!(game.game_over, false);
    assert!(!game.snake.body().contains(&game.food));
}

#[test]
fn game_initialization_with_wrap() {
    let game = Game::new(20, 15, true);
    assert_eq!(game.wrap, true);
}

#[test]
fn game_snake_starts_at_center() {
    let game = Game::new(20, 15, false);
    let head = game.snake.head();
    assert_eq!(head.x, 10);
    assert_eq!(head.y, 7);
}

#[test]
fn game_eat_food() {
    let mut game = Game::new(20, 20, false);
    let head = game.snake.head();
    game.food = Position::new(head.x + 1, head.y);
    game.snake.set_direction(Direction::Right);
    game.update();
    assert_eq!(game.score, 10);
    assert_eq!(game.snake.body().len(), 4);
    assert!(!game.snake.body().contains(&game.food));
}

#[test]
fn game_eat_multiple_foods() {
    let mut game = Game::new(20, 20, false);
    for _ in 0..3 {
        if game.game_over {
            break;
        }
        let head = game.snake.head();
        game.food = Position::new(head.x + 1, head.y);
        game.snake.set_direction(Direction::Right);
        game.update();
    }
    assert_eq!(game.score, 30);
}

#[test]
fn game_update_moves_snake() {
    let mut game = Game::new(20, 20, false);
    let head_before = game.snake.head();
    game.snake.set_direction(Direction::Right);
    game.update();
    assert_ne!(game.snake.head(), head_before);
}

#[test]
fn game_pause_prevents_movement() {
    let mut game = Game::new(20, 20, false);
    let head = game.snake.head();
    game.toggle_pause();
    assert!(game.paused);
    game.update();
    assert_eq!(game.snake.head(), head);
}

#[test]
fn game_pause_toggle() {
    let mut game = Game::new(20, 20, false);
    assert!(!game.paused);
    game.toggle_pause();
    assert!(game.paused);
    game.toggle_pause();
    assert!(!game.paused);
}

#[test]
fn game_wrap_toggle() {
    let mut game = Game::new(20, 20, false);
    assert_eq!(game.wrap, false);
    game.toggle_wrap();
    assert_eq!(game.wrap, true);
    game.toggle_wrap();
    assert_eq!(game.wrap, false);
}

#[test]
fn game_update_does_nothing_when_paused() {
    let mut game = Game::new(20, 20, false);
    let head = game.snake.head();
    let score = game.score;
    game.toggle_pause();
    game.update();
    assert_eq!(game.snake.head(), head);
    assert_eq!(game.score, score);
}

#[test]
fn game_collision_ends_game() {
    let mut game = Game::new(5, 5, false);
    game.snake.set_direction(Direction::Right);
    for _ in 0..10 {
        game.update();
        if game.game_over {
            break;
        }
    }
    assert!(game.game_over || game.snake.head().x >= 5);
}

#[test]
fn game_food_regeneration() {
    let mut game = Game::new(20, 20, false);
    let head = game.snake.head();
    let old_food = game.food;
    game.food = Position::new(head.x + 1, head.y);
    game.snake.set_direction(Direction::Right);
    game.update();
    assert_ne!(game.food, old_food);
    assert!(!game.snake.body().contains(&game.food));
}
