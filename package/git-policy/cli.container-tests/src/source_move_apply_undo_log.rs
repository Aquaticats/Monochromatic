//! What:
//!  The undo log of a stopped source move and the disk writes it puts back.
//! Why:
//!  Every write the move makes is recorded in order so a stop after the first write puts exactly those paths back,
//!  removes created paths and folders,
//!  restores moved links and asks Git only about the index.
//!  Captured from `native-source-folder-move-undoing-a-stopped-move-the-undo-log.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const undo = undoLog(); undo.rename(...); await undo.undoAll(...);
//! ```

/// Import the Git answer and unstaging query.
use crate::source_move_apply_commit::{
    GitAnswer,
    unstage_paths,
};
/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the missing-path answer check.
use crate::source_move_apply_folders::is_missing_path_error;
/// Import the shared Git backend trait.
use crate::source_move_apply_git_command::GitBackend;
/// Import the narrow Git context.
use crate::source_move_apply_options::GitContext;
/// Import serialization for the captured undo answer shape.
use serde::Serialize;
/// Import filesystem helpers for restoring paths.
use std::fs;
/// Import Unix symlink creation.
use std::os::unix::fs::symlink;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `UndoStep` is one recorded disk change a stop reverses.
///  Its siblings are a step enum per change kind and a list of already reversed paths.
/// Why:
///  Each change kind has its own reversal and only some paths are reported as put back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoStep = { kind: 'rename' | 'write' | ...; ... };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoStep {
    /// A file or link the move renamed back to its old path.
    Rename {
        /// The path the file stood at before the move.
        from: String,
        /// The path the file stands at after the move.
        to: String,
    },
    /// A file whose text the move overwrote with the recorded before text.
    Write {
        /// The file's path under the crate root.
        path: String,
        /// The text the file held before the move wrote it.
        before: String,
    },
    /// A file the move created and a stop removes.
    WriteCreated {
        /// The created file's path under the crate root.
        path: String,
    },
    /// A link the move wrote under a new name and a stop recreates at its old name.
    Link {
        /// The link's path before the move.
        from: String,
        /// The link's path after the move.
        to: String,
        /// The folder spelling the link pointed at before the move.
        target: String,
    },
    /// A folder the move made and a stop removes when empty.
    FolderMade {
        /// The folder's path under the crate root.
        path: String,
    },
    /// A folder the move emptied and removed which a stop recreates.
    FolderRemoved {
        /// The folder's path under the crate root.
        path: String,
    },
    /// A `uses` link the move wrote where no link stood.
    LinkMade {
        /// The link's path under the crate root.
        path: String,
    },
    /// A `uses` link the move removed which a stop writes again with its old target.
    LinkRemoved {
        /// The link's path under the crate root.
        path: String,
        /// The target spelling the link held.
        target: String,
    },
}

/// What:
///  `UndoAnswer` is every path a stop put back and the Git index answer.
///  Its sibling a bare path list would lose what Git said about the index.
/// Why:
///  The refusal sentence prints both the restored path list and the index answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoAnswer = { paths: string[]; index: string | typeof NO_GIT_ANSWER };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UndoAnswer {
    /// The paths put back,
    /// in the order the stop put them back.
    pub paths: Vec<String>,
    /// What Git answered for the index.
    pub index: GitAnswer,
}

/// What:
///  `UndoLog` records every disk change in order and reverses the record.
///  Its sibling a set of touched paths would lose how each path changed.
/// Why:
///  Reversing in reverse order restores paths and folders with exact bytes and link targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// undoLog();
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UndoLog {
    /// The recorded steps in the order the move made them.
    steps: Vec<UndoStep>,
}

/// What:
///  `removed_or_gone` removes one file or link and treats an absent path as done.
/// Why:
///  A link restored by an earlier step may have removed the same old name already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await unlink(path); } catch (e) { if (!missing(e)) throw e; }
/// ```
fn removed_or_gone(path: &Path) -> Result<(), SourceMoveApplyError> {
    match fs::remove_file(path) {
        Ok(()) => return Ok(()),
        Err(error) => {
            if is_missing_path_error(&error) {
                return Ok(());
            }
            return Err(SourceMoveApplyError::from_io(error));
        }
    }
}

/// What:
///  `emptied_or_kept` removes a folder when empty and keeps it otherwise.
/// Why:
///  A stop that cannot remove a created folder because it still holds files goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await rmdir(path); } catch (e) { caughtValueText(e); }
/// ```
fn emptied_or_kept(path: &Path) {
    let result: Result<(), std::io::Error> = fs::remove_dir(path);
    if let Err(error) = result {
        let _text: String = error.to_string();
    }
}

/// What:
///  `make_parent` creates the parent folder of one path.
/// Why:
///  Restoring a file or link below a folder the move removed needs that folder first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(dirname(path), { recursive: true });
/// ```
fn make_parent(path: &Path) -> Result<(), SourceMoveApplyError> {
    match path.parent() {
        Some(parent) => {
            fs::create_dir_all(parent).map_err(SourceMoveApplyError::from_io)?;
            return Ok(());
        }
        None => return Ok(()),
    }
}

/// What:
///  `write_before` writes a file's recorded before text.
/// Why:
///  A stop puts back the exact text a move overwrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(crateRoot, path), before);
/// ```
fn write_before(
    crate_root: &Path,
    path: &str,
    before: &str,
) -> Result<(), SourceMoveApplyError> {
    return fs::write(crate_root.join(path), before).map_err(SourceMoveApplyError::from_io);
}

/// What:
///  `undo_step` reverses one recorded step and reports any path it put back.
///  Its sibling `undo_all` walks the recorded steps backwards and queries Git after.
/// Why:
///  Each kind of change has its own reversal and path reporting rule.
fn undo_step(
    step: &UndoStep,
    crate_root: &Path,
    paths: &mut Vec<String>,
) -> Result<(), SourceMoveApplyError> {
    match step {
        UndoStep::Write {
            path,
            before,
        } => {
            write_before(crate_root, path.as_str(), before.as_str())?;
            paths.push(path.clone());
            return Ok(());
        }
        UndoStep::WriteCreated {
            path,
        } => {
            removed_or_gone(crate_root.join(path.as_str()).as_path())?;
            paths.push(path.clone());
            return Ok(());
        }
        UndoStep::Rename {
            from,
            to,
        } => {
            // What: The rename back from the new path to the old path.
            // Why: A failed rename propagates and stops the reversal as the TypeScript does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await rename(join(crateRoot, to), join(crateRoot, from));
            // ```
            fs::rename(crate_root.join(to.as_str()), crate_root.join(from.as_str()))
                .map_err(SourceMoveApplyError::from_io)?;
            paths.push(from.clone());
            return Ok(());
        }
        UndoStep::Link {
            from,
            to,
            target,
        } => {
            removed_or_gone(crate_root.join(to.as_str()).as_path())?;
            let old_path: PathBuf = crate_root.join(from.as_str());
            removed_or_gone(old_path.as_path())?;
            make_parent(old_path.as_path())?;
            symlink(target.as_str(), old_path.as_path()).map_err(SourceMoveApplyError::from_io)?;
            paths.push(from.clone());
            return Ok(());
        }
        UndoStep::FolderMade {
            path,
        } => {
            emptied_or_kept(crate_root.join(path.as_str()).as_path());
            return Ok(());
        }
        UndoStep::LinkMade {
            path,
        } => {
            removed_or_gone(crate_root.join(path.as_str()).as_path())?;
            paths.push(path.clone());
            return Ok(());
        }
        UndoStep::LinkRemoved {
            path,
            target,
        } => {
            let link_path: PathBuf = crate_root.join(path.as_str());
            make_parent(link_path.as_path())?;
            symlink(target.as_str(), link_path.as_path()).map_err(SourceMoveApplyError::from_io)?;
            paths.push(path.clone());
            return Ok(());
        }
        UndoStep::FolderRemoved {
            path,
        } => {
            fs::create_dir_all(crate_root.join(path.as_str()))
                .map_err(SourceMoveApplyError::from_io)?;
            return Ok(());
        }
    }
}

/// What:
///  `impl UndoLog` records a move's writes and replays their undoing when a later step fails.
/// Why:
///  a move half applied would leave the tree in neither the old nor the new layout,
///  so every write is recorded before it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UndoLog { new() { ... } async undo() { ... } }
/// ```
impl UndoLog {
    /// What:
    ///  `new` starts an empty undo log.
    /// Why:
    ///  A move begins recording before its first write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// undoLog();
    /// ```
    pub fn new() -> Self {
        return Self {
            steps: Vec::new(),
        };
    }

    /// Record a rename from the old path to the new path.
    pub fn rename(
        &mut self,
        from: String,
        to: String,
    ) {
        self.steps.push(UndoStep::Rename {
            from,
            to,
        });
    }

    /// Record a text write and its before text when the path already stood.
    pub fn write(
        &mut self,
        path: String,
        before: Option<String>,
    ) {
        match before {
            Some(text) => self.steps.push(UndoStep::Write {
                path,
                before: text,
            }),
            None => self.steps.push(UndoStep::WriteCreated {
                path,
            }),
        }
    }

    /// Record a link moved under a new name.
    pub fn link(
        &mut self,
        from: String,
        to: String,
        target: String,
    ) {
        self.steps.push(UndoStep::Link {
            from,
            to,
            target,
        });
    }

    /// Record a folder the move made.
    pub fn folder_made(
        &mut self,
        path: String,
    ) {
        self.steps.push(UndoStep::FolderMade {
            path,
        });
    }

    /// Record a folder the move emptied and removed.
    pub fn folder_removed(
        &mut self,
        path: String,
    ) {
        self.steps.push(UndoStep::FolderRemoved {
            path,
        });
    }

    /// Record a `uses` link the move wrote.
    pub fn link_made(
        &mut self,
        path: String,
    ) {
        self.steps.push(UndoStep::LinkMade {
            path,
        });
    }

    /// Record a `uses` link the move removed with its target spelling.
    pub fn link_removed(
        &mut self,
        path: String,
        target: String,
    ) {
        self.steps.push(UndoStep::LinkRemoved {
            path,
            target,
        });
    }

    /// What:
    ///  `steps` borrows the recorded steps in move order.
    /// Why:
    ///  A fixture replays captured steps without touching files first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// steps;
    /// ```
    pub fn steps(&self) -> &[UndoStep] {
        return self.steps.as_slice();
    }

    /// What:
    ///  `undo_all` reverses every recorded step then unstages held paths through Git.
    ///  Its sibling reversing forward would move files before their target names exist.
    /// Why:
    ///  A stop restores the exact tree and asks Git only about the paths the commit held.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await undo.undoAll({ crateRoot, options, startCommit, written });
    /// ```
    pub fn undo_all(
        &self,
        crate_root: &Path,
        context: &GitContext,
        start_commit: &str,
        written: &[String],
        backend: &dyn GitBackend,
    ) -> Result<UndoAnswer, SourceMoveApplyError> {
        // What: Paths the reversal reports as put back.
        // Why: The refusal sentence names them in the order the reversal restored them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const paths: string[] = [];
        // ```
        let mut paths: Vec<String> = Vec::new();
        for step in self.steps.iter().rev() {
            undo_step(step, crate_root, &mut paths)?;
        }
        // What: The Git answer for the index after every disk path returned.
        // Why: Git is asked once at the end, only for written paths the commit held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // index: await unstagePaths({ options, startCommit, written })
        // ```
        let index: GitAnswer = unstage_paths(crate_root, context, start_commit, written, backend)?;
        return Ok(UndoAnswer {
            paths,
            index,
        });
    }
}
