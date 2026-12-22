//! What:
//! The ignore rules of the workspace walk,
//! read from `.gitignore`,
//! `.ignore` and `.git/info/exclude` files that are regular files,
//! and matched with the `ignore` crate's own glob parser and matcher.
//! Why:
//! The `ignore` crate's walker opens every ignore file with a blocking open,
//! so a named pipe at `.gitignore` held the advisory scan before pnpm could run (issue 7178).
//! Reading each ignore file through a nonblocking open and refusing anything that is not a regular file keeps
//! ordinary nested and negated rules while turning an unreadable ignore file into a note.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scan/ignore-rules.ts
//! export class WorkspaceIgnore {
//!   constructor(root: string) { /* cache per-directory matchers */ }
//!   isIgnored(path: string, isDirectory: boolean): boolean { /* check .ignore, .gitignore, exclude from deepest up */ }
//!   notes(): string[] { /* unreadable ignore files */ }
//! }
//! ```

/// Imports the ignore crate's pattern builder and matcher.
use ignore::gitignore::{
    Gitignore,
    GitignoreBuilder,
};

/// Imports the options that pass `O_NONBLOCK` to an open.
use std::fs::OpenOptions;

/// Imports `Read` for `read_to_end`,
/// which fills the owned byte list.
use std::io::Read;

/// Imports `OpenOptionsExt`,
/// which adds `custom_flags` on Unix.
use std::os::unix::fs::OpenOptionsExt;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the HashMap that caches one matcher node per directory.
use std::collections::HashMap;

/// Imports the synchronization primitives:
/// `Arc` shares one node across the walk,
/// `RwLock` lets threads read the map at once and write a new node alone,
/// and `Mutex` is the sibling that allows one reader at a time.
use std::sync::{
    Arc,
    RwLock,
};

/// Imports the path formatter the report's notes use.
use super::relative_path_text;

/// What:
/// `const NOT_A_REGULAR_FILE: &str = ...` is the error text for a pipe,
/// socket or device standing where an ignore
/// file belongs.
/// Why:
/// The report's note names the file and why it could not be read,
/// and opening such a file for reading can wait forever or return no end.
const NOT_A_REGULAR_FILE: &str = "not a regular file (a pipe, a socket or a device)";

/// What:
/// `const UTF8_BOM: &[u8; 3] = ...` is the byte order mark the `ignore` crate strips from the first line of an ignore
/// file.
/// Why:
/// Keeping the same first-line trimming keeps BOM-prefixed `.gitignore` files working as before.
const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// What:
/// `const GIT_DIR_PREFIX: &[u8] = b"gitdir: ";` is the first line's prefix in a `.git` file that names its real
/// directory.
/// Why:
/// A linked worktree keeps its ignore exclude file in the common git directory the `.git` file points to.
const GIT_DIR_PREFIX: &[u8] = b"gitdir: ";

/// What:
/// `enum RegularFileRead` is the answer of reading an ignore file without blocking:
/// a missing file,
/// its bytes,
/// or the error that kept it unread.
/// Why:
/// Missing ignore files are ordinary and make no note,
/// while unreadable ones become notes in the report,
/// and both differ from a file whose read returned bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RegularFileRead = { kind: 'missing' } | { kind: 'bytes'; bytes: Buffer } | { kind: 'failed'; error: Error };
/// ```
enum RegularFileRead {
    /// The path has no file there.
    Missing,
    /// The regular file's bytes.
    Bytes(Vec<u8>),
    /// The error that kept the path from being read as a regular file.
    Failed(std::io::Error),
}

/// What:
/// `enum IgnoreKind` names the three ignore file levels checked for each walk entry.
/// Why:
/// `.ignore` overrides `.gitignore` at any depth,
/// and `.gitignore` overrides `.git/info/exclude`,
/// matching the precedence of the `ignore` crate the walker used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IgnoreKind = 'ignore' | 'gitignore' | 'exclude';
/// ```
#[derive(Clone, Copy)]
enum IgnoreKind {
    /// Rules from `.ignore` files.
    Ignore,
    /// Rules from `.gitignore` files.
    Gitignore,
    /// Rules from `.git/info/exclude` files.
    Exclude,
}

/// What:
/// `struct IgnoreNode` holds the matchers of one directory and a pointer to its parent directory's node.
/// Why:
/// A walk entry is matched against the ignored files of its parent directory and every ancestor,
/// so each node links to its parent and is built once for all entries below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IgnoreNode = { parent: IgnoreNode | undefined; ignore: Gitignore; gitignore: Gitignore; exclude: Gitignore; notes: string[] };
/// ```
struct IgnoreNode {
    /// The parent directory's node,
    /// or none above the top checked directory.
    parent: Option<Arc<IgnoreNode>>,
    /// The matcher for this directory's `.ignore` file.
    ignore_matcher: Gitignore,
    /// The matcher for this directory's `.gitignore` file.
    gitignore_matcher: Gitignore,
    /// The matcher for this directory's Git exclude file.
    exclude_matcher: Gitignore,
    /// Notes for ignore files in this directory that could not be read.
    notes: Vec<String>,
}

/// What:
/// `struct WorkspaceIgnore` caches the ignore nodes of one workspace walk.
/// Why:
/// Every walker thread asks the same few ancestor directories for each entry,
/// and the lock lets them share one read of each ignore file and one list of notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkspaceIgnore {
///   readonly walkRoot: string;
///   readonly top: string;
///   readonly nodes = new Map<string, IgnoreNode>();
/// }
/// ```
pub(crate) struct WorkspaceIgnore {
    /// The workspace root the report's paths are relative to.
    walk_root: PathBuf,
    /// The highest directory whose ignore files are checked.
    top: PathBuf,
    /// One built node per directory already visited.
    nodes: RwLock<HashMap<PathBuf, Arc<IgnoreNode>>>,
}

/// What:
/// `fn read_regular_file(path: &Path) -> RegularFileRead` reads a regular file without waiting on a named pipe or
/// reading a special file.
/// Why:
/// `O_NONBLOCK` makes an open of a named pipe return at once,
/// and checking the opened descriptor's own metadata before reading refuses a pipe,
/// socket or device,
/// while a symlink to a regular file is still read as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRegularFile(path: string): RegularFileRead {
///   const fd = openSync(path, O_RDONLY | O_NONBLOCK);
///   if (!fstatSync(fd).isFile()) throw new Error('not a regular file');
///   return { kind: 'bytes', bytes: readFileSync(fd) };
/// }
/// ```
fn read_regular_file(path: &Path) -> RegularFileRead {
    // What: `OpenOptions::new()` starts an empty open description; `.read(true)` opens it for reading and
    //       `.custom_flags(libc::O_NONBLOCK)` passes the nonblocking open flag.
    // Why: A named pipe open for reading without `O_NONBLOCK` waits for a writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { flags: constants.O_RDONLY | constants.O_NONBLOCK };
    // ```
    let mut options: OpenOptions = OpenOptions::new();
    options.read(true);
    options.custom_flags(libc::O_NONBLOCK);
    // What: `.open(path)` returns the open file or the system's error; a missing path is `Missing`, any other error is
    //       `Failed`.
    // Why: A missing `.gitignore` is ordinary, while a permission error is a note the report must show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let file: File;
    // try { file = openSync(path, flags); } catch (error) { return error.code === 'ENOENT' ? { kind: 'missing' } : { kind: 'failed', error }; }
    // ```
    let mut file = match options.open(path) {
        Ok(opened) => opened,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return RegularFileRead::Missing;
            }
            return RegularFileRead::Failed(error);
        }
    };
    // What: `.metadata()` describes the opened descriptor itself, and `!metadata.is_file()` refuses a directory, pipe,
    //       socket or device.
    // Why: Checking the opened descriptor and not the path closes the wait on a named pipe before any byte is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = fstatSync(file.fd);
    // if (!metadata.isFile()) return { kind: 'failed', error: new Error('not a regular file') };
    // ```
    let metadata = match file.metadata() {
        Ok(described) => described,
        Err(error) => return RegularFileRead::Failed(error),
    };
    if !metadata.is_file() {
        let not_a_file: std::io::Error =
            std::io::Error::new(std::io::ErrorKind::InvalidInput, NOT_A_REGULAR_FILE);
        return RegularFileRead::Failed(not_a_file);
    }
    // What: `Vec::new()` starts an empty growable byte list, and `.read_to_end(&mut bytes)` fills it from the regular
    //       file.
    // Why: A regular file's end bounds this read, unlike a device or pipe that never ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.alloc(metadata.size);
    // readSync(file.fd, bytes);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    match file.read_to_end(&mut bytes) {
        Ok(_) => return RegularFileRead::Bytes(bytes),
        Err(error) => return RegularFileRead::Failed(error),
    }
}

/// What:
/// `fn first_line(bytes: &[u8]) -> &[u8]` returns the bytes before the first newline,
/// without a trailing carriage
/// return.
/// Why:
/// A `.git` file and a `commondir` file hold one text line per pointer,
/// and the ignore crate reads only that line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstLine = (bytes: Buffer): Buffer => bytes.toString('utf8').split(/\r?\n/, 1)[0];
/// ```
fn first_line(bytes: &[u8]) -> &[u8] {
    // What: `bytes.iter().position(...)` finds the first newline byte, and `.unwrap_or(bytes.len())` uses the end of
    //       the buffer when no newline stands there.
    // Why: Both pointer files may end with or without a newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = bytes.indexOf(0x0a) === -1 ? bytes.length : bytes.indexOf(0x0a);
    // ```
    let end: usize = bytes
        .iter()
        .position(|byte| return *byte == b'\n')
        .unwrap_or(bytes.len());
    // What: `&bytes[..end]` borrows the line without its newline.
    // Why: Only the text before the line ending is the pointer value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let line = bytes.subarray(0, end);
    // ```
    let mut line: &[u8] = &bytes[..end];
    if line.last() == Some(&b'\r') {
        line = &line[..line.len() - 1];
    }
    // What: the tail expression returns the borrowed line.
    // Why: The caller reads it as text or compares it with the prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return line;
    // ```
    return line;
}

/// What:
/// `fn pattern_matcher(directory: &Path, source: &Path, bytes: &[u8]) -> Gitignore` builds a matcher rooted at
/// `directory` from the ignore file's bytes.
/// Why:
/// The `ignore` crate's parser and matcher are its public API,
/// so feeding them the safely read bytes keeps the exact glob semantics without its blocking file reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function patternMatcher(directory: string, source: string, bytes: Buffer): Gitignore {
///   const builder = new GitignoreBuilder(directory);
///   for (const [index, line] of splitLines(bytes).entries()) builder.addLine(source, index === 0 ? stripBom(line) : line);
///   return builder.build();
/// }
/// ```
fn pattern_matcher(
    directory: &Path,
    source: &Path,
    bytes: &[u8],
) -> Gitignore {
    // What: `GitignoreBuilder::new(directory)` starts a matcher whose patterns are relative to `directory`.
    // Why: A nested `.gitignore` anchors its rules at its own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builder = new GitignoreBuilder(directory);
    // ```
    let mut builder: GitignoreBuilder = GitignoreBuilder::new(directory);
    // What: `.split(|byte| *byte == b'\n')` walks the file one line at a time without copying the whole file.
    // Why: The `ignore` crate parses one line per call, and invalid UTF-8 skips only that line as its reader did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, raw] of bytes.toString('utf8').split('\n').entries()) { ... }
    // ```
    for (index, raw) in bytes.split(|byte| return *byte == b'\n').enumerate() {
        // What: `line` borrows this line, and the first line drops a leading UTF-8 byte order mark.
        // Why: `ignore` strips the BOM from the first line and leaves later lines unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let line = raw;
        // if (index === 0 && startsWith(line, BOM)) line = line.subarray(BOM.length);
        // ```
        let mut line: &[u8] = raw;
        if index == 0
            && let Some(without_bom) = line.strip_prefix(&UTF8_BOM)
        {
            line = without_bom;
        }
        if line.last() == Some(&b'\r') {
            line = &line[..line.len() - 1];
        }
        // What: `std::str::from_utf8(line)` borrows the line as text, and an invalid line is skipped.
        // Why: The `ignore` crate's line reader also skips an invalid UTF-8 line and keeps the rest of the file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let text: string;
        // try { text = line.toString('utf8'); } catch { continue; }
        // ```
        let text: &str = match std::str::from_utf8(line) {
            Ok(decoded) => decoded,
            Err(_) => continue,
        };
        // What: `.add_line(Some(source.to_path_buf()), text)` adds one pattern and names its source file; a pattern
        //       error is ignored so later valid patterns still apply.
        // Why: `ignore` reports partial parse errors while keeping the valid globs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { builder.addLine(source, text); } catch { /* keep the rest of the lines */ }
        // ```
        let _ = builder.add_line(Some(source.to_path_buf()), text);
    }
    // What: `.build()` returns the finished matcher, and an unlikely build error falls back to an empty matcher.
    // Why: A malformed ignore file must not make the advisory scan fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return builder.build(); } catch { return Gitignore.empty(); }
    // ```
    return match builder.build() {
        Ok(matcher) => matcher,
        Err(_) => Gitignore::empty(),
    };
}

/// What:
/// `fn exclude_file_of(directory: &Path) -> Option<PathBuf>` finds the `info/exclude` file Git reads for `directory`
/// when it stands inside a repository.
/// Why:
/// Git and the `ignore` crate honor the repository's local exclude file,
/// and the `.git` pointer or `commondir` files a linked worktree reads are themselves opened only as regular files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function excludeFileOf(directory: string): string | undefined {
///   const dotGit = join(directory, '.git');
///   const metadata = statSync(dotGit);
///   if (metadata.isDirectory()) return join(dotGit, 'info/exclude');
///   if (!metadata.isFile()) return undefined;
///   const line = firstLine(readRegularFile(dotGit));
///   const gitDir = resolve(directory, line.slice('gitdir: '.length));
///   const commonDir = resolveCommonDir(gitDir);
///   return join(commonDir, 'info/exclude');
/// }
/// ```
fn exclude_file_of(directory: &Path) -> Option<PathBuf> {
    // What: `directory.join(".git")` is the repository marker path, and `.metadata()` describes what stands there
    //       without opening it.
    // Why: A `.git` entry that is a pipe or socket is refused before any open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = statSync(join(directory, '.git'));
    // ```
    let dot_git: PathBuf = directory.join(".git");
    let metadata: std::fs::Metadata = std::fs::metadata(&dot_git).ok()?;
    if metadata.is_dir() {
        return Some(dot_git.join("info").join("exclude"));
    }
    if !metadata.is_file() {
        return None;
    }
    // What: `read_regular_file(&dot_git)` reads the pointer file without blocking, and only `Bytes` continues.
    // Why: A special file at `.git` is not a repository pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = readRegularFile(dotGit);
    // if (read.kind !== 'bytes') return undefined;
    // ```
    let pointer: Vec<u8> = match read_regular_file(&dot_git) {
        RegularFileRead::Bytes(bytes) => bytes,
        _ => return None,
    };
    // What: `first_line(&pointer)` takes the pointer line, and `.strip_prefix(GIT_DIR_PREFIX)` checks its prefix.
    // Why: Only a line beginning `gitdir: ` names the worktree's real git directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = firstLine(pointer);
    // if (!line.startsWith('gitdir: ')) return undefined;
    // ```
    let line: &[u8] = first_line(&pointer);
    // What: `?` returns `None` when the line does not begin with the gitdir pointer prefix.
    // Why: Any other text is not a worktree pointer.
    let rest: &[u8] = line.strip_prefix(GIT_DIR_PREFIX)?;
    let text: &str = std::str::from_utf8(rest).ok()?;
    // What: `PathBuf::from(text)` reads the git directory path, and a relative spelling joins `directory`.
    // Why: Git writes either an absolute path or one relative to the folder holding the `.git` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let gitDir = resolve(text);
    // if (!isAbsolute(text)) gitDir = join(directory, text);
    // ```
    let spelled_git_dir: PathBuf = PathBuf::from(text);
    let git_dir: PathBuf = if spelled_git_dir.is_absolute() {
        spelled_git_dir
    } else {
        directory.join(spelled_git_dir)
    };
    // What: `git_dir.join("commondir")` names the optional common directory file, read only when it is a regular file.
    // Why: A linked worktree stores its shared exclude file under the common directory that file names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commonRead = readRegularFile(join(gitDir, 'commondir'));
    // const commonDir = commonRead.kind === 'bytes' ? resolve(gitDir, firstLine(commonRead.bytes).toString()) : gitDir;
    // ```
    let common_file: PathBuf = git_dir.join("commondir");
    let common_dir: PathBuf = match read_regular_file(&common_file) {
        RegularFileRead::Bytes(bytes) => {
            let common_line: &[u8] = first_line(&bytes);
            match std::str::from_utf8(common_line) {
                Ok(spelled) => {
                    let spelled_common: PathBuf = PathBuf::from(spelled);
                    if spelled_common.is_absolute() {
                        spelled_common
                    } else {
                        git_dir.join(spelled_common)
                    }
                }
                Err(_) => git_dir,
            }
        }
        _ => git_dir,
    };
    // What: the tail expression returns the common directory's `info/exclude` path.
    // Why: That is the file Git and the `ignore` crate read for local exclude rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(commonDir, 'info/exclude');
    // ```
    return Some(common_dir.join("info").join("exclude"));
}

/// What:
/// `impl WorkspaceIgnore` holds the methods that build,
/// read and query the root's ignore chain.
/// Why:
/// One object owns the cache and the root path so the walker's filter and the notes returned after the walk agree.
impl WorkspaceIgnore {
    /// What:
    /// `pub(crate) fn new(root: &Path) -> WorkspaceIgnore` makes an empty cache for a walk rooted at `root`.
    /// Why:
    /// The root is the top workspace folder,
    /// and an absolute root also includes its ancestors' ignore files as the previous walk did.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newWorkspaceIgnore = (root: string): WorkspaceIgnore => ({ walkRoot: root, top: isAbsolute(root) ? '/' : root, nodes: new Map() });
    /// ```
    pub(crate) fn new(root: &Path) -> WorkspaceIgnore {
        // What: `root.to_path_buf()` owns the root path, and an absolute root's top is the filesystem root `/`.
        // Why: The previous walk read parent ignore files for an absolute workspace root too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const top = isAbsolute(root) ? '/' : root;
        // ```
        let top: PathBuf = if root.is_absolute() {
            PathBuf::from("/")
        } else {
            root.to_path_buf()
        };
        // What: the tail expression builds the cache with no nodes yet.
        // Why: Directories are read when the first entry needs them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { walkRoot: root, top, nodes: new Map() };
        // ```
        return WorkspaceIgnore {
            walk_root: root.to_path_buf(),
            top,
            nodes: RwLock::new(HashMap::new()),
        };
    }

    /// What:
    /// `pub(crate) fn warm_root(&self)` builds the root directory's ignore node before the walk starts.
    /// Why:
    /// A root `.gitignore` that cannot be read still becomes a note even when the tree holds no entries to ask for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// warmRoot() { this.nodeForDirectory(this.walkRoot); }
    /// ```
    pub(crate) fn warm_root(&self) {
        // What: `let _ = ...` discards the returned node because only the side effect of reading its files is wanted.
        // Why: The node is cached for the walk's first entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.nodeForDirectory(this.walkRoot);
        // ```
        let _ = self.node_for_directory(&self.walk_root);
    }

    /// What:
    /// `pub(crate) fn notes(&self) -> Vec<String>` collects every note the built nodes recorded.
    /// Why:
    /// The scan merges these into the report and sorts them with the walk's other notes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// notes(): string[] { return [...this.nodes.values()].flatMap(node => node.notes); }
    /// ```
    pub(crate) fn notes(&self) -> Vec<String> {
        // What: `.read()` takes a shared lock on the cache, and a poisoned lock's guard is still read.
        // Why: Every walker thread has finished before this call, and a panicked thread still leaves the best report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nodes = this.nodes;
        // ```
        let nodes = match self.nodes.read() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut notes: Vec<String> = Vec::new();
        for node in nodes.values() {
            notes.extend(node.notes.iter().cloned());
        }
        // What: the tail expression returns the collected notes.
        // Why: The caller owns the list it sorts and appends to the report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return notes;
        // ```
        return notes;
    }

    /// What:
    /// `pub(crate) fn is_ignored(&self, path: &Path, is_directory: bool) -> bool` says whether Git ignore rules skip
    /// this walk entry.
    /// Why:
    /// The walker's filter calls it for every entry before visiting it or descending into a directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isIgnored(path: string, isDirectory: boolean): boolean { /* check the chain for each ignore kind */ }
    /// ```
    pub(crate) fn is_ignored(
        &self,
        path: &Path,
        is_directory: bool,
    ) -> bool {
        // What: `path.parent()` gives the directory whose ignore files apply to `path`.
        // Why: A `.gitignore` inside a directory applies to entries below it, not to the directory itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(path);
        // if (parent === undefined) return false;
        // ```
        let Some(parent): Option<&Path> = path.parent() else {
            return false;
        };
        let Some(node): Option<Arc<IgnoreNode>> = self.node_for_directory(parent) else {
            return false;
        };
        // What: the loop checks `.ignore`, then `.gitignore`, then `.git/info/exclude`, in that precedence order.
        // Why: The `ignore` crate gives any `.ignore` rule precedence over every `.gitignore` rule regardless of depth.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const kind of ['ignore', 'gitignore', 'exclude']) { const decision = matchKind(node, path, isDirectory, kind); if (decision !== undefined) return decision; }
        // ```
        for kind in [
            IgnoreKind::Ignore,
            IgnoreKind::Gitignore,
            IgnoreKind::Exclude,
        ] {
            if let Some(ignored) = match_kind(&node, path, is_directory, kind) {
                return ignored;
            }
        }
        // What: the tail expression answers not ignored when no rule matched.
        // Why: The walker visits the entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }

    /// What:
    /// `fn node_for_directory(&self, directory: &Path) -> Option<Arc<IgnoreNode>>` returns the cached node for
    /// `directory`,
    /// building its missing ancestors from the top down first.
    /// Why:
    /// A walker thread visits entries in arbitrary order and may ask for a deep directory before its parent node exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nodeForDirectory(directory: string): IgnoreNode | undefined { /* find or build missing chain */ }
    /// ```
    fn node_for_directory(
        &self,
        directory: &Path,
    ) -> Option<Arc<IgnoreNode>> {
        if !directory.starts_with(&self.top) {
            return None;
        }
        // What: the read lock first looks for an already-built node for this exact directory.
        // Why: After the first few entries each directory's node is present, so the common path only reads the map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const existing = this.nodes.get(directory);
        // if (existing !== undefined) return existing;
        // ```
        {
            let nodes = match self.nodes.read() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            if let Some(found) = nodes.get(directory) {
                return Some(Arc::clone(found));
            }
        }
        // What: `missing` collects this directory and any missing ancestors down to the top or a cached node.
        // Why: Building them in reverse order makes each node link to the parent just built or found.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const missing: string[] = [];
        // let base: IgnoreNode | undefined = undefined;
        // ```
        let mut missing: Vec<PathBuf> = Vec::new();
        let mut base: Option<Arc<IgnoreNode>> = None;
        {
            let nodes = match self.nodes.read() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            let mut cursor: Option<PathBuf> = Some(directory.to_path_buf());
            while let Some(current) = cursor {
                if let Some(found) = nodes.get(&current) {
                    base = Some(Arc::clone(found));
                    break;
                }
                missing.push(current.clone());
                if current == self.top {
                    break;
                }
                cursor = match current.parent() {
                    Some(parent) if parent.starts_with(&self.top) => Some(parent.to_path_buf()),
                    _ => None,
                };
            }
        }
        // What: the loop builds the missing directories from the highest down, reusing a node another thread inserted
        //       for the same directory meanwhile.
        // Why: Two walker threads may ask for one directory at the same time, and both must use one cached node.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const missingDir of missing.reverse()) { base = this.insertOrReuse(missingDir, this.buildNode(missingDir, base)); }
        // ```
        let mut current_parent: Option<Arc<IgnoreNode>> = base;
        for missing_dir in missing.into_iter().rev() {
            let built: Arc<IgnoreNode> =
                Arc::new(self.build_node(&missing_dir, current_parent.as_ref()));
            let mut nodes = match self.nodes.write() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            let chosen: Arc<IgnoreNode> = match nodes.get(&missing_dir) {
                Some(existing) => Arc::clone(existing),
                None => {
                    nodes.insert(missing_dir, Arc::clone(&built));
                    Arc::clone(&built)
                }
            };
            drop(nodes);
            current_parent = Some(chosen);
        }
        // What: the tail expression returns the node of `directory` itself, or the base found when the list was empty.
        // Why: The caller only needs the directory's node and its parent chain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return currentParent;
        // ```
        return current_parent;
    }

    /// What:
    /// `fn build_node(&self, directory: &Path, parent: Option<&Arc<IgnoreNode>>) -> IgnoreNode` reads the ignore
    /// files in one directory and builds its shared node.
    /// Why:
    /// The three ignore file levels and their notes belong to one directory,
    /// and the parent pointer completes the chain for entries below it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// buildNode(directory: string, parent?: IgnoreNode): IgnoreNode {
    ///   const notes: string[] = [];
    ///   const ignore = this.matcherOf(directory, join(directory, '.ignore'), notes);
    ///   const gitignore = this.matcherOf(directory, join(directory, '.gitignore'), notes);
    ///   const exclude = excludeFileOf(directory) !== undefined ? this.matcherOf(directory, excludeFileOf(directory), notes) : Gitignore.empty();
    ///   return { parent, ignore, gitignore, exclude, notes };
    /// }
    /// ```
    fn build_node(
        &self,
        directory: &Path,
        parent: Option<&Arc<IgnoreNode>>,
    ) -> IgnoreNode {
        // What: `Vec::new()` starts the directory's note list, which the matcher builder appends to for an unreadable
        //       ignore file.
        // Why: The notes travel with the node so each unreadable file is reported once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const notes: string[] = [];
        // ```
        let mut notes: Vec<String> = Vec::new();
        let ignore_path: PathBuf = directory.join(".ignore");
        let gitignore_path: PathBuf = directory.join(".gitignore");
        // What: `matcher_of` reads each ignore file and appends a note when it exists but cannot be read as a regular
        //       file.
        // Why: Missing files stay silent, while a pipe or an unreadable file becomes a note in the same report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ignore = this.matcherOf(directory, ignorePath, notes);
        // const gitignore = this.matcherOf(directory, gitignorePath, notes);
        // ```
        let ignore_matcher: Gitignore = self.matcher_of(directory, &ignore_path, &mut notes);
        let gitignore_matcher: Gitignore = self.matcher_of(directory, &gitignore_path, &mut notes);
        let exclude_matcher: Gitignore = match exclude_file_of(directory) {
            Some(exclude_path) => self.matcher_of(directory, &exclude_path, &mut notes),
            None => Gitignore::empty(),
        };
        // What: the tail expression builds the node with its parent pointer, matchers and notes.
        // Why: The cache stores it so every entry below this directory shares the same matchers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { parent, ignore, gitignore, exclude, notes };
        // ```
        return IgnoreNode {
            parent: parent.cloned(),
            ignore_matcher,
            gitignore_matcher,
            exclude_matcher,
            notes,
        };
    }

    /// What:
    /// `fn matcher_of(&self, directory: &Path, file_path: &Path, notes: &mut Vec<String>) -> Gitignore` reads one
    /// ignore file safely and builds its matcher.
    /// Why:
    /// One place keeps the note's wording and the missing-file silence the same for all three ignore levels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// matcherOf(directory: string, filePath: string, notes: string[]): Gitignore {
    ///   const read = readRegularFile(filePath);
    ///   if (read.kind === 'missing') return Gitignore.empty();
    ///   if (read.kind === 'failed') { notes.push(`could not read ${relative(this.walkRoot, filePath)}: ${read.error.message}`); return Gitignore.empty(); }
    ///   return patternMatcher(directory, filePath, read.bytes);
    /// }
    /// ```
    fn matcher_of(
        &self,
        directory: &Path,
        file_path: &Path,
        notes: &mut Vec<String>,
    ) -> Gitignore {
        // What: `match read_regular_file(file_path)` gives missing, bytes or error.
        // Why: Each state maps to the report's rule and the previous walk's behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = readRegularFile(filePath);
        // ```
        return match read_regular_file(file_path) {
            RegularFileRead::Missing => Gitignore::empty(),
            RegularFileRead::Bytes(bytes) => pattern_matcher(directory, file_path, &bytes),
            RegularFileRead::Failed(error) => {
                let relative: String = relative_path_text(self.walk_root.as_path(), file_path);
                notes.push(format!("could not read {relative}: {error}"));
                Gitignore::empty()
            }
        };
    }
}

/// What:
/// `fn match_kind(node: &Arc<IgnoreNode>, path: &Path, is_directory: bool, kind: IgnoreKind) -> Option<bool>`
/// checks one ignore level from the deepest directory upward.
/// Why:
/// Within one level a deeper ignore file overrides a shallower one,
/// and the first match answers whether the entry is ignored or re-included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchKind(node: IgnoreNode, path: string, isDir: boolean, kind: IgnoreKind): boolean | undefined {
///   for (let current = node; current; current = current.parent) {
///     const m = matcherOf(current, kind).matched(path, isDir);
///     if (m.isIgnore()) return true;
///     if (m.isWhitelist()) return false;
///   }
///   return undefined;
/// }
/// ```
fn match_kind(
    node: &Arc<IgnoreNode>,
    path: &Path,
    is_directory: bool,
    kind: IgnoreKind,
) -> Option<bool> {
    // What: `cursor` walks from the entry's parent node to its parent and so on.
    // Why: The deepest `.gitignore` has the last word among equal-level files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cursor: IgnoreNode | undefined = node;
    // ```
    let mut cursor: Option<&Arc<IgnoreNode>> = Some(node);
    while let Some(current) = cursor {
        // What: `matcher` borrows the matcher of this directory for the chosen ignore level.
        // Why: `.gitignore`, `.ignore` and exclude are separate precedence levels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const matcher = kind === 'ignore' ? current.ignore : kind === 'gitignore' ? current.gitignore : current.exclude;
        // ```
        let matcher: &Gitignore = match kind {
            IgnoreKind::Ignore => &current.ignore_matcher,
            IgnoreKind::Gitignore => &current.gitignore_matcher,
            IgnoreKind::Exclude => &current.exclude_matcher,
        };
        // What: `.matched(path, is_directory)` checks this file's patterns against the entry.
        // Why: Its answer is `Ignore`, `Whitelist` or `None`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decision = matcher.matched(path, isDirectory);
        // ```
        let decision = matcher.matched(path, is_directory);
        if decision.is_ignore() {
            return Some(true);
        }
        if decision.is_whitelist() {
            return Some(false);
        }
        cursor = current.parent.as_ref();
    }
    // What: the tail expression answers no match at this level.
    // Why: The caller then checks the next lower-precedence ignore level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
