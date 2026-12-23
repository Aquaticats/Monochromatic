//! What:
//!  Node POSIX `path.join` and `path.relative` results for the mover's path helpers.
//! Why:
//!  The TypeScript path rules call `node:path`,
//!  and its lexical normalization differs from Rust's `Path::join` and `Path::strip_prefix` on `.`,
//!  `..`,
//!  empty parts and absolute roots.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dirname, join, relative } from 'node:path';
//! ```

/// Import the existing POSIX join helper the guest paths already use.
use crate::guest_script_host_paths::join_posix;

/// Join path parts with Node's POSIX `path.join` rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join('/repo/package/git-policy/cli', 'src', 'native');
/// ```
pub fn node_join(parts: &[&str]) -> String {
    // Each borrowed part copied into the owned slice join_posix takes.
    let owned: Vec<String> = parts
        .iter()
        .map(|part| return part.to_string())
        .collect();
    return join_posix(owned.as_slice());
}

/// Split one path into its normalized segments and whether it is absolute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.posix.normalize(value).split('/').filter(Boolean);
/// ```
fn normalized_parts(path: &str) -> (bool, Vec<String>) {
    // Whether the leading slash makes the path absolute.
    let absolute: bool = path.starts_with('/');
    // Segments kept after `.` and `..` are normalized.
    let mut segments: Vec<String> = Vec::new();
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            match segments.last() {
                Some(last) if last != ".." => {
                    segments.pop();
                }
                Some(_) => {
                    if !absolute {
                        segments.push(segment.to_string());
                    }
                }
                None => {
                    if !absolute {
                        segments.push(segment.to_string());
                    }
                }
            }
            continue;
        }
        segments.push(segment.to_string());
    }
    return (absolute, segments);
}

/// Compute Node's POSIX `path.relative` result between two paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative('/repo/package/git-policy/cli/src/a/uses', '/repo/package/git-policy/cli/src/b');
/// relative('native/parent', 'native/parent/child');
/// ```
pub fn node_relative(
    from: &str,
    to: &str,
) -> String {
    // The normalized from path and its absolute flag.
    let (from_absolute, from_parts) = normalized_parts(from);
    // The normalized destination path and its absolute flag.
    let (to_absolute, to_parts) = normalized_parts(to);
    // When one path is absolute and the other is not, Node resolves the
    // relative one against the process directory, which this pure helper
    // cannot know; the mover's own calls always share the same kind.
    if from_absolute != to_absolute {
        return to.to_string();
    }
    // How many leading segments the two paths share.
    let mut shared: usize = 0;
    while shared < from_parts.len()
        && shared < to_parts.len()
        && from_parts[shared] == to_parts[shared]
    {
        shared += 1;
    }
    // The parent steps needed to climb back from the from path.
    let mut result: Vec<String> = Vec::new();
    for _segment in &from_parts[shared..] {
        result.push("..".to_string());
    }
    // The remaining destination segments to descend.
    for segment in &to_parts[shared..] {
        result.push(segment.clone());
    }
    return result.join("/");
}
