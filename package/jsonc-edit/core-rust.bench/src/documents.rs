//! What:
//! Makes the documents that are timed.
//! Why:
//! Each document is mostly one kind of thing,
//! so a slower or faster run says which part of the crate it comes from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Document = { name: string; jsonc: string; json: string };
//! function documents(): Document[];
//! ```

/// What:
/// The same data as JSONC and as plain JSON.
/// Why:
/// `serde_json` takes no comments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Document = { name: string; jsonc: string; json: string };
/// ```
pub struct Document {
    /// What the report calls it.
    pub name: &'static str,
    /// What this crate reads.
    pub jsonc: String,
    /// What `serde_json` reads.
    pub json: String,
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
/// Joins the entries of one object.
/// `fn(usize) -> String` is a function that writes the entry with that number.
/// Why:
/// Every document has the same shape around a different content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function object(entry: (index: number) => string): string
/// ```
fn object(entry: fn(usize) -> String) -> String {
    let entries: Vec<String> = (0..ENTRIES).map(entry).collect();
    return format!("{{\n{}\n}}\n", entries.join(",\n"));
}

/// What:
/// Makes a document without comments.
/// Why:
/// Both libraries then read the same text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutComments(name: string, entry: (index: number) => string): Document
/// ```
fn without_comments(
    name: &'static str,
    entry: fn(usize) -> String,
) -> Document {
    let text: String = object(entry);
    return Document {
        name,
        jsonc: text.clone(),
        json: text,
    };
}

/// Texts without anything special in them.
fn plain_texts(index: usize) -> String {
    return format!("  \"setting-{index}\": \"package/some/folder/with/a/name-{index}\"");
}

/// Long texts,
/// as in descriptions.
fn long_texts(index: usize) -> String {
    let sentence: String = "The order decides which rule acts first. ".repeat(8);
    return format!("  \"description-{index}\": \"{sentence}\"");
}

/// Texts with escapes,
/// as in patterns.
fn escapes(index: usize) -> String {
    return format!("  \"pattern-{index}\": \"^git\\\\s+push(?:\\\\s|$)\\n\\u00e9\\\"{index}\"");
}

/// Texts beyond ASCII.
fn other_alphabets(index: usize) -> String {
    return format!("  \"sm\u{f6}rg\u{e5}s-{index}\": \"\u{5bff}\u{53f8} \u{1f363} {index}\"");
}

/// Numbers in every spelling.
fn numbers(index: usize) -> String {
    return format!("  \"n{index}\": [{index}, -{index}.50, {index}e3, 0.000{index}]");
}

/// Objects in lists in objects.
fn nesting(index: usize) -> String {
    return format!(
        "  \"level-{index}\": {{ \"list\": [{{ \"inner\": [[], {{}}, [null]] }}, false] }}"
    );
}

/// Entries that hold next to nothing.
fn switches(index: usize) -> String {
    return format!("  \"c{index}\": true");
}

/// The same entries with an explanation in front of each.
fn explained_switches(index: usize) -> String {
    return format!("  // Says what entry {index} is for.\n{}", switches(index));
}

/// One line of a long explanation at the top of a file.
fn line_of_an_explanation(index: usize) -> String {
    return format!("// Line {index} of an explanation at the top of the file.\n");
}

/// What:
/// Gives all documents.
/// Why:
/// The report has one line for each job on each of them.
/// The long comment at the end is joined from many lines,
/// and joining must not copy the earlier lines again for every new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function documents(): Document[]
/// ```
pub fn documents() -> Vec<Document> {
    let explanation: String = (0..ENTRIES).map(line_of_an_explanation).collect();
    return vec![
        without_comments("plain texts", plain_texts),
        without_comments("long texts", long_texts),
        without_comments("escapes", escapes),
        without_comments("other alphabets", other_alphabets),
        without_comments("numbers", numbers),
        without_comments("nesting", nesting),
        Document {
            name: "comments",
            jsonc: object(explained_switches),
            json: object(switches),
        },
        Document {
            name: "one long comment",
            jsonc: format!("{explanation}{}", object(switches)),
            json: object(switches),
        },
    ];
}
