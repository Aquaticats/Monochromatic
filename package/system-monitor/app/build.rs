//! What:
//!     Turns the window's markup into Rust before Cargo builds the program.
//! Why:
//!     `main.rs` includes what this writes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await compileSlint('ui/app.slint');
//! ```

/// What:
///     Cargo runs this before it compiles the package.
///     `expect` stops with this message when the markup has a mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const main = (): void => { ... };
/// ```
fn main() {
    slint_build::compile("ui/app.slint").expect("the window's markup has to compile");
}
