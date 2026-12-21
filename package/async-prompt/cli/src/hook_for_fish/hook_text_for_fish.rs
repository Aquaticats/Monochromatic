//! What:
//! The text of the hook that fish sources at startup.
//! Why:
//! The hook ships inside the program,
//! and this file is the one place that turns its `.fish` file into text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const HOOK_TEXT_FOR_FISH = readFileSync(new URL('./hook_for_fish.fish', import.meta.url), 'utf8');
//! ```

/// What:
/// `HOOK_TEXT_FOR_FISH` is the hook file's whole text,
/// copied in while the program is built by `include_str!`.
/// Why:
/// `async-prompt init fish` prints this text for a fish start file to source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOOK_TEXT_FOR_FISH: string = fs.readFileSync(new URL('./hook_for_fish.fish', import.meta.url), 'utf8');
/// ```
pub const HOOK_TEXT_FOR_FISH: &str = include_str!("hook_for_fish.fish");
