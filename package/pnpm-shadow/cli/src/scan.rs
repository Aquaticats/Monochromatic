//! What:
//! Finds the root of the pnpm workspace that contains the current directory and checks every manifest under it.
//! Why:
//! The shadow warns before each pnpm run,
//! so it needs the whole tree's findings in one pass,
//! and that pass is on the path of every pnpm call.
//! The rule itself lives in `monochromatic-catalog-specifier`;
//! this file only walks and reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scan.ts
//! export function findWorkspaceRoot(start: string): string | undefined { ... }
//! export function scanWorkspace(root: string): ScanReport { ... }
//! ```

/// Imports the walker that honors `.gitignore`,
/// its entry and error types,
/// and the answer a visitor gives after each entry.
use ignore::{
    DirEntry,
    Error as WalkError,
    ParallelVisitor,
    ParallelVisitorBuilder,
    WalkBuilder,
    WalkState,
};

/// Imports the rule:
/// one function for any manifest name,
/// one for a name alone,
/// one workspace catalog reader,
/// and the finding type.
use monochromatic_catalog_specifier::{
    Finding,
    WorkspaceCatalog,
    check_manifest,
    check_manifest_path,
};

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the lock that lets several walker threads add to one report
/// and the shared count that shares the ignore cache with the walk's filter.
use std::sync::{
    Arc,
    Mutex,
};

/// Declares the submodule that reads ignore files without blocking on a special file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkspaceIgnore } from './scan/ignore-rules';
/// ```
mod ignore_rules;

/// Imports the workspace ignore cache the walk's filter uses.
use self::ignore_rules::WorkspaceIgnore;

/// Imports the fixed values.
use crate::constants::{
    HOME_PLACEHOLDER,
    MANIFEST_NAMES,
    READ_MANIFEST_NAME,
    SKIPPED_DIRECTORIES,
    STORE_DIRECTORY_SETTING,
    WORKSPACE_MARKER,
};

/// What:
/// `pub struct ScanReport { ... }` is a record type with three fields,
/// all owned by the record:
/// a count
/// (`usize`,
/// the unsigned integer sized for counts and indexes;
/// siblings `u32`,
/// `u64`),
/// a list of findings
/// (`Vec<Finding>`,
/// a growable list;
/// siblings `&[Finding]`,
/// `[Finding; N]`) and a list of notes (`Vec<String>`,
/// owned text;
/// sibling `&str`).
/// Why:
/// The caller prints findings and notes alike,
/// and the count says how many `package.json` files were really read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type ScanReport = { manifestsChecked: number; findings: Finding[]; notes: string[] };
/// ```
pub struct ScanReport {
    /// How many `package.json` files were read and checked.
    pub manifests_checked: usize,
    /// Every finding,
    /// sorted by path;
    /// the findings of one file keep the rule's own order.
    pub findings: Vec<Finding>,
    /// Problems that kept a file from being checked at all (an unreadable file or directory),
    /// sorted.
    pub notes: Vec<String>,
}

/// What:
/// `pub fn find_workspace_root(start: &Path) -> Option<PathBuf>` walks from `start` up to the filesystem root and
/// returns the first directory that holds `pnpm-workspace.yaml`.
/// Why:
/// pnpm itself finds its workspace this way,
/// and the shadow checks the tree pnpm would use.
/// Only the file's presence is tested:
/// the YAML is never read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findWorkspaceRoot(start: string): string | undefined {
///   for (let dir = start; ; dir = dirname(dir)) { if (existsSync(join(dir, 'pnpm-workspace.yaml'))) return dir; if (dir === dirname(dir)) return undefined; }
/// }
/// ```
pub fn find_workspace_root(start: &Path) -> Option<PathBuf> {
    // `start.ancestors()` yields `start` first, then each parent up to the root.
    for directory in start.ancestors() {
        if directory.join(WORKSPACE_MARKER).is_file() {
            return Some(directory.to_path_buf());
        }
    }
    return None;
}

/// What:
/// `fn is_skipped_directory(entry: &DirEntry) -> bool` says whether the walk must not enter this entry.
/// Why:
/// `.git` and `node_modules` are never tracked sources;
/// skipping them by name keeps the walk fast even when a checkout has no `.gitignore` for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSkippedDirectory(entry: DirEntry): boolean { return entry.isDirectory() && SKIPPED.includes(entry.name); }
/// ```
fn is_skipped_directory(entry: &DirEntry) -> bool {
    let is_directory: bool = match entry.file_type() {
        Some(file_type) => file_type.is_dir(),
        None => false,
    };
    if !is_directory {
        return false;
    }
    let name = entry.file_name().to_string_lossy();
    for skipped in SKIPPED_DIRECTORIES {
        if name == skipped {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn relative_path_text(root: &Path, path: &Path) -> String` makes the path under `root` as text,
/// with `/` between segments.
/// Why:
/// The rule reports a path as text and reads the file name from its last segment;
/// a path relative to the workspace root is what a person recognizes in the message.
/// Unix only,
/// so `/` is already the separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relativePathText(root: string, path: string): string { return relative(root, path); }
/// ```
pub(crate) fn relative_path_text(
    root: &Path,
    path: &Path,
) -> String {
    // `strip_prefix` returns a `Result`; on `Err` (the path is not under the root) the full path is used.
    let relative: &Path = match path.strip_prefix(root) {
        Ok(stripped) => stripped,
        Err(_) => path,
    };
    return relative.to_string_lossy().to_string();
}

/// What:
/// `fn check_walk_result(root: &Path, result: Result<DirEntry, WalkError>) -> ScanReport` checks one walk result and
/// returns what it found as a small report of its own.
/// Why:
/// Each walker thread calls it without touching shared state,
/// so the lock is held only to merge the small result.
/// A file that cannot be read becomes a note,
/// never a failure:
/// the shadow's job is to advise,
/// and a scan problem must not stop pnpm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkWalkResult(root: string, result: DirEntry | Error): ScanReport
/// ```
fn check_walk_result(
    root: &Path,
    result: Result<DirEntry, WalkError>,
    workspace: Option<&WorkspaceCatalog>,
) -> ScanReport {
    let mut report: ScanReport = ScanReport {
        manifests_checked: 0,
        findings: Vec::new(),
        notes: Vec::new(),
    };
    let entry: DirEntry = match result {
        Ok(found) => found,
        Err(error) => {
            report
                .notes
                .push(format!("could not read part of the tree: {error}"));
            return report;
        }
    };
    let is_file: bool = match entry.file_type() {
        Some(file_type) => file_type.is_file(),
        None => false,
    };
    if !is_file {
        return report;
    }
    let name = entry.file_name().to_string_lossy().to_string();
    if !MANIFEST_NAMES.contains(&name.as_str()) {
        return report;
    }

    let relative: String = relative_path_text(root, entry.path());

    // Only `package.json` is read. The three other names are refused by name alone, and their bytes are never
    // opened (the rule's contract).
    if name != READ_MANIFEST_NAME {
        if let Some(finding) = check_manifest_path(&relative) {
            report.findings.push(finding);
        }
        return report;
    }
    match std::fs::read(entry.path()) {
        Ok(bytes) => {
            report.manifests_checked += 1;
            report
                .findings
                .extend(check_manifest(&relative, &bytes, workspace));
        }
        Err(error) => {
            report
                .notes
                .push(format!("could not read {relative}: {error}"));
        }
    }
    return report;
}

/// Orders two findings by the path of the manifest they belong to.
fn compare_by_path(
    left: &Finding,
    right: &Finding,
) -> std::cmp::Ordering {
    return left.path.cmp(&right.path);
}

/// Hands the parallel walker one visitor per walker thread,
/// each adding what it finds to one shared report.
struct ManifestCollector<'scan> {
    /// The workspace root the manifests are named relative to.
    root: &'scan Path,
    /// The report every visitor adds to.
    shared: &'scan Mutex<ScanReport>,
    /// The workspace's catalog and package patterns,
    /// when its file could be read.
    workspace: Option<&'scan WorkspaceCatalog>,
}

/// Lets the walker ask the collector for a visitor per walker thread.
impl<'scan> ParallelVisitorBuilder<'scan> for ManifestCollector<'scan> {
    /// One visitor for one walker thread.
    fn build(&mut self) -> Box<dyn ParallelVisitor + 'scan> {
        return Box::new(ManifestVisitor {
            root: self.root,
            shared: self.shared,
            workspace: self.workspace,
        });
    }
}

/// The visitor of one walker thread.
struct ManifestVisitor<'scan> {
    /// The workspace root the manifests are named relative to.
    root: &'scan Path,
    /// The report every visitor adds to.
    shared: &'scan Mutex<ScanReport>,
    /// The workspace's catalog and package patterns,
    /// when its file could be read.
    workspace: Option<&'scan WorkspaceCatalog>,
}

/// Lets the walker hand each entry its thread walks to this visitor.
impl ParallelVisitor for ManifestVisitor<'_> {
    /// Checks one walk result and adds what it found to the shared report.
    fn visit(
        &mut self,
        result: Result<DirEntry, WalkError>,
    ) -> WalkState {
        let partial: ScanReport = check_walk_result(self.root, result, self.workspace);
        // A poisoned lock means another thread panicked while holding it; the report is still the best
        // available, so the guard is taken from the error.
        let mut guard = match self.shared.lock() {
            Ok(held) => held,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.manifests_checked += partial.manifests_checked;
        guard.findings.extend(partial.findings);
        guard.notes.extend(partial.notes);
        return WalkState::Continue;
    }
}

/// What:
/// `pub fn scan_workspace(root: &Path) -> ScanReport` walks the tree under `root` and checks every manifest.
/// Why:
/// One pass returns everything the warning needs.
/// The walk is parallel because it is the whole cost of the scan:
/// measured on this repository (about 22,500 entries,
/// 257 manifests),
/// the serial walk took a median of 79 ms and the parallel walk a median of 10 ms,
/// alternating 30 rounds each (doc/handover/catalog-specifier-policy.md).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function scanWorkspace(root: string): ScanReport {
///   const report = { manifestsChecked: 0, findings: [], notes: [] };
///   await Promise.all(walk(root, { honorGitignore: true, skip: ['.git', 'node_modules'] }).map(entry => merge(report, checkEntry(entry))));
///   report.findings.sort(byPath); report.notes.sort();
///   return report;
/// }
/// ```
pub fn scan_workspace(root: &Path) -> ScanReport {
    // What:     `Mutex<ScanReport>` is a value only one thread may touch at a time (a TS value behind a lock; sibling:
    //           `RwLock`, which lets many readers in). Walker threads add to it by locking it for the short merge.
    // Why:      The walker calls the visitor from several threads, and they all append to one report.
    let shared: Mutex<ScanReport> = Mutex::new(ScanReport {
        manifests_checked: 0,
        findings: Vec::new(),
        notes: Vec::new(),
    });
    // What: reads the workspace file once for the whole walk and parses its catalogs and packages patterns.
    // Why:  every manifest is judged against the same workspace file, and a file that cannot be read is a note
    //       because the shadow warns and never blocks pnpm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let workspace; try { workspace = WorkspaceCatalog.fromYaml(readFileSync(join(root, 'pnpm-workspace.yaml'))); } catch (error) { notes.push(`could not read pnpm-workspace.yaml: ${error}`); }
    // ```
    let mut workspace_notes: Vec<String> = Vec::new();
    let workspace: Option<WorkspaceCatalog> = match std::fs::read(root.join(WORKSPACE_MARKER)) {
        Ok(bytes) => match WorkspaceCatalog::from_yaml(bytes.as_slice()) {
            Ok(parsed) => Some(parsed),
            Err(reason) => {
                workspace_notes.push(format!("could not read pnpm-workspace.yaml: {reason}"));
                None
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            workspace_notes.push(format!("could not read pnpm-workspace.yaml: {error}"));
            None
        }
    };

    // The builder starts at `root`. `hidden(false)` also visits dot-directories (a tracked `.config/package.json`
    // is still a manifest). The built-in ignore readers are turned off because they open an ignore file with a
    // blocking open; `WorkspaceIgnore` reads the same files through a nonblocking open and matches them with the
    // ignore crate's own parser and matcher (issue 7178). `git_global(false)` is kept off as before, so two people
    // see the same tree.
    let workspace_ignore: Arc<WorkspaceIgnore> = Arc::new(WorkspaceIgnore::new(root));
    workspace_ignore.warm_root();
    let mut builder: WalkBuilder = WalkBuilder::new(root);
    builder.hidden(false);
    builder.require_git(false);
    builder.git_global(false);
    builder.ignore(false);
    builder.git_ignore(false);
    builder.git_exclude(false);
    builder.parents(false);
    let filter_ignore: Arc<WorkspaceIgnore> = Arc::clone(&workspace_ignore);
    builder.filter_entry(move |entry: &DirEntry| -> bool {
        if entry.depth() == 0 {
            return true;
        }
        if is_skipped_directory(entry) {
            return false;
        }
        let is_directory: bool = match entry.file_type() {
            Some(file_type) => file_type.is_dir(),
            None => false,
        };
        return !filter_ignore.is_ignored(entry.path(), is_directory);
    });

    // The walker asks the collector for one visitor per walker thread. Each visitor borrows `root` and `shared`,
    // which outlive the call, so no `Arc` is needed.
    let mut collector: ManifestCollector<'_> = ManifestCollector {
        root,
        shared: &shared,
        workspace: workspace.as_ref(),
    };
    builder.build_parallel().visit(&mut collector);

    let mut report: ScanReport = match shared.into_inner() {
        Ok(inner) => inner,
        Err(poisoned) => poisoned.into_inner(),
    };
    report.notes.extend(workspace_ignore.notes());
    report.notes.extend(workspace_notes);
    // Threads finish in any order, so the report is sorted to be the same on every run. The sort is stable, so the
    // findings of one file keep the rule's own order.
    report.findings.sort_by(compare_by_path);
    report.notes.sort();
    return report;
}

/// What:
/// `pub(crate) fn store_dir_value(workspace_text: &str) -> Option<String>` reads the top-level
/// `storeDir:` value of a `pnpm-workspace.yaml` text.
/// Why:
/// The shadow supplies the canonical store directory to pnpm from this one setting,
/// so it reads no other YAML key and leaves a missing or commented-out setting alone.
/// Quoted scalars lose their matching quotes,
/// and an unquoted trailing comment is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storeDirValue(text: string): string | undefined {
///   const line = text.split(/\r?\n/).find((candidate) => candidate.startsWith('storeDir:'));
///   return line === undefined ? undefined : parseYamlScalar(line.slice('storeDir:'.length));
/// }
/// ```
pub(crate) fn store_dir_value(workspace_text: &str) -> Option<String> {
    for line in workspace_text.lines() {
        let Some(rest) = line.strip_prefix(STORE_DIRECTORY_SETTING) else {
            continue;
        };
        let raw: &str = rest.trim();
        // A leading hash starts a YAML comment unless the scalar opens with a quote.
        if raw.is_empty() || raw.starts_with('#') {
            return None;
        }
        let scalar: &str = if raw.starts_with('\"') || raw.starts_with('\'') {
            let quote: char = raw.chars().next().unwrap_or('\"');
            let quoted_rest: &str = &raw[1..];
            match quoted_rest.find(quote) {
                Some(end) => &quoted_rest[..end],
                None => raw,
            }
        } else if let Some(comment) = raw.find(" #") {
            raw[..comment].trim_end()
        } else {
            raw
        };
        return Some(scalar.to_string());
    }
    return None;
}

/// What:
/// `pub(crate) fn store_directory_from_setting(setting: &str, home: Option<&Path>) -> Option<PathBuf>`
/// turns the `storeDir` scalar into a path,
/// replacing `${HOME}` with the canonical home path.
/// Why:
/// pnpm computes relative workspace links from the store path as spelled;
/// canonicalizing the existing home folder keeps the path valid while the store itself does not yet exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storeDirectoryFromSetting(setting: string, home: string | undefined): string | undefined {
///   if (setting.startsWith('${HOME}')) return home === undefined ? undefined : join(home, setting.slice('${HOME}/'.length));
///   return setting.includes('${HOME}') ? (home === undefined ? undefined : setting.replaceAll('${HOME}', home)) : setting;
/// }
/// ```
pub(crate) fn store_directory_from_setting(
    setting: &str,
    home: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(rest) = setting.strip_prefix(HOME_PLACEHOLDER) {
        let resolved_home: &Path = home?;
        return Some(resolved_home.join(rest.trim_start_matches('/')));
    }
    if setting.contains(HOME_PLACEHOLDER) {
        let resolved_home: &Path = home?;
        let home_text: &str = resolved_home.to_str()?;
        return Some(PathBuf::from(setting.replace(HOME_PLACEHOLDER, home_text)));
    }
    return Some(PathBuf::from(setting));
}

/// What:
/// `fn canonical_home() -> Option<PathBuf>` reads the `HOME` variable and resolves symbolic links
/// in the existing folder,
/// keeping the first spelling when it cannot be resolved.
/// Why:
/// The workspace setting spells the home folder as `${HOME}`,
/// and pnpm needs the physical spelling
/// so every relative link it writes resolves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function canonicalHome(): string | undefined {
///   const home = process.env.HOME;
///   if (home === undefined) return undefined;
///   try { return realpathSync(home); } catch { return home; }
/// }
/// ```
fn canonical_home() -> Option<PathBuf> {
    let home: PathBuf = PathBuf::from(std::env::var_os("HOME")?);
    return Some(std::fs::canonicalize(&home).unwrap_or(home));
}

/// What:
/// `pub fn store_directory_of_workspace(start: &Path) -> Option<PathBuf>` finds the workspace holding
/// `start` and answers the canonical store directory its `storeDir` setting names.
/// Why:
/// Every pnpm command in a workspace runs with the same store-directory override so installs write
/// relative links against one canonical spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storeDirectoryOfWorkspace(start: string): string | undefined {
///   const root = findWorkspaceRoot(start);
///   if (root === undefined) return undefined;
///   const setting = storeDirValue(readFileSync(join(root, 'pnpm-workspace.yaml'), 'utf8'));
///   return setting === undefined ? undefined : storeDirectoryFromSetting(setting, canonicalHome());
/// }
/// ```
pub fn store_directory_of_workspace(start: &Path) -> Option<PathBuf> {
    let root: PathBuf = find_workspace_root(start)?;
    let text: String = std::fs::read_to_string(root.join(WORKSPACE_MARKER)).ok()?;
    let setting: String = store_dir_value(text.as_str())?;
    let home: Option<PathBuf> = if setting.contains(HOME_PLACEHOLDER) {
        canonical_home()
    } else {
        None
    };
    return store_directory_from_setting(setting.as_str(), home.as_deref());
}
