//! What:
//!  Reading the `[lib]` and `[[bin]]` paths and the edition of a crate manifest.
//! Why:
//!  A source move reads the source root from the crate's own manifest rather than a constant,
//!  so a manifest that changes its paths or edition changes the answer.
//!  Captured from `package/git-policy/cli/bin/native-source-layout-the-manifest-paths.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { manifestPaths, type ManifestPaths } from './native-source-layout-the-manifest-paths.ts';
//! ```

/// Import serialization so corpus cases compare the manifest answer directly.
use serde::Serialize;

/// What:
///  The paths and edition one manifest declares.
/// Why:
///  The source root and formatter edition are read from one parse of one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestPaths = { paths: string[]; edition: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ManifestPaths {
    // Each `[lib]` or `[[bin]]` path in manifest order.
    pub paths: Vec<String>,
    // The last edition the manifest declares, or empty text.
    pub edition: String,
}

// One bracketed table and the lines under it.
struct ManifestTable {
    // The table name between the brackets.
    name: String,
    // The lines up to the next header.
    lines: Vec<String>,
}

// One `key = "value"` assignment.
struct ManifestAssignment {
    // The assigned key.
    key: String,
    // The quoted value without its quotes.
    value: String,
}

// The name a bracketed manifest line opens, or None for any other line.
fn table_name_of(line: &str) -> Option<String> {
    // The line without surrounding blanks.
    let trimmed: &str = line.trim();
    if !(trimmed.starts_with('[') && trimmed.ends_with(']')) {
        return None;
    }
    // The text between the outer brackets.
    let between: &str = &trimmed[1..trimmed.len() - 1];
    if between.starts_with('[') && between.ends_with(']') {
        return Some(between[1..between.len() - 1].to_string());
    }
    return Some(between.to_string());
}

// The key and quoted value one manifest line assigns.
fn assignment_of(line: &str) -> Option<ManifestAssignment> {
    // The line without surrounding blanks.
    let trimmed: &str = line.trim();
    // Where the first quote and the equals sign stand.
    let quote: Option<usize> = trimmed.find('"');
    let equals: Option<usize> = trimmed.find('=');
    let quote_at: usize = quote?;
    let equals_at: usize = equals?;
    if quote_at < equals_at || !trimmed.ends_with('"') {
        return None;
    }
    if quote_at + 1 > trimmed.len() - 1 {
        return None;
    }
    // The key before the equals sign and the value between the outer quotes.
    let key: String = trimmed[..equals_at].trim().to_string();
    let value: String = trimmed[quote_at + 1..trimmed.len() - 1].to_string();
    if key.is_empty() || value.is_empty() {
        return None;
    }
    return Some(ManifestAssignment {
        key,
        value,
    });
}

// The tables of one manifest in the order the file writes them.
fn tables_of(text: &str) -> Vec<ManifestTable> {
    // The file's lines, with the same split JavaScript uses.
    let lines: Vec<&str> = text.split('\n').collect();
    // Every bracketed header with its line number and name.
    let mut headers: Vec<(usize, String)> = Vec::new();
    for (line_number, line) in lines.iter().enumerate() {
        if let Some(name) = table_name_of(line) {
            headers.push((line_number, name));
        }
    }
    // Each header paired with the header that ends it.
    let mut tables: Vec<ManifestTable> = Vec::new();
    for (position, (line_number, name)) in headers.iter().enumerate() {
        let end: usize = match headers.get(position + 1) {
            Some((next_line, _)) => *next_line,
            None => lines.len(),
        };
        tables.push(ManifestTable {
            name: name.clone(),
            lines: lines[line_number + 1..end]
                .iter()
                .map(|one| return one.to_string())
                .collect(),
        });
    }
    return tables;
}

// Every value one table assigns a key, in the order written.
fn values_of_key(
    table: &ManifestTable,
    key: &str,
) -> Vec<String> {
    // The matching values found so far.
    let mut values: Vec<String> = Vec::new();
    for line in &table.lines {
        if let Some(assigned) = assignment_of(line)
            && assigned.key == key
        {
            values.push(assigned.value);
        }
    }
    return values;
}

/// What:
///  Read the source-root paths and the edition from one manifest text.
/// Why:
///  `readSourceLayout` reads both facts from the crate's own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// manifestPaths({ text });
/// ```
pub fn manifest_paths(text: &str) -> ManifestPaths {
    // The manifest's tables in file order.
    let tables: Vec<ManifestTable> = tables_of(text);
    // Each `[lib]` and `[[bin]]` path the manifest declares.
    let mut paths: Vec<String> = Vec::new();
    for table in &tables {
        if table.name == "lib" || table.name == "bin" {
            paths.extend(values_of_key(table, "path"));
        }
    }
    // The last edition any table declares.
    let mut editions: Vec<String> = Vec::new();
    for table in &tables {
        editions.extend(values_of_key(table, "edition"));
    }
    let edition: String = editions.last().cloned().unwrap_or_default();
    return ManifestPaths {
        paths,
        edition,
    };
}
