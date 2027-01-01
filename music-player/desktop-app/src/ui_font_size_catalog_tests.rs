//! A test that every font size of the window comes from the catalog (D161).
//!
//! What:
//! it reads the markup files in `ui/`,
//! looks at every property that is a font size,
//! and refuses a number in its value.
//! Why:
//! the key badge once had its size typed in where its text is drawn,
//! where nobody who read the type scale could see it.

use std::path::Path;

/// The two files that are the catalog,
/// so numbers belong in them:
/// the type scale,
/// and the sizes a person can change.
const CATALOG_FILES: [&str; 2] = ["theme.slint", "text_size.slint"];

/// The property that asks the system for its own font size.
/// It is written `1rem`,
/// and no text is drawn at it.
const SYSTEM_SIZE_PROBE: &str = "os-font-size";

/// The properties that start with `font-` and are no size.
const FONT_PROPERTIES_WITHOUT_A_SIZE: [&str; 4] = [
    "font-weight",
    "font-family",
    "font-italic",
    "font-variations",
];

/// Says whether a property of this name is a font size.
/// Why:
/// the deck's texts take their size through properties of their own (`size`,
/// `label-size`,
/// `font-title`),
/// so a number typed there would reach the text just the same.
fn names_a_font_size(name: &str) -> bool {
    if name == SYSTEM_SIZE_PROBE || FONT_PROPERTIES_WITHOUT_A_SIZE.contains(&name) {
        return false;
    }
    return name == "size"
        || name == "label-size"
        || name.ends_with("font-size")
        || name.starts_with("font-");
}

/// Every font size in one markup text,
/// as its name and its value.
/// Note:
/// comments are cut off first,
/// so a size that is only spoken of does not count.
fn font_sizes_in(markup: &str) -> Vec<(String, String)> {
    let code: String = markup
        .lines()
        .map(|line: &str| -> &str {
            return line.split("//").next().unwrap_or("");
        })
        .collect::<Vec<&str>>()
        .join("\n");
    let mut found: Vec<(String, String)> = Vec::new();
    for statement in code.split([';', '{', '}']) {
        let Some((before, value)) = statement.split_once(':') else {
            continue;
        };
        // The name is the last word before the colon, as in `property <length> font-title: ...`.
        let name: &str = before.split_whitespace().next_back().unwrap_or("");
        if names_a_font_size(name) {
            found.push((name.to_string(), value.trim().to_string()));
        }
    }
    return found;
}

/// Says whether a value has a number of its own,
/// also as a factor on a size from the catalog.
fn has_a_number(value: &str) -> bool {
    return value.chars().any(|character: char| -> bool {
        return character.is_ascii_digit();
    });
}

/// Says whether a font size value passes a catalog value through the system scale table `Sp.of`.
/// Why:
/// `Sp.of` takes a number,
/// so a catalog length is divided by `1px` first;
/// that unit conversion is the only number the value may hold.
fn is_a_catalog_size_through_sp(value: &str) -> bool {
    return value.starts_with("Sp.of(")
        && value.ends_with(" / 1px)")
        && !has_a_number(&value[6..value.len() - 7]);
}

/// No markup file outside the catalog types in a font size.
#[test]
fn no_font_size_is_typed_in_outside_the_catalog() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut sizes_read: usize = 0;
    let mut typed_in: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the markup folder lists") {
        let path = entry.expect("an entry of the markup folder reads").path();
        let file: String = path
            .file_name()
            .expect("an entry has a name")
            .to_string_lossy()
            .into_owned();
        if !file.ends_with(".slint") || CATALOG_FILES.contains(&file.as_str()) {
            continue;
        }
        let markup: String = std::fs::read_to_string(&path).expect("the markup file reads");
        for (name, value) in font_sizes_in(&markup) {
            sizes_read += 1;
            if has_a_number(&value) && !is_a_catalog_size_through_sp(&value) {
                typed_in.push(format!("{file}: {name}: {value}"));
            }
        }
    }
    assert!(
        sizes_read > 0,
        "the test found no font size at all, so it read the wrong files"
    );
    assert!(
        typed_in.is_empty(),
        "font sizes come from ui/theme.slint or ui/text_size.slint (D161); typed in instead: {typed_in:#?}"
    );
}

/// The reading finds a typed number under each kind of name,
/// and leaves what is no font size alone.
#[test]
fn the_reading_tells_a_typed_size_from_one_of_the_catalog() {
    let typed = |markup: &str| -> bool {
        return font_sizes_in(markup)
            .iter()
            .any(|(_, value): &(String, String)| -> bool {
                return has_a_number(value) && !is_a_catalog_size_through_sp(value);
            });
    };
    for markup in [
        "Text { font-size: 11px; }",
        "Text { font-size: Theme.body-small * 1.5; }",
        "Text { font-size: root.wide ? Theme.body-small : 13px; }",
        "property <length> font-title: 15px;",
        "DeckLabel { size: 13px; }",
    ] {
        assert!(typed(markup), "{markup}");
    }
    for markup in [
        "Text { font-size: Theme.body-small; }",
        "Text { font-size: Sp.of(TextSize.pane-title / 1px); }",
        "property <length> font-title: Theme.title-medium * root.text-scale;",
        "Text { font-weight: 700; }",
        "out property <length> os-font-size: 1rem;",
        "// font-size: 11px;",
        "Rectangle { height: 18px; }",
    ] {
        assert!(!typed(markup), "{markup}");
    }
    for markup in [
        "Text { font-size: Sp.of(13 / 1px); }",
        "Text { font-size: Sp.of(TextSize.pane-title * 1.5 / 1px); }",
    ] {
        assert!(typed(markup), "{markup}");
    }
}
