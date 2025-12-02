use clap::Parser;
use snek_rs::config::Config;

#[test]
fn config_defaults() {
    let config = Config::parse_from(&["snek-rs"]);
    assert_eq!(config.width, 30);
    assert_eq!(config.height, 20);
    assert_eq!(config.speed, 8);
    assert_eq!(config.wrap, false);
}

#[test]
fn config_custom_width() {
    let config = Config::parse_from(&["snek-rs", "--width", "50"]);
    assert_eq!(config.width, 50);
    assert_eq!(config.height, 20);
}

#[test]
fn config_custom_height() {
    let config = Config::parse_from(&["snek-rs", "--height", "25"]);
    assert_eq!(config.width, 30);
    assert_eq!(config.height, 25);
}

#[test]
fn config_custom_speed() {
    let config = Config::parse_from(&["snek-rs", "--speed", "15"]);
    assert_eq!(config.speed, 15);
}

#[test]
fn config_wrap_enabled() {
    let config = Config::parse_from(&["snek-rs", "--wrap"]);
    assert_eq!(config.wrap, true);
}

#[test]
fn config_custom_values() {
    let config = Config::parse_from(&[
        "snek-rs", "--width", "50", "--height", "25", "--speed", "15", "--wrap",
    ]);
    assert_eq!(config.width, 50);
    assert_eq!(config.height, 25);
    assert_eq!(config.speed, 15);
    assert_eq!(config.wrap, true);
}
