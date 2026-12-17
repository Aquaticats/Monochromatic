//! What:
//! Makes the documents that are timed.
//! Why:
//! Each document is mostly one kind of thing,
//! so a slower or faster run says which part of the crate it comes from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Document = { name: string; text: string };
//! function documents(): Document[];
//! ```

/// What:
/// A text to parse and what to call it.
/// Why:
/// The name stands in the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Document = { name: string; text: string };
/// ```
pub struct Document {
    /// What the report calls it.
    pub name: String,
    /// The JSONC text.
    pub text: String,
}

/// What:
/// How many entries each document has.
/// `usize` is the whole number type for counts;
/// its siblings such as `u32` and `u64` would have to be converted first.
/// Why:
/// One run then takes long enough to be timed and short enough for many rounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENTRIES = 2_000;
/// ```
const ENTRIES: usize = 2_000;

/// What:
/// Makes one object with many entries.
/// `fn(usize) -> String` is a function that writes the entry with that number.
/// Why:
/// Every document has the same shape around a different content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function object(name: string, entry: (index: number) => string): Document
/// ```
fn object(
    name: &str,
    entry: fn(usize) -> String,
) -> Document {
    let mut text: String = String::from("{\n");
    for index in 0..ENTRIES {
        text.push_str(&entry(index));
        text.push('\n');
    }
    text.push_str("}\n");
    return Document {
        name: String::from(name),
        text,
    };
}

/// Texts without anything special in them.
fn plain_texts(index: usize) -> String {
    return format!("  \"setting-{index}\": \"package/some/folder/with/a/name-{index}\",");
}

/// Long texts,
/// as in descriptions.
fn long_texts(index: usize) -> String {
    let sentence: String = "The order decides which rule acts first. ".repeat(8);
    return format!("  \"description-{index}\": \"{sentence}\",");
}

/// Texts with escapes,
/// as in patterns.
fn escapes(index: usize) -> String {
    return format!("  \"pattern-{index}\": \"^git\\\\s+push(?:\\\\s|$)\\n\\u00e9\\\"{index}\",");
}

/// Texts beyond ASCII.
fn other_alphabets(index: usize) -> String {
    return format!("  \"sm\u{f6}rg\u{e5}s-{index}\": \"\u{5bff}\u{53f8} \u{1f363} {index}\",");
}

/// Numbers in every spelling.
fn numbers(index: usize) -> String {
    return format!("  \"n{index}\": [{index}, -{index}.50, {index}e3, 0.000{index}],");
}

/// A comment line in front of each entry and one behind it.
fn comments(index: usize) -> String {
    return format!("  // Says what entry {index} is for.\n  \"c{index}\": true, // and more");
}

/// Objects in lists in objects.
fn nesting(index: usize) -> String {
    return format!(
        "  \"level-{index}\": {{ \"list\": [{{ \"inner\": [[], {{}}, [null]] }}, false] }},"
    );
}

/// What:
/// Many comment lines directly below each other,
/// as in a long explanation at the top of a file.
/// Why:
/// They are joined into one comment,
/// and joining must not copy the earlier lines again for every new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneLongComment(): Document
/// ```
fn one_long_comment() -> Document {
    let mut text: String = String::new();
    for index in 0..ENTRIES {
        text.push_str(&format!(
            "// Line {index} of an explanation at the top of the file.\n"
        ));
    }
    text.push_str("[]\n");
    return Document {
        name: String::from("one long comment"),
        text,
    };
}

/// What:
/// Gives all documents.
/// Why:
/// The report has one line for each job on each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function documents(): Document[]
/// ```
pub fn documents() -> Vec<Document> {
    return vec![
        object("plain texts", plain_texts),
        object("long texts", long_texts),
        object("escapes", escapes),
        object("other alphabets", other_alphabets),
        object("numbers", numbers),
        object("comments", comments),
        object("nesting", nesting),
        one_long_comment(),
    ];
}
