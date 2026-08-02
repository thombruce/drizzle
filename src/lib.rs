/// Unminified Drizzle CSS. Regenerate with `cargo run --features build --bin drizzle-build`.
pub const CSS: &str = include_str!("../dist/drizzle.css");

/// Minified Drizzle CSS. Regenerate with `cargo run --features build --bin drizzle-build`.
pub const CSS_MIN: &str = include_str!("../dist/drizzle.min.css");
