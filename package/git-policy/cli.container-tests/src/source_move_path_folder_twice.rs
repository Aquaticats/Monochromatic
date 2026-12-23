//! What:
//!  The refusal a file earns when it writes one carried folder in two spellings,
//!  the `use` alias that keeps a renamed module's written name,
//!  and whole-path replacement.
//! Why:
//!  A move rewrites only the spellings it knows,
//!  so a file left naming one folder two ways is refused before any write.
//!  Captured from `native-source-folder-move-a-file-that-writes-a-folder-twice.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { spellingsThatDisagree, useNamesKept, replaceWholePath } from './native-source-folder-move-a-file-that-writes-a-folder-twice.ts';
//! ```

/// Import the linear boundary matchers.
use crate::source_move_path_lexing::{
    AfterRule,
    BeforeRule,
    contains_whole_occurrence,
    replace_all_literal,
    replace_matches,
};
/// Import path helpers.
use crate::source_move_path_paths::last_segment;
/// Import the folder spelling readers.
use crate::source_move_path_spellings::{
    crate_chains_of,
    spellings_of_a_folder_in,
};
/// Import the carried folder and path rewrite records.
use crate::source_move_path_types::{
    CarriedFolder,
    PathRewrite,
};
/// Import the placement record.
use crate::source_placement::FilePlacement;

/// Count non-overlapping occurrences of one needle,
/// as `text.split(needle).length - 1` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(needle).length - 1;
/// ```
fn count_occurrences(
    text: &str,
    needle: &str,
) -> usize {
    if needle.is_empty() {
        return 0;
    }
    let mut count: usize = 0;
    let mut at: usize = 0;
    while let Some(offset) = text[at..].find(needle) {
        count += 1;
        at += offset + needle.len();
        if at >= text.len() {
            break;
        }
    }
    return count;
}

/// The inputs one disagreement reading takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpellingsThatDisagreeInput = { path: string; before: string; after: string; carried: readonly CarriedFolder[]; rewrites: readonly PathRewrite[]; sourceRoot: string; childFolders: ReadonlySet<string> };
/// ```
pub struct SpellingsThatDisagreeInput<'a> {
    /// The file's path,
    /// for the refusal's sentence.
    pub path: &'a str,
    /// The file's text before the rewrite.
    pub before: &'a str,
    /// The file's text after the rewrite.
    pub after: &'a str,
    /// The folders this move carries.
    pub carried: &'a [CarriedFolder],
    /// The path pairs the move rewrites.
    pub rewrites: &'a [PathRewrite],
    /// The crate's source root.
    pub source_root: &'a str,
    /// The folders standing inside each carried folder.
    pub child_folders: &'a [String],
}

/// What:
///  `trim_one_slash` drops one trailing slash from a path.
///  Its sibling `without_one_trailing_slash` in the rewrite module does the same for folder folding.
/// Why:
///  a folder and its slashed spelling must be counted as the same spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.endsWith('/') ? path.slice(0, -1) : path;
/// ```
fn trim_one_slash(path: &str) -> &str {
    return path.strip_suffix('/').unwrap_or(path);
}

/// One sentence per path the file writes two ways after the rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spellingsThatDisagree({ path, before, after, carried, rewrites, sourceRoot, childFolders });
/// ```
pub fn spellings_that_disagree(input: &SpellingsThatDisagreeInput<'_>) -> Vec<String> {
    let mut answer: Vec<String> = Vec::new();
    for folder in input.carried {
        let keeps_its_name: bool = folder
            .to
            .iter()
            .any(|target| return last_segment(trim_one_slash(target)) == folder.from);
        if keeps_its_name {
            continue;
        }
        let rewrote_one: bool = folder.under.iter().any(|from| {
            return count_occurrences(input.before, from) > count_occurrences(input.after, from);
        });
        if !rewrote_one {
            continue;
        }
        let crate_chains: Vec<String> = crate_chains_of(&folder.path_under_src, input.source_root);
        let was: Vec<(String, usize)> = spellings_of_a_folder_in(
            input.before,
            &folder.from,
            &crate_chains,
            input.source_root,
            input.child_folders,
        );
        let now: Vec<(String, usize)> = spellings_of_a_folder_in(
            input.after,
            &folder.from,
            &crate_chains,
            input.source_root,
            input.child_folders,
        );
        if was.is_empty() || now.is_empty() {
            continue;
        }
        let keys: Vec<String> = now.iter().map(|(key, _count)| return key.clone()).collect();
        answer.push(format!(
            "'{}' writes the folder '{}' two ways: this move rewrote its path and left {} standing, where the folder's files stand at {} after this move; a file that names one folder as two paths is refused, so nothing of this move is written.",
            input.path,
            folder.from,
            keys.join(", "),
            folder.to.join(", "),
        ));
    }
    let level: String = if input.source_root.is_empty() {
        String::new()
    } else {
        format!("{}/", input.source_root)
    };
    for rewrite in input.rewrites {
        if !rewrite.from.starts_with("src/") {
            continue;
        }
        if count_occurrences(input.before, &rewrite.from)
            <= count_occurrences(input.after, &rewrite.from)
        {
            continue;
        }
        let rest: String = rewrite.from["src/".len()..].to_string();
        let without_the_level: String = match rest.strip_prefix(&level) {
            Some(rest_without) => rest_without.to_string(),
            None => rest.clone(),
        };
        let candidates: [String; 4] = [
            format!("src/{without_the_level}"),
            without_the_level.clone(),
            format!("src/{level}{rest}"),
            format!("{level}{rest}"),
        ];
        let mut unique: Vec<String> = Vec::new();
        for spelling in candidates {
            if !unique.contains(&spelling) {
                unique.push(spelling);
            }
        }
        let others: Vec<String> = unique
            .into_iter()
            .filter(|spelling| {
                if spelling == &rewrite.from {
                    return false;
                }
                return contains_whole_occurrence(
                    input.after,
                    spelling,
                    BeforeRule::FolderSpelling,
                    AfterRule::WholeRewrite,
                );
            })
            .collect();
        if others.is_empty() {
            continue;
        }
        let quoted: Vec<String> = others
            .iter()
            .map(|spelling| return format!("'{spelling}'"))
            .collect();
        answer.push(format!(
            "'{}' writes one moved path two ways: this move rewrote '{}' and left {} standing, which name the same file; a file left naming one path two ways is refused, so nothing of this move is written.",
            input.path,
            rewrite.from,
            quoted.join(", "),
        ));
    }
    return answer;
}

/// One text whose `use` items keep the name a renamed module was written under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// useNamesKept({ text, folder, placements });
/// ```
pub fn use_names_kept(
    text: &str,
    folder: &str,
    placements: &[FilePlacement],
) -> String {
    let mut next: String = text.to_string();
    for placement in placements {
        if placement.module == placement.target_module || placement.source.ends_with("/mod.rs") {
            continue;
        }
        for named in [
            format!("{folder}::{}", placement.module),
            format!("super::{}", placement.module),
        ] {
            next = replace_use_item_suffix(&next, &named, &placement.module);
        }
    }
    return next;
}

/// What:
///  `replace_use_item_suffix` adds an `as <module>` alias before the semicolon of one use path.
/// Why:
///  a renamed module keeps its old name usable through that alias.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(named, `${named} as ${module}`);
/// ```
fn replace_use_item_suffix(
    text: &str,
    named: &str,
    module: &str,
) -> String {
    let bytes: &[u8] = text.as_bytes();
    let needle: &[u8] = named.as_bytes();
    let mut out: String = String::new();
    let mut copy_from: usize = 0;
    let mut at: usize = 0;
    while at + needle.len() <= bytes.len() {
        if &bytes[at..at + needle.len()] != needle {
            at += 1;
            continue;
        }
        let before_blocked: bool =
            at > 0 && crate::crate_loop_source_characters::is_name_code(u32::from(bytes[at - 1]));
        if before_blocked {
            at += 1;
            continue;
        }
        let after: usize = at + needle.len();
        let spaces_end: usize = crate::source_move_path_lexing::after_js_spaces(text, after);
        if text.as_bytes().get(spaces_end) != Some(&b';') {
            at += 1;
            continue;
        }
        out.push_str(&text[copy_from..at]);
        out.push_str(named);
        out.push_str(" as ");
        out.push_str(module);
        out.push_str(&text[after..spaces_end + 1]);
        at = spaces_end + 1;
        copy_from = at;
    }
    out.push_str(&text[copy_from..]);
    return out;
}

/// One text with one old path replaced by the path it stands for,
/// only where the old path stands whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replaceWholePath({ text, from, to });
/// ```
pub fn replace_whole_path(
    text: &str,
    from: &str,
    to: &str,
) -> String {
    let last: Option<char> = from.chars().last();
    let ends_at_separator: bool = last.is_some_and(|character| {
        return ":/.\"'".contains(character);
    });
    let is_module_path: bool = from.ends_with("::") && !from.starts_with("crate::");
    let is_folder_path: bool = from.ends_with('/');
    let is_beside: bool = from.starts_with("super::") || from.starts_with("self::");
    let guard: BeforeRule = if is_module_path || is_beside {
        BeforeRule::Colon
    } else {
        BeforeRule::Name
    };
    let after: AfterRule = if ends_at_separator {
        AfterRule::None
    } else {
        AfterRule::Name
    };
    let rooted: String = if is_module_path {
        replace_all_literal(text, &format!("crate::{from}"), &format!("crate::{to}"))
    } else {
        text.to_string()
    };
    return replace_matches(&rooted, from, to, guard, after, is_folder_path);
}
