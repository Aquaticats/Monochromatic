//! What:
//!  The items one Rust source file declares with a restricted visibility.
//! Why:
//!  A move widens only a declaration it can name through a path,
//!  and the TypeScript reader leaves out `use` items and undocumented shapes.
//!  Captured from `narrowItemsOf` in
//!  `native-source-folder-move-widening-the-visibility.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { narrowItemsOf } from './native-source-folder-move-widening-the-visibility.ts';
//! ```

/// Import the line splitter shared with the placement readers.
use crate::source_placement_text_lines::lines_of;
/// Import the narrow record the reader answers with.
use crate::source_move_visibility_types::NarrowItem;
/// Import the declaration name scanner.
use crate::source_move_visibility_rust_scanner::declaration_name;
/// Import the anchored visibility prefix stripper.
use crate::source_move_visibility_rust_scanner::strip_narrow_visibility_prefix;

/// Each restricted item one text declares,
/// in the text's line order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function narrowItemsOf({ text }: { text: string }): { line: number; item: string }[]
/// ```
pub fn narrow_items_of(text: &str) -> Vec<NarrowItem> {
    // The items found so far.
    let mut items: Vec<NarrowItem> = Vec::new();
    // Each line with its zero-based index, as `entries()` numbers them.
    for (at, line) in lines_of(text).iter().enumerate() {
        // The line without its leading indentation.
        let trimmed: &str = line.trim_start();
        if !trimmed.starts_with("pub(") {
            continue;
        }
        // The declaration after its narrow visibility, when the line carries one.
        let rest: &str = match strip_narrow_visibility_prefix(trimmed) {
            Some(found) => found,
            None => continue,
        };
        // The name the declaration writes, when it declares a named item.
        let name: String = match declaration_name(rest) {
            Some(found) => found,
            None => continue,
        };
        items.push(NarrowItem {
            line: at + 1,
            item: name,
        });
    }
    return items;
}
