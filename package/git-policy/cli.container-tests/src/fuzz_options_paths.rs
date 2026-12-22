//! What:
//!  Path spelling helpers shared by the fuzz input discovery code:
//!  resolving a path against a base folder and rendering a path as text.
//! Why:
//!  The TypeScript port uses `path.resolve` and `String(path)`,
//!  so the same inputs must produce the same absolute and relative path text
//!  without consulting the process directory from a helper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { resolve } from 'node:path';
//! ```

/// What:
///  `Component` names the pieces of a path:
///  `RootDir`,
///  `Prefix`,
///  `CurDir`,
///  `ParentDir` and `Normal`.
///  A shallow copy of the standard library enum is avoided by importing it.
/// Why:
///  Resolving a path lexically walks its components and needs to tell `.` and `..`
///  from an ordinary folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Component = '..' | '.' | 'name' | '/';
/// ```
use std::path::Component;
/// What:
///  `Path` is a borrowed view of a filesystem path (siblings `PathBuf` and `OsStr`).
/// Why:
///  The helpers accept borrowed paths and do not take ownership of caller data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathLike = string;
/// ```
use std::path::Path;
/// What:
///  `PathBuf` is an owned growable filesystem path (siblings `Path` and `OsString`).
/// Why:
///  Resolved candidates are built and returned to callers that keep them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let candidate: string;
/// ```
use std::path::PathBuf;

/// What:
///  `resolve_lexically` joins a possibly relative path onto a base folder,
///  collapses `.` and `..` components,
///  and returns an absolute path when the base is absolute.
/// Why:
///  Node's `path.resolve` answers this way without touching the filesystem,
///  and the captured executable and symlink paths depend on that spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// function resolveLexically(base: string, value: string): string {
///   return resolve(base, value);
/// }
/// ```
pub(crate) fn resolve_lexically(
    base: &Path,
    value: &Path,
) -> PathBuf {
    // What: `combined` is the base joined with the value before component cleanup.
    // Why:  Walking it once removes both `.` and `..` without filesystem lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined = value.startsWith('/') ? value : join(base, value);
    // ```
    let combined: PathBuf = if value.is_absolute() {
        value.to_path_buf()
    } else {
        base.join(value)
    };
    // What: `resolved` collects the surviving components in order.
    // Why:  Popping the last ordinary component for `..` needs a list of pieces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved: string[] = [];
    // ```
    let mut resolved: Vec<Component<'_>> = Vec::<Component<'_>>::new();
    // What: `component` is one piece of the combined path.
    // Why:  Each kind of piece has its own normalization rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const component of combined.split('/')) { ... }
    // ```
    for component in combined.components() {
        // What: Match the path piece kinds and update `resolved`.
        // Why:  `..` removes a previous ordinary folder and `.` disappears.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (component === '.') continue;
        // if (component === '..' && resolved.length > 0 && resolved.at(-1) !== '/') resolved.pop();
        // else resolved.push(component);
        // ```
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                // What: `last` is the previous surviving component when there is one.
                // Why:  `..` only removes an ordinary folder, never a filesystem root.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const last = resolved.at(-1);
                // ```
                let last: Option<&Component<'_>> = resolved.last();
                // What: Compare the previous component with the root variants.
                // Why:  Both Unix and Windows roots stay in place against `..`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (last !== undefined && last !== '/' && last !== 'C:') resolved.pop();
                // ```
                if matches!(
                    last,
                    Some(Component::Normal(_))
                ) {
                    resolved.pop();
                } else if last.is_none() {
                    resolved.push(component);
                }
            }
            other => {
                resolved.push(other);
            }
        }
    }
    // What: `output` is an owned path rebuilt from the kept components.
    // Why:  The caller needs a path buffer it can own and compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = resolved.join('/') || '.';
    // ```
    let mut output: PathBuf = PathBuf::new();
    for component in resolved {
        output.push(component.as_os_str());
    }
    // What: An empty result means the current folder, spelled `.` by Node.
    // Why:  Returning an empty path would render as an empty string in messages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output === '' ? '.' : output;
    // ```
    if output.as_os_str().is_empty() {
        return PathBuf::from(".");
    }
    // What: The rebuilt path is returned as the function's own result.
    // Why:  Callers receive the normalized path as an owned value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return output;
}

/// What:
///  `path_text` renders a path as UTF-8 text with forward slashes.
/// Why:
///  Fixture messages and copied symlink targets use the same text on every Unix host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: string): string {
///   return path.split('\\').join('/');
/// }
/// ```
pub(crate) fn path_text(path: &Path) -> String {
    // What: `rendered` takes the lossy text of the path for diagnostic and fixture use.
    // Why:  Messages need a string even when a path holds bytes that are not UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rendered = path.toString();
    // ```
    let rendered: String = path.to_string_lossy().into_owned();
    // What: Replace any Windows separator with `/`.
    // Why:  The captured paths use forward slashes on Unix and stay stable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rendered.split('\\').join('/');
    // ```
    return rendered.replace('\\', "/");
}
