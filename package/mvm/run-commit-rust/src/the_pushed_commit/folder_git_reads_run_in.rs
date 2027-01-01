//! The folder a scan's Git reads run in:
//! the top of the checkout the scan was started in,
//! found from that folder itself and without asking Git.
//!
//! This file replaces `package/mvm/cli/src/folder-git-reads-run-in.ts`.
//! It reads no file itself:
//! the caller hands in the answer of whether one `.git` path exists.

/// The name that marks the folder a checkout starts at.
/// What:
///     This is today's `CHECKOUT_MARKER` value from
///     `package/mvm/cli/src/folder-git-reads-run-in.ts:41`.
///     Its siblings are the names of the other files a folder may hold,
///     none of which marks a checkout.
/// Why:
///     A checkout is found by walking up to the nearest folder holding
///     `.git`,
/// which is a folder in the main checkout and a file in a linked worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKOUT_MARKER = '.git';
/// ```
const CHECKOUT_MARKER: &str = ".git";

/// One path written with every `.` and `..` segment resolved.
/// What:
///     `fn resolve_path(folder: &str, current_folder: &str) -> String`
///     makes a relative folder stand under `current_folder`,
///     removes `.` segments and resolves `..` segments,
///     and answers a path starting at `/`.
///     Its siblings are the folder as given,
///     which may hold relative spelling,
/// and a `PathBuf`,
///     which would come from the platform's own path rules rather than Node's.
/// Why:
///     Today's program calls Node's `path.resolve` before walking up,
///     so one folder is compared with what it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvePath(folder: string, currentFolder: string): string {
///   return path.resolve(currentFolder, folder);
/// }
/// ```
fn resolve_path(
    folder: &str,
    current_folder: &str,
) -> String {
    // What: `folder.starts_with('/')` is true for an absolute folder.
    // Why:  an absolute folder ignores the current folder as Node's resolve does.
    let combined: String = if folder.starts_with('/') {
        // What: `.to_owned()` copies the borrowed folder into an owned `String`.
        // Why:  the combined text owns its path.
        folder.to_owned()
    } else {
        // What: `format!("{current_folder}/{folder}")` joins the two with a slash.
        // Why:  a relative folder stands under the current folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // path.join(currentFolder, folder)
        // ```
        format!("{current_folder}/{folder}")
    };
    // What: `Vec::new()` holds each path segment kept so far.
    // Why:  `..` pops the last kept segment and `.` adds none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments = [];
    // ```
    let mut segments: Vec<&str> = Vec::new();
    // What: `.split('/')` cuts the combined path at every slash.
    // Why:  each segment is resolved on its own.
    for segment in combined.split('/') {
        // What: `match segment` reads the two relative spellings or a named segment.
        // Why:  `.` and an empty segment add nothing, `..` steps back, any other stands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (segment === '' || segment === '.') continue;
        // if (segment === '..') { segments.pop(); continue; }
        // segments.push(segment);
        // ```
        match segment {
            // What: `"" | "."` names an empty segment or the current folder.
            // Why:  neither adds a folder to the path.
            "" | "." => {}
            // What: `".."` names the parent folder.
            // Why:  stepping back removes the last folder kept.
            ".." => {
                // What: `.pop()` removes the last kept segment, if any.
                // Why:  `..` at the root has nothing to remove.
                segments.pop();
            }
            // What: `other` is a named folder segment.
            // Why:  it joins the path as it stands.
            other => segments.push(other),
        }
    }
    // What: `segments.is_empty()` is true at the filesystem's root.
    // Why:  the resolved path of the root is `/` itself.
    if segments.is_empty() {
        // What: `return String::from("/")` answers the root path.
        // Why:  an empty resolved path is the root on POSIX.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '/';
        // ```
        return String::from("/");
    }
    // What: `format!("/{}", segments.join("/"))` writes the resolved path.
    // Why:  the walk above starts from its folder and goes up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return '/' + segments.join('/');
    // ```
    return format!("/{}", segments.join("/"));
}

/// The folder above one folder,
/// or the same folder at the root.
/// What:
///     `fn parent_folder_of(folder: &str) -> String` answers the folder
///     with its last segment removed,
/// and `/` for a top-level folder or the root.
///     Its sibling is `Path::parent`,
///     which would come from the platform's path rules instead of Node's.
/// Why:
///     The walk up stops when a folder's parent is itself,
///     which is how today's `foldersFrom` finds the filesystem's top.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // dirname(candidate)
/// ```
fn parent_folder_of(folder: &str) -> String {
    // What: `folder == "/"` is true at the root.
    // Why:  the root's parent is itself, so the walk ends there.
    if folder == "/" {
        // What: `return String::from("/")` answers the root itself.
        // Why:  the walk knows it reached the top.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (dirname(candidate) === candidate) return candidate;
        // ```
        return String::from("/");
    }
    // What: `folder.rfind('/')` is the place of the last slash.
    // Why:  the parent is the text before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = folder.lastIndexOf('/');
    // ```
    let cut: usize = match folder.rfind('/') {
        // What: `Some(index)` unwraps the last slash's place.
        // Why:  the parent ends there.
        Some(index) => index,
        // What: `None` is the arm for a folder with no slash.
        // Why:  the current folder is then the root.
        None => return String::from("/"),
    };
    // What: `cut == 0` means the slash is the leading one.
    // Why:  a top-level folder's parent is the root.
    if cut == 0 {
        // What: `return String::from("/")` answers the root.
        // Why:  one folder stands directly under it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '/';
        // ```
        return String::from("/");
    }
    // What: `folder[..cut]` borrows the path without its last segment.
    // Why:  it names the folder above.
    return folder[..cut].to_owned();
}

/// Every folder from the one given up to the filesystem's own top,
/// nearest first.
/// What:
///     `fn folders_from(start: &str) -> Vec<String>` answers the start folder,
///     its parent,
/// and so on until the root,
/// each once in that order.
///     Its sibling is the start folder alone,
///     which would not find a checkout above it.
/// Why:
///     The nearest folder holding `.git` is the top of the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldersFrom(start: string): readonly string[] { ... }
/// ```
fn folders_from(start: &str) -> Vec<String> {
    // What: `Vec::new()` is the list of folders found so far.
    // Why:  each folder is added as the walk moves up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = [];
    // ```
    let mut folders: Vec<String> = Vec::new();
    // What: `start.to_owned()` is the folder the walk stands at.
    // Why:  the walk moves up one folder per turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let candidate = start;
    // ```
    let mut candidate: String = start.to_owned();
    // What: `loop` walks up until the root is reached.
    // Why:  the root's parent is itself, so the walk ends after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { folders.push(candidate); if (dirname(candidate) === candidate) return folders; candidate = dirname(candidate); }
    // ```
    loop {
        // What: `.clone()` copies the candidate into the list.
        // Why:  the walk needs its own candidate for the next turn.
        let current: String = candidate.clone();
        folders.push(current);
        // What: `parent_folder_of(candidate.as_str())` reads the parent.
        // Why:  a parent equal to the candidate marks the root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(candidate);
        // ```
        let parent: String = parent_folder_of(candidate.as_str());
        // What: `parent == candidate` is true at the root.
        // Why:  nothing above the root is a checkout.
        if parent == candidate {
            // What: `return folders` answers the whole walk.
            // Why:  the caller reads the folders nearest first.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return folders;
            // ```
            return folders;
        }
        // What: `candidate = parent` moves the walk one folder up.
        // Why:  the next turn adds the parent.
        candidate = parent;
    }
}

/// The folder every Git read of a scan runs in:
/// the top of the checkout the given folder stands in,
/// or the folder itself where nothing above it marks a checkout.
/// What:
///     `fn folder_git_reads_run_in(folder, current_folder, marker_exists)` resolves
///     the folder against the current folder,
///     asks `marker_exists` about each folder's `.git` path from nearest to top,
///     and answers the nearest folder that answered true,
/// or the resolved folder itself.
///     Its sibling is asking Git for `--show-toplevel`,
///     which the repository's Git wrapper refuses from a package folder.
/// Why:
///     A scan started in a package folder must name the checkout top to its Git reads,
///     and a folder with no checkout must still reach Git for its own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function folderGitReadsRunIn({ folder }): Promise<string> { ... }
/// ```
pub fn folder_git_reads_run_in(
    folder: &str,
    current_folder: &str,
    marker_exists: &mut dyn FnMut(&str) -> Result<bool, String>,
) -> Result<String, String> {
    // What: `resolve_path(folder, current_folder)` resolves the caller's spelling.
    // Why:  each folder is compared with what it names before `.git` is probed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = resolve(folder);
    // ```
    let resolved: String = resolve_path(folder, current_folder);
    // What: `folders_from(resolved.as_str())` lists every folder up to the root.
    // Why:  the nearest folder holding `.git` is the checkout top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = foldersFrom(resolve(folder));
    // ```
    let folders: Vec<String> = folders_from(resolved.as_str());
    // What: `Vec::new()` holds the probe answer of each folder, in walk order.
    // Why:  a refused probe is kept so it can be returned after all probes are made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marked = await Promise.all(folders.map((candidate) => pathExists(join(candidate, '.git'))));
    // ```
    let mut marked: Vec<Result<bool, String>> = Vec::new();
    // What: `.iter()` walks each candidate folder nearest first.
    // Why:  today's program asks every folder in that order before choosing the nearest.
    for candidate in folders.iter() {
        // What: `format!("{candidate}/{CHECKOUT_MARKER}")` names the folder's `.git` path.
        // Why:  the caller checks that path, since this folder reads no file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // join(candidate, '.git')
        // ```
        let marker_path: String = if candidate == "/" {
            format!("/{CHECKOUT_MARKER}")
        } else {
            format!("{candidate}/{CHECKOUT_MARKER}")
        };
        // What: `marker_exists(marker_path.as_str())` asks the caller whether the path exists.
        // Why:  a probe that cannot decide answers an error, which is kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await pathExists(markerPath)
        // ```
        let answer: Result<bool, String> = marker_exists(marker_path.as_str());
        marked.push(answer);
    }
    // What: `0` is the place being read in the probe answers.
    // Why:  the first error or the first true decides the answer.
    let mut nearest: Option<usize> = None;
    // What: `.iter().enumerate()` gives each answer and its place.
    // Why:  the first true answer names the nearest checkout.
    for (index, answer) in marked.iter().enumerate() {
        // What: `match answer` reads a true, a false or an error.
        // Why:  an error is returned as the refusal.
        match answer {
            // What: `Err(message)` is a probe that could not decide.
            // Why:  today's program lets that error reach the caller.
            Err(message) => {
                // What: `.clone()` copies the message into the answer.
                // Why:  the error outlives the list of answers.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw error;
                // ```
                return Err(message.clone());
            }
            // What: `Ok(true)` is a folder that marks a checkout.
            // Why:  the first such folder is the nearest one.
            Ok(true) => {
                if nearest.is_none() {
                    nearest = Some(index);
                }
            }
            // What: `Ok(false)` is a folder with no checkout marker.
            // Why:  the walk goes on above it.
            Ok(false) => {}
        }
    }
    // What: `match nearest` reads whether a marked folder was found.
    // Why:  no marked folder answers the resolved folder itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nearest = marked.indexOf(true);
    // if (nearest === -1) return folders[0] ?? resolve(folder);
    // return folders[nearest] ?? resolve(folder);
    // ```
    return match nearest {
        // What: `Some(index)` unwraps the nearest marked folder's place.
        // Why:  that folder is the checkout top.
        Some(index) => match folders.get(index) {
            // What: `Some(folder)` unwraps the folder at that place.
            // Why:  the caller names it with `-C`.
            Some(found) => Ok(found.clone()),
            // What: `None` is the arm for a missing folder entry, which cannot happen with the same list.
            // Why:  the resolved folder stands as a safe answer.
            None => Ok(resolved),
        },
        // What: `None` is the arm for no marked folder.
        // Why:  the scan still asks Git in the folder it started in.
        None => Ok(resolved),
    };
}
