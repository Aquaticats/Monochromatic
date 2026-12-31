//! What:
//!  Node's `path.posix.normalize` rule over text and over bytes.
//!  It collapses repeated `/`,
//!  drops `.` segments,
//!  folds `..` into the segment before it,
//!  keeps leading `..` of a relative path,
//!  and keeps one trailing slash when the input ended with one.
//! Why:
//!  Rust's paths keep `..` and drop a trailing slash that Node keeps,
//!  so a port that reproduces TypeScript path code needs this rule in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.normalize(path);
//! ```

/// What:
///  Whether one segment is the parent step `..`.
///  It compares the segment's bytes against the two dots and slash-free text.
/// Why:
///  The folding rule asks this question twice,
///  once for the segment visited and once for the segment it would remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isParent = (segment: string) => segment === '..';
/// ```
fn is_parent<Segment>(segment: &Segment) -> bool
where
    Segment: AsRef<[u8]> + ?Sized,
{
    // What: `segment.as_ref()` borrows the segment's bytes as `&[u8]`.
    // Why:  Comparing bytes answers for both `&str` and `&[u8]` segments with one rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(segment).equals(Buffer.from('..'));
    // ```
    return segment.as_ref() == b"..";
}

/// What:
///  The segments of one path that survive Node's normalization,
///  in their original order and still borrowed from the path.
///  `Segment` is `str` for text and `[u8]` for bytes.
/// Why:
///  One folding loop answers for text and bytes so `.` and `..` cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepSegments(segments: readonly string[], absolute: boolean): string[] {
///   const kept: string[] = [];
///   for (const segment of segments) {
///     if (segment === '' || segment === '.') continue;
///     if (segment === '..') {
///       if (kept.length > 0 && kept[kept.length - 1] !== '..') kept.pop();
///       else if (!absolute) kept.push('..');
///       continue;
///     }
///     kept.push(segment);
///   }
///   return kept;
/// }
/// ```
fn keep_segments<'a, Segment>(
    segments: impl Iterator<Item = &'a Segment>,
    absolute: bool,
) -> Vec<&'a Segment>
where
    Segment: AsRef<[u8]> + ?Sized,
{
    // What: `Vec<&'a Segment>` is a stack of borrowed segment references.
    // Why:  A parent step removes the last kept segment, so the kept segments need a stack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: string[] = [];
    // ```
    let mut kept: Vec<&'a Segment> = Vec::new();
    for segment in segments {
        // What: `segment.as_ref()` reads this segment's bytes.
        // Why:  Empty and `.` segments vanish in Node's rule for both segment kinds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (segment === '' || segment === '.') continue;
        // ```
        let bytes: &[u8] = segment.as_ref();
        if bytes.is_empty() || bytes == b"." {
            continue;
        }
        // What: `is_parent(segment)` asks whether this segment is `..`.
        // Why:  A parent step pops the previous kept segment or is kept at a relative path's start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (segment === '..') { ... continue; }
        // ```
        if is_parent(segment) {
            // What: `kept.last()` peeks at the last kept segment.
            // Why:  A parent step can remove only a segment that is not another parent step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const previous = kept.at(-1);
            // ```
            let can_pop: bool = match kept.last() {
                // What: `Some(last)` binds the borrowed last segment when the stack is not empty.
                // Why:  The previous segment decides whether this `..` removes it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // previous !== undefined && previous !== '..'
                // ```
                Some(last) => !is_parent(*last),
                // What: `None` means the stack is empty.
                // Why:  With nothing to pop, a relative path keeps this leading `..`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // false
                // ```
                None => false,
            };
            if can_pop {
                kept.pop();
            } else if !absolute {
                kept.push(segment);
            }
            continue;
        }
        // What: `kept.push(segment)` appends a normal segment.
        // Why:  Every other segment stays in the normalized path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // kept.push(segment);
        // ```
        kept.push(segment);
    }
    return kept;
}

/// What:
///  The two possible empty answers of normalization and the shape of a non-empty one.
///  `Root` is `/`,
///  `Dot` is `.`,
///  `DotSlash` is `./`,
///  and `Segments` holds the kept segments plus the two input facts.
/// Why:
///  The rule that chooses between `/`,
///  `.` and `./` is shared,
///  so text and byte answers choose the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NormalizedShape =
///   | { kind: 'root' }
///   | { kind: 'dot' }
///   | { kind: 'dot-slash' }
///   | { kind: 'segments'; absolute: boolean; trailingSeparator: boolean; segments: readonly string[] };
/// ```
enum NormalizedShape<'a, Segment: ?Sized> {
    /// What:
    /// The root itself,
    /// written `/`.
    /// Why:
    ///  An absolute path with no kept segment is the root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'root' }
    /// ```
    Root,
    /// What:
    /// The current folder,
    /// written `.`.
    /// Why:
    ///  A relative path with no kept segment is the current folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'dot' }
    /// ```
    Dot,
    /// What:
    /// The current folder with its trailing slash,
    /// written `./`.
    /// Why:
    ///  Node keeps the slash of a relative path that ended with one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'dot-slash' }
    /// ```
    DotSlash,
    /// What:
    /// A path with one or more kept segments.
    /// Why:
    ///  The caller writes these segments back with Node's leading and trailing slash.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'segments', ... }
    /// ```
    Segments {
        /// What:
        /// Whether the input began with `/`.
        /// Why:
        ///  The output needs the same leading separator.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// absolute: boolean;
        /// ```
        absolute: bool,
        /// What:
        /// Whether the input ended with `/`.
        /// Why:
        ///  The output needs the same trailing separator.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// trailingSeparator: boolean;
        /// ```
        trailing_separator: bool,
        /// What:
        /// The kept segments in input order.
        /// Why:
        ///  Joining them with `/` writes the normalized body.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// segments: readonly T[];
        /// ```
        segments: Vec<&'a Segment>,
    },
}

/// What:
///  Chooses which shape a normalized path has from its kept segments and two input facts.
/// Why:
///  Both text and byte normalization must pick `/`,
///  `.` and `./` under the same conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizedShape(segments, absolute, trailingSeparator) {
///   if (segments.length === 0) {
///     if (absolute) return { kind: 'root' };
///     return trailingSeparator ? { kind: 'dot-slash' } : { kind: 'dot' };
///   }
///   return { kind: 'segments', absolute, trailingSeparator, segments };
/// }
/// ```
fn normalized_shape<'a, Segment>(
    segments: Vec<&'a Segment>,
    absolute: bool,
    trailing_separator: bool,
) -> NormalizedShape<'a, Segment>
where
    Segment: AsRef<[u8]> + ?Sized,
{
    if segments.is_empty() {
        if absolute {
            return NormalizedShape::Root;
        }
        if trailing_separator {
            return NormalizedShape::DotSlash;
        }
        return NormalizedShape::Dot;
    }
    return NormalizedShape::Segments {
        absolute,
        trailing_separator,
        segments,
    };
}

/// What:
///  `normalize_bytes` folds one byte path as Node's `path.posix.normalize` folds a string.
///  A byte that is not `/`,
///  `.` or `..` stays in its segment untouched,
///  including a byte that is not valid UTF-8.
/// Why:
///  A caller may hold a path as bytes,
///  and Node's segment rule depends only on the separators and the two dot segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node refuses a Buffer with ERR_INVALID_ARG_TYPE,
/// // and for text it applies this same byte-by-byte segment rule.
/// posix.normalize(path);
/// ```
pub fn normalize_bytes(path: &[u8]) -> Vec<u8> {
    if path.is_empty() {
        // What: `b".".to_vec()` copies the one-byte dot into an owned `Vec<u8>`.
        // Why:  Node's normalize of an empty path is `.`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Buffer.from('.');
        // ```
        return b".".to_vec();
    }
    // What: `path[0] == b'/'` reads whether the first byte is a slash.
    // Why:  Node keeps a paths's leading slash in its answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absolute = path[0] === '/';
    // ```
    let absolute: bool = path[0] == b'/';
    // What: `path.last()` reads whether the last byte is a slash.
    // Why:  A trailing slash on the input is kept by Node's normalize.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trailingSeparator = path.at(-1) === '/';
    // ```
    let trailing_separator: bool = path[path.len() - 1] == b'/';
    // What: `keep_segments` folds this path's `/`-split byte segments.
    // Why:  The dot and parent rule is shared with the text form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments = keepSegments(path.split('/'), absolute);
    // ```
    let segments: Vec<&[u8]> = keep_segments(path.split(|byte| return *byte == b'/'), absolute);
    // What: `normalized_shape` picks `/`, `.` or `./` or the kept segments.
    // Why:  Both byte and text callers choose the same empty answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shape = normalizedShape(segments, absolute, trailingSeparator);
    // ```
    let shape: NormalizedShape<'_, [u8]> = normalized_shape(segments, absolute, trailing_separator);
    match shape {
        NormalizedShape::Root => {
            return b"/".to_vec();
        }
        NormalizedShape::Dot => {
            return b".".to_vec();
        }
        NormalizedShape::DotSlash => {
            return b"./".to_vec();
        }
        NormalizedShape::Segments {
            absolute: keep_leading_slash,
            trailing_separator: keep_trailing_slash,
            segments: kept_segments,
        } => {
            // What: `result` is the owned byte vector this function answers.
            // Why:  Each kept segment is appended with one slash between segments.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const result = Buffer.alloc(0);
            // ```
            let mut result: Vec<u8> = Vec::new();
            if keep_leading_slash {
                // What: `result.push(b'/')` writes the leading separator.
                // Why:  An absolute path's answer begins with `/`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result.push(47);
                // ```
                result.push(b'/');
            }
            for (index, segment) in kept_segments.iter().enumerate() {
                if index > 0 {
                    // What: `result.push(b'/')` separates two kept segments.
                    // Why:  Node writes one separator between segments.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // result.push(47);
                    // ```
                    result.push(b'/');
                }
                // What: `extend_from_slice` copies one segment's bytes.
                // Why:  Normalization keeps the segment's bytes exactly.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result.set(segment, result.length);
                // ```
                result.extend_from_slice(segment);
            }
            if keep_trailing_slash {
                // What: `result.push(b'/')` restores the input's trailing slash.
                // Why:  Node's normalize keeps one trailing slash.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result.push(47);
                // ```
                result.push(b'/');
            }
            return result;
        }
    }
}

/// What:
///  `normalize` folds one text path as Node's `path.posix.normalize` does.
///  It keeps one trailing slash,
///  answers `.` for an empty path and `/` for the root,
///  and keeps leading `..` of a relative path.
/// Why:
///  A caller reproducing `node:path` needs Node's exact text answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.normalize(path);
/// ```
pub fn normalize(path: &str) -> String {
    if path.is_empty() {
        // What: `String::from(".")` builds an owned string holding the dot.
        // Why:  Node's normalize of an empty path is `.`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '.';
        // ```
        return String::from(".");
    }
    // What: `path.starts_with('/')` tests whether this text begins with a slash.
    // Why:  Node keeps the leading slash of an absolute path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absolute = path.startsWith('/');
    // ```
    let absolute: bool = path.starts_with('/');
    // What: `path.ends_with('/')` tests whether this text ends with a slash.
    // Why:  Node keeps one trailing slash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trailingSeparator = path.endsWith('/');
    // ```
    let trailing_separator: bool = path.ends_with('/');
    // What: `keep_segments` folds this text's `/`-split segments.
    // Why:  The dot and parent rule is shared with the byte form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments = keepSegments(path.split('/'), absolute);
    // ```
    let segments: Vec<&str> = keep_segments(path.split('/'), absolute);
    // What: `normalized_shape` picks `/`, `.` or `./` or the kept segments.
    // Why:  An empty result becomes the same answer Node gives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shape = normalizedShape(segments, absolute, trailingSeparator);
    // ```
    let shape: NormalizedShape<'_, str> = normalized_shape(segments, absolute, trailing_separator);
    match shape {
        NormalizedShape::Root => {
            return String::from("/");
        }
        NormalizedShape::Dot => {
            return String::from(".");
        }
        NormalizedShape::DotSlash => {
            return String::from("./");
        }
        NormalizedShape::Segments {
            absolute: keep_leading_slash,
            trailing_separator: keep_trailing_slash,
            segments: kept_segments,
        } => {
            // What: `kept_segments.join("/")` joins the kept segments with one slash.
            // Why:  Node writes one separator between kept segments.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const body = segments.join('/');
            // ```
            let body: String = kept_segments.join("/");
            // What: `result` is the owned normalized text.
            // Why:  The leading and trailing slash are added around the joined body.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let result = '';
            // ```
            let mut result: String = String::new();
            if keep_leading_slash {
                // What: `result.push('/')` writes the leading slash.
                // Why:  An absolute path's answer starts with `/`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result += '/';
                // ```
                result.push('/');
            }
            // What: `result.push_str(body.as_str())` appends the joined segments.
            // Why:  Those segments are the path without its separators.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // result += body;
            // ```
            result.push_str(body.as_str());
            if keep_trailing_slash {
                // What: `result.push('/')` restores one trailing slash.
                // Why:  Node keeps a trailing slash the input had.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result += '/';
                // ```
                result.push('/');
            }
            return result;
        }
    }
}
