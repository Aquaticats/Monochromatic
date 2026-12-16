//! What:
//!  The virtual view of the worktree that rules plan against:
//! the real files plus the outputs earlier rules planned.
//! Why:
//!  Downstream rules read upstream rules' new content (a catalog rule sees the Cargo.toml a key rule just changed),
//!  and every read is recorded,
//! so the run can later check that nothing it read changed before it publishes
//!  (snapshot revalidation) and so `explain` and `watch` know the exact inputs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class View { readText(rel: string): string | undefined; list(rel: string): [string, EntryKind][]; }
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `EntryKind`,
/// `RealState`,
/// `list_real`,
/// `read_real`,
/// `read_real_at_most`,
/// `sha256_hex` from `crate::real_fs`.
use crate::real_fs::{
    EntryKind,
    RealState,
    list_real,
    read_real,
    read_real_at_most,
    sha256_hex,
    too_large,
};
/// Imports `Change` from `crate::rule`.
use crate::rule::Change;
/// Imports `has_conflict_markers` from `crate::conflict_markers`.
use crate::conflict_markers::has_conflict_markers;
/// Imports `Observed`,
/// `Planned`,
/// `observed_of` from `crate::view_types`.
use crate::view_types::{
    Observed,
    Planned,
    observed_of,
};
/// Imports `BTreeMap`,
/// `BTreeSet` from `std::collections`.
///  `BTreeSet` is a sorted set of owned strings (TS:
/// `Set`,
/// iterated in order).
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `Path`,
/// `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The view:
/// root,
/// overlay,
/// and the record of what was read.
///  `BTreeMap` is a key-sorted map (TS:
/// `Map`,
/// but iteration is always sorted).
/// Why:
///  Sorted maps keep every walk and every report deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class View { root: string; overlay: Map<string, Planned>; files: Map<string, Observed>; dirs: Map<string, string>; }
/// ```
#[derive(Debug)]
pub struct View {
    /// The worktree root every relative path is resolved against.
    root: PathBuf,
    /// What earlier rules planned,
    /// by path;
    /// reads see it before the real files.
    overlay: BTreeMap<String, Planned>,
    /// The real state of each file path read so far,
    /// kept so revalidation can compare it with the disk later.
    files: BTreeMap<String, Observed>,
    /// A fingerprint of each directory listing read so far.
    dirs: BTreeMap<String, String>,
    /// Every read as (rule position,
    /// path),
    /// in order.
    accesses: Vec<(usize, String)>,
    /// Position of the rule being planned,
    /// recorded with each read.
    current_rule: usize,
    /// Files read whose text holds an unresolved Git conflict marker block.
    ///  `BTreeSet<String>` holds their repo-relative paths (TS:
    /// `Set<string>`).
    /// Why:
    ///  Watch leaves their generated copies untouched until the conflict is resolved.
    unsettled_sources: BTreeSet<String>,
}

/// What:
///   Everything a rule can do with the virtual worktree:
/// read,
/// list,
/// apply a planned change,
/// and report what was read.
/// Why:
///   Every read is recorded,
/// which is what revalidation,
/// ordering checks,
/// `explain` and `watch` are built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class View { readText(rel); readBytes(rel); modeOf(rel); list(rel); apply(change); changedPaths() }
/// ```
impl View {
    /// What:
    ///  Start a view over a worktree root with an empty overlay.
    /// Why:
    ///  Each run begins from the files as they are.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new View(root)
    /// ```
    pub fn new(root: &Path) -> View {
        return View {
            root: root.to_path_buf(),
            overlay: BTreeMap::new(),
            files: BTreeMap::new(),
            dirs: BTreeMap::new(),
            accesses: Vec::new(),
            current_rule: 0,
            unsettled_sources: BTreeSet::new(),
        };
    }

    /// What:
    ///  The worktree root this view reads.
    /// Why:
    ///  A rule that must touch the real disk outside the view (a test rule that races the engine) needs the root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// root(): string
    /// ```
    pub fn root(&self) -> &Path {
        return &self.root;
    }

    /// What:
    ///  Tell the view which rule (by position) reads next.
    /// Why:
    ///  Access records name the reading rule so the run can catch a rule reading a later rule's output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginRule(index: number): void
    /// ```
    pub fn begin_rule(
        &mut self,
        index: usize,
    ) {
        self.current_rule = index;
    }

    /// What:
    ///  Every (rule position,
    /// path) pair read so far,
    /// in order.
    /// Why:
    ///  `explain` names the rules that read a path,
    ///  and the run catches a rule that reads a later rule's output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// accesses(): [number, string][]
    /// ```
    pub fn accesses(&self) -> &[(usize, String)] {
        return &self.accesses;
    }

    /// What:
    ///  The overlay of planned paths,
    /// sorted by path.
    /// Why:
    ///  Drift detection compares each planned file with the real one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// overlay(): Map<string, Planned>
    /// ```
    pub fn overlay(&self) -> &BTreeMap<String, Planned> {
        return &self.overlay;
    }

    /// What:
    ///  Record that the current rule applied a change,
    /// updating the overlay.
    /// Why:
    ///  Later rules read the planned content through `read_bytes`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// apply(change: Change): void
    /// ```
    pub fn apply(
        &mut self,
        change: &Change,
    ) -> Result<(), Diagnostic> {
        match change {
            Change::Write {
                path,
                content,
                mode,
            } => {
                self.overlay.insert(
                    path.clone(),
                    Planned::File {
                        content: content.clone(),
                        mode: *mode,
                    },
                );
            }
            Change::Remove {
                path,
            } => {
                self.overlay.insert(path.clone(), Planned::Removed);
            }
            Change::SetMode {
                path,
                mode,
            } => {
                if let Some(content) = self.read_bytes(path)? {
                    self.overlay.insert(
                        path.clone(),
                        Planned::File {
                            content,
                            mode: Some(*mode),
                        },
                    );
                }
            }
            Change::RemoveDirectory {
                ..
            } => {}
        }
        return Ok(());
    }

    /// What:
    ///  Read a file's bytes as the run will see them:
    /// planned content first,
    /// then the real file.
    ///  `Option<Vec<u8>>` is "bytes or nothing" (TS:
    /// `Uint8Array | undefined`).
    /// Why:
    ///  `None` means the path does not exist (or is planned for removal).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readBytes(rel: string): Uint8Array | undefined
    /// ```
    pub fn read_bytes(
        &mut self,
        rel: &str,
    ) -> Result<Option<Vec<u8>>, Diagnostic> {
        // `u64::MAX` is every size a filesystem reports, so this is the unbounded read.
        return self.read_bytes_at_most(rel, u64::MAX);
    }

    /// What:
    ///  Read a file's bytes as the run will see them,
    /// refusing a file larger than `max_bytes` by name.
    /// Why:
    ///  A rule that parses a whole file needs the read itself bounded,
    /// because a size check before a read still copies whatever the file grew to in between.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readBytesAtMost(rel: string, maxBytes: number): Uint8Array | undefined
    /// ```
    pub fn read_bytes_at_most(
        &mut self,
        rel: &str,
        max_bytes: u64,
    ) -> Result<Option<Vec<u8>>, Diagnostic> {
        self.accesses.push((self.current_rule, rel.to_string()));
        match self.overlay.get(rel) {
            Some(Planned::File {
                content,
                ..
            }) => {
                // A planned file is bounded by the same limit as a real one, so a rule cannot plan a file
                // the next rule refuses to read.
                if content.len() as u64 > max_bytes {
                    return Err(too_large(rel, content.len() as u64, max_bytes));
                }
                return Ok(Some(content.clone()));
            }
            Some(Planned::Removed) => return Ok(None),
            None => {}
        }
        match self.observe_file_at_most(rel, max_bytes)? {
            RealState::File {
                content,
                ..
            } => {
                if has_conflict_markers(&content) {
                    self.unsettled_sources.insert(rel.to_string());
                }
                return Ok(Some(content));
            }
            RealState::Absent => return Ok(None),
            RealState::Directory => {
                let message = format!("{rel} is a directory where a file was expected");
                return Err(Diagnostic::new("path-blocked", &message).with_path(rel));
            }
            RealState::Symlink | RealState::Other => {
                let message = format!(
                    "{rel} is a symbolic link or special file; it is never followed or read"
                );
                return Err(Diagnostic::new("symlink-rejected", &message).with_path(rel));
            }
        }
    }

    /// What:
    ///  Read a file as UTF-8 text.
    /// Why:
    ///  Every input except the mirror's is text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readText(rel: string): string | undefined
    /// ```
    pub fn read_text(
        &mut self,
        rel: &str,
    ) -> Result<Option<String>, Diagnostic> {
        // `u64::MAX` is every size a filesystem reports, so this is the unbounded read.
        return self.read_text_at_most(rel, u64::MAX);
    }

    /// What:
    ///  Read a file as UTF-8 text without reading more than `max_bytes` of it,
    /// refusing a larger file by name.
    /// Why:
    ///  A rule that parses a whole manifest needs the bound on the read,
    /// so the file's size is refused before its bytes are copied.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readTextAtMost(rel: string, maxBytes: number): string | undefined
    /// ```
    pub fn read_text_at_most(
        &mut self,
        rel: &str,
        max_bytes: u64,
    ) -> Result<Option<String>, Diagnostic> {
        match self.read_bytes_at_most(rel, max_bytes)? {
            None => return Ok(None),
            Some(bytes) => match String::from_utf8(bytes) {
                Ok(text) => return Ok(Some(text)),
                Err(_) => {
                    let message = format!("{rel} is not valid UTF-8 text");
                    return Err(Diagnostic::new("not-utf8", &message).with_path(rel));
                }
            },
        }
    }

    /// What:
    ///  The mode a path will have:
    /// the planned mode when set,
    /// else the real file's.
    /// Why:
    ///  Mode-only rules and copies need the current bits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// modeOf(rel: string): number | undefined
    /// ```
    pub fn mode_of(
        &mut self,
        rel: &str,
    ) -> Result<Option<u32>, Diagnostic> {
        self.accesses.push((self.current_rule, rel.to_string()));
        if let Some(Planned::File {
            mode: Some(mode),
            ..
        }) = self.overlay.get(rel)
        {
            return Ok(Some(*mode));
        }
        if let Some(Planned::Removed) = self.overlay.get(rel) {
            return Ok(None);
        }
        match self.observe_file(rel)? {
            RealState::File {
                mode,
                ..
            } => return Ok(Some(mode)),
            _ => return Ok(None),
        }
    }

    /// What:
    ///  Read the real state of a path and remember how it looked.
    /// Why:
    ///  The first observation of each path is what revalidation compares against;
    /// outputs' current state is observed through here too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// observeFile(rel: string): RealState
    /// ```
    pub fn observe_file(
        &mut self,
        rel: &str,
    ) -> Result<RealState, Diagnostic> {
        // `u64::MAX` is every size a filesystem reports, so this is the unbounded read.
        return self.observe_file_at_most(rel, u64::MAX);
    }

    /// What:
    ///  Read the real state of a path,
    /// refusing a file larger than `max_bytes` by name,
    /// and remember how it looked.
    /// Why:
    ///  Revalidation compares the first observation of each path,
    /// so a bounded read has to observe through the same record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// observeFileAtMost(rel: string, maxBytes: number): RealState
    /// ```
    pub fn observe_file_at_most(
        &mut self,
        rel: &str,
        max_bytes: u64,
    ) -> Result<RealState, Diagnostic> {
        let state = read_real_at_most(&self.root, rel, max_bytes)?;
        if !self.files.contains_key(rel) {
            self.files.insert(rel.to_string(), observed_of(&state));
        }
        return Ok(state);
    }

    /// What:
    ///  List a directory as the run will see it:
    /// real entries plus planned files,
    /// minus planned removals.
    /// Why:
    ///  Globs and mirrors walk through here,
    /// so planned outputs are visible and every listing is recorded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// list(rel: string): [string, EntryKind][]
    /// ```
    pub fn list(
        &mut self,
        rel: &str,
    ) -> Result<Vec<(String, EntryKind)>, Diagnostic> {
        self.accesses.push((self.current_rule, rel.to_string()));
        let real = list_real(&self.root, rel)?;
        let mut digest_input = String::new();
        let mut merged: BTreeMap<String, EntryKind> = BTreeMap::new();
        for (name, kind) in real {
            digest_input.push_str(&format!("{name}\0{kind:?}\n"));
            merged.insert(name, kind);
        }
        if !self.dirs.contains_key(rel) {
            self.dirs
                .insert(rel.to_string(), sha256_hex(digest_input.as_bytes()));
        }
        let prefix = if rel.is_empty() {
            String::new()
        } else {
            format!("{rel}/")
        };
        for (path, planned) in &self.overlay {
            let Some(rest) = path.strip_prefix(&prefix) else {
                continue;
            };
            let (name, deeper) = match rest.split_once('/') {
                Some((head, _)) => (head, true),
                None => (rest, false),
            };
            if deeper {
                if matches!(planned, Planned::File { .. }) {
                    merged.insert(name.to_string(), EntryKind::Directory);
                }
            } else if matches!(planned, Planned::Removed) {
                merged.remove(name);
            } else {
                merged.insert(name.to_string(), EntryKind::File);
            }
        }
        return Ok(merged.into_iter().collect());
    }

    /// What:
    ///  Re-observe every real path this run read and report the ones that changed.
    /// Why:
    ///  Snapshot revalidation:
    /// a plan built on files that changed since is discarded and redone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changedPaths(): string[]
    /// ```
    pub fn changed_paths(&self) -> Result<Vec<String>, Diagnostic> {
        let mut changed: Vec<String> = Vec::new();
        for (path, before) in &self.files {
            let now = observed_of(&read_real(&self.root, path)?);
            if &now != before {
                changed.push(path.clone());
            }
        }
        for (path, before) in &self.dirs {
            let real = list_real(&self.root, path)?;
            let mut digest_input = String::new();
            for (name, kind) in real {
                digest_input.push_str(&format!("{name}\0{kind:?}\n"));
            }
            if &sha256_hex(digest_input.as_bytes()) != before {
                changed.push(format!("{path}/"));
            }
        }
        return Ok(changed);
    }

    /// What:
    ///  The repo-relative paths of files this run read that hold unresolved Git conflict markers.
    /// Why:
    ///  `watch` reports them and waits instead of copying markers into generated files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unsettledSources(): string[] { return [...this.unsettledSources]; }
    /// ```
    pub fn unsettled_sources(&self) -> Vec<String> {
        return self.unsettled_sources.iter().cloned().collect();
    }

    /// What:
    ///  Every real path and directory the run read,
    /// for `watch` and `explain`.
    /// Why:
    ///  The watched set is exactly what the run depended on,
    /// absent paths included.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPaths(): { files: string[]; directories: string[] }
    /// ```
    pub fn read_paths(&self) -> (Vec<String>, Vec<String>) {
        return (
            self.files.keys().cloned().collect(),
            self.dirs.keys().cloned().collect(),
        );
    }
}
