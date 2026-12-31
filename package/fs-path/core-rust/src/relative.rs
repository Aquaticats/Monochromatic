//! What:
//!  Node's `path.posix.relative` rule for two paths of the same kind.
//!  Both paths are folded first,
//!  their shared leading segments are dropped,
//!  and one `..` is emitted for each remaining segment of the starting path.
//! Why:
//!  Error sentences and source keys name paths relative to a folder,
//!  and Node's `relative` answers an empty text for equal paths rather than `.`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.relative('/a/b', '/a/b/c');
//! ```

/// What:
///  `normalize` folds both paths before their segments are compared.
/// Why:
///  A path with `..` or repeated slashes must compare equal to its normalized spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalize } from './normalize.ts';
/// ```
use crate::normalize::normalize;

/// What:
///  `relative` names `to` from `from` as Node's `path.posix.relative` does.
///  Both paths are folded first,
///  a shared leading run is removed,
///  and the answer is empty for equal paths.
///  Both paths must be absolute or both relative;
///  this function reads no process working directory.
/// Why:
///  Callers comparing crate-relative or absolute paths need one spelling of their relation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.relative('/a/b', '/a/c'); // '../c'
/// ```
pub fn relative(
    from: &str,
    to: &str,
) -> String {
    // What: `from_folded` is the starting path's normalized text, or empty when it was empty.
    // Why:  An empty path has no segments and Node's normalize would spell it `.`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromFolded = from === '' ? '' : normalize(from);
    // ```
    let from_folded: String = if from.is_empty() {
        // What: `String::new()` builds an empty owned string.
        // Why:  An empty path contributes no segment to compare.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // '';
        // ```
        String::new()
    } else {
        normalize(from)
    };
    // What: `to_folded` is the destination path's normalized text, or empty when it was empty.
    // Why:  Both sides are folded by the same rule before segments are compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toFolded = to === '' ? '' : normalize(to);
    // ```
    let to_folded: String = if to.is_empty() {
        // What: `String::new()` builds an empty owned string.
        // Why:  An empty destination contributes no segment to compare.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // '';
        // ```
        String::new()
    } else {
        normalize(to)
    };
    // What: `from_segments` is the starting path's non-empty slash-separated segments.
    // Why:  A leading slash yields one empty split piece that is not a path segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromSegments = fromFolded.split('/').filter((segment) => segment !== '');
    // ```
    let from_segments: Vec<&str> = from_folded
        .split('/')
        .filter(|segment| return !segment.is_empty())
        .collect();
    // What: `to_segments` is the destination path's non-empty slash-separated segments.
    // Why:  Comparing the two segment lists finds their shared leading run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toSegments = toFolded.split('/').filter((segment) => segment !== '');
    // ```
    let to_segments: Vec<&str> = to_folded
        .split('/')
        .filter(|segment| return !segment.is_empty())
        .collect();
    // What: `shared` counts the leading segments both paths hold in the same order.
    // Why:  Those segments need no parent step and no descent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let shared = 0;
    // ```
    let mut shared: usize = 0;
    while shared < from_segments.len()
        && shared < to_segments.len()
        && from_segments[shared] == to_segments[shared]
    {
        shared += 1;
    }
    // What: `parts` collects the `..` steps and then the destination's remaining segments.
    // Why:  Joining `parts` with `/` writes Node's relative answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: string[] = [];
    // ```
    let mut parts: Vec<String> = Vec::new();
    for _segment in &from_segments[shared..] {
        // What: `String::from("..")` allocates one owned parent segment.
        // Why:  Climbing from each remaining starting segment costs one `..`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts.push('..');
        // ```
        parts.push(String::from(".."));
    }
    for segment in &to_segments[shared..] {
        // What: `(*segment).to_owned()` copies one borrowed segment into an owned string.
        // Why:  The answer owns its text after the folded strings go away.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts.push(segment);
        // ```
        parts.push((*segment).to_owned());
    }
    // What: `parts.join("/")` writes the answer with one separator between parts.
    // Why:  An empty list joins to empty text, which is Node's answer for equal paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parts.join('/');
    // ```
    return parts.join("/");
}
