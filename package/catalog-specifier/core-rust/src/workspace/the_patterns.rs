//! What:
//! The compiled `packages` patterns of `pnpm-workspace.yaml`,
//! with the globs of their fixed prefixes.
//! Why:
//! A source walk needs to know which directories a pattern can still reach.

/// Imports the glob compiler and matcher for the `packages` patterns.
/// `GlobBuilder` builds a pattern;
/// `GlobMatcher` tests a directory path against it.
/// Why:
/// pnpm selects workspace packages with glob patterns such as `package/*/*`,
/// and its grammar is the one `globset` already implements for this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GlobBuilder, type GlobMatcher } from 'globset';
/// ```
use globset::{
    GlobBuilder,
    GlobMatcher,
};

/// What:
/// One compiled `packages` pattern and whether it excludes the directories it matches.
/// Why:
/// pnpm applies patterns in order and a leading `!` removes a directory from the workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackagePattern = { exclude: boolean; matcher: GlobMatcher; prefixMatchers: GlobMatcher[]; opensBelow: boolean };
/// ```
#[derive(Debug)]
pub(super) struct PackagePattern {
    /// Whether a leading `!` marks this pattern as an exclusion.
    pub(super) exclude: bool,
    /// The compiled glob matched against a package directory.
    pub(super) matcher: GlobMatcher,
    /// The compiled globs of every prefix before a `**`,
    /// or of the whole pattern when it has no `**`.
    pub(super) prefix_matchers: Vec<GlobMatcher>,
    /// Whether a `**` makes this pattern reach every depth below its fixed prefix.
    pub(super) opens_below: bool,
}

/// What:
/// `fn normalized_pattern(pattern: &str) -> String` removes empty and `.` segments from a `packages` pattern.
/// Why:
/// pnpm treats `./packages/*` and `packages//*` as `packages/*`,
/// and globset needs the same directory spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalizedPattern = (pattern: string): string =>
///   pattern.split('/').filter((segment) => segment !== '' && segment !== '.').join('/');
/// ```
fn normalized_pattern(pattern: &str) -> String {
    let mut segments: Vec<&str> = Vec::new();
    for segment in pattern.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        segments.push(segment);
    }
    return segments.join("/");
}

/// What:
/// `fn compile_packages(patterns: &[String]) -> Result<Vec<PackagePattern>, String>` compiles the
/// `packages` patterns in document order.
/// Why:
/// A pattern that globset refuses is a workspace file this check cannot judge,
/// and compiling once lets every manifest test it cheaply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilePackages(patterns: string[]): PackagePattern[] {
///   return patterns.map((raw) => { const exclude = raw.startsWith('!'); const body = exclude ? raw.slice(1) : raw; return { exclude, matcher: new Glob(normalizedPattern(body), { literalSeparator: true }).compile(), prefixMatchers: [], opensBelow: false }; });
/// }
/// ```
pub(super) fn compile_packages(patterns: &[String]) -> Result<Vec<PackagePattern>, String> {
    let mut compiled: Vec<PackagePattern> = Vec::new();
    for raw in patterns {
        // What: `strip_prefix('!')` returns the pattern without one leading exclusion mark, or `None`.
        // Why:  pnpm uses a leading `!` to exclude directories from the workspace.
        let (exclude, body): (bool, &str) = match raw.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, raw.as_str()),
        };
        let normalized: String = normalized_pattern(body);
        // What: `GlobBuilder::new(..).literal_separator(true).build()` turns `*` into a non-separator wildcard
        //       and `**` into a wildcard across directory separators.
        // Why:  pnpm's `*` matches one path segment, which globset only does with `literal_separator`.
        let built = GlobBuilder::new(normalized.as_str())
            .literal_separator(true)
            .backslash_escape(false)
            .build();
        let glob = match built {
            Ok(glob) => glob,
            Err(error) => {
                return Err(format!(
                    "`packages` pattern {raw:?} is not a valid glob: {error}"
                ));
            }
        };
        // What: the pattern's segments up to the first `**`.
        // Why:  a directory whose parts do not match this beginning cannot be opened by the pattern.
        let segments: Vec<&str> = normalized
            .split('/')
            .filter(|segment| return !segment.is_empty())
            .collect();
        let first_wildcard: usize = segments
            .iter()
            .position(|segment| return *segment == "**")
            .unwrap_or(segments.len());
        let opens_below: bool = first_wildcard < segments.len();
        let mut prefix_matchers: Vec<GlobMatcher> = Vec::new();
        for length in 1..=first_wildcard {
            let prefix: String = segments[..length].join("/");
            let prefix_glob = GlobBuilder::new(prefix.as_str())
                .literal_separator(true)
                .backslash_escape(false)
                .build();
            let built_prefix = match prefix_glob {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "`packages` pattern {raw:?} is not a valid glob: {error}"
                    ));
                }
            };
            prefix_matchers.push(built_prefix.compile_matcher());
        }
        compiled.push(PackagePattern {
            exclude,
            matcher: glob.compile_matcher(),
            prefix_matchers,
            opens_below,
        });
    }
    return Ok(compiled);
}
