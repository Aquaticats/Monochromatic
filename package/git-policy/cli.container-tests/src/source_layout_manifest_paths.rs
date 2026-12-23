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
    /// Each `[lib]` or `[[bin]]` path the manifest declares,
    /// in the manifest's own order.
    pub paths: Vec<String>,
    /// The last edition any table of the manifest declares,
    /// empty when none states one.
    pub edition: String,
}

/// What:
///  `ManifestTable` is one bracketed header of a manifest together with the lines under it.
///  Its sibling a single flat line list would lose which table a key belongs to.
/// Why:
///  a `path` or `edition` key is read only from its own table,
///  so a key in an unrelated table is not mistaken for a crate setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestTable = { name: string; lines: string[] };
/// ```
struct ManifestTable {
    /// The table name between the brackets,
    /// such as `lib`,
    /// `bin` or `dependencies`.
    name: String,
    /// The lines between this header and the next header,
    /// or to the end of the file for the last table.
    lines: Vec<String>,
}

/// What:
///  `ManifestAssignment` is one `key = "value"` line of a manifest read apart.
///  Its sibling a pair of strings would let a key and a value swap places unnoticed.
/// Why:
///  the manifest path reader compares the key with `path` or `edition` and keeps the quoted value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestAssignment = { key: string; value: string };
/// ```
struct ManifestAssignment {
    /// The key before the equals sign,
    /// trimmed of surrounding blanks.
    key: String,
    /// The value between the outer quotes,
    /// with the quotes dropped.
    value: String,
}

/// What:
///  `table_name_of` reads the name of a bracketed manifest header line.
///  Its sibling a full TOML parser would be a dependency the package does not take for one key.
/// Why:
///  the manifest reader walks plain lines and needs to know where each table begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = line.trim(); if (!trimmed.startsWith('[') || !trimmed.endsWith(']')) return undefined; const between = trimmed.slice(1, -1); return between.startsWith('[') ? between.slice(1, -1) : between;
/// ```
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

/// What:
///  `assignment_of` reads one `key = "value"` manifest line.
/// Why:
///  a line that has no quoted value on its right hand side is skipped,
///  so an array or table assignment never becomes a path or edition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const match = /^\s*([^=]+?)\s*=\s*"([^"]*)"\s*$/.exec(line); return match ? { key: match[1], value: match[2] } : undefined;
/// ```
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

/// What:
///  `tables_of` groups one manifest's lines under its bracketed headers in file order.
/// Why:
///  looking a key up inside one table keeps a `path` in another table out of the crate's paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = text.split('\n'); const headers = ...; return headers.map(([at, name], i) => ({ name, lines: lines.slice(at + 1, headers[i + 1]?.[0] ?? lines.length) }));
/// ```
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

/// What:
///  `values_of_key` lists every value one table assigns to one key,
///  in the order written.
/// Why:
///  the edition is the last value any table assigns,
///  so the reader needs every assignment and not just the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.lines.map(assignmentOf).filter((a) => a?.key === key).map((a) => a.value);
/// ```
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
