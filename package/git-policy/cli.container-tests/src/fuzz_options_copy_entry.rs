//! What:
//!  Recursive file,
//!  directory and verbatim-symlink copying for the fuzz build context.
//! Why:
//!  Node's `cp(..., { recursive: true, verbatimSymlinks: true })` keeps relative links readable inside the copied tree,
//!  and the fixture records the copied modes,
//!  contents and link targets.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { cp } from 'node:fs/promises';
//! await cp(from, to, { recursive: true, verbatimSymlinks: true });
//! ```

/// What:
///  `CopyProblem` is a typed copy failure:
///  `MissingSource` names a path that does not exist,
///  and `Io` carries another filesystem refusal with its message.
/// Why:
///  The TypeScript copy of a missing input throws a Node `ENOENT` error naming the missing path,
///  and callers need to distinguish that case from other failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CopyProblem =
///   | { kind: 'missing-source'; path: string }
///   | { kind: 'io'; path: string; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CopyProblem {
    /// A source path does not exist.
    MissingSource {
        /// The missing source path.
        path: std::path::PathBuf,
    },
    /// Another filesystem call reported an error.
    Io {
        /// The affected path.
        path: std::path::PathBuf,
        /// The operating system error text.
        message: String,
    },
}

/// What:
///  `impl CopyProblem` renders one failed fuzz input copy as the sentence the frontend prints:
///  `ENOENT: no such file or directory, lstat '<path>'` for a missing source,
///  and `<message>: '<path>'` for another filesystem refusal.
/// Why:
///  the captured TypeScript output spells a missing input with Node's own words,
///  so the frontend's printed sentence must match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// problem.kind === 'missing-source' ? `ENOENT: ...` : `${problem.message}: '${problem.path}'`;
/// ```
impl CopyProblem {
    /// What:
    ///  Render the failure sentence the frontend reports for a failed fuzz input copy.
    /// Why:
    ///  The captured TypeScript output spells a missing input as Node's `ENOENT: ... lstat '<path>'`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function message(problem: CopyProblem): string {
    ///   return problem.kind === 'missing-source'
    ///     ? `ENOENT: no such file or directory, lstat '${problem.path}'`
    ///     : `${problem.message}: '${problem.path}'`;
    /// }
    /// ```
    pub(crate) fn message(&self) -> String {
        // What: Match the missing-source and other-error kinds to their sentences.
        // Why:  Only the missing input wording is frozen by the fixture,
        //  and other errors still carry the failing path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (problem.kind === 'missing-source') return `ENOENT: no such file or directory, lstat '${path}'`;
        // return `${problem.message}: '${path}'`;
        // ```
        match self {
            CopyProblem::MissingSource {
                path,
            } => {
                return format!(
                    "ENOENT: no such file or directory, lstat '{}'",
                    crate::fuzz_options_paths::path_text(path)
                );
            }
            CopyProblem::Io {
                path,
                message,
            } => {
                return format!(
                    "{message}: '{}'",
                    crate::fuzz_options_paths::path_text(path)
                );
            }
        }
    }
}

/// What:
///  `problem_of` classifies one filesystem error for a path.
/// Why:
///  A missing path must become the captured Node error sentence,
///  while another error keeps its operating system text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function problemOf(error: unknown, path: string): CopyProblem {
///   return error?.code === 'ENOENT'
///     ? { kind: 'missing-source', path }
///     : { kind: 'io', path, message: String(error) };
/// }
/// ```
fn problem_of(
    error: &std::io::Error,
    path: &std::path::Path,
) -> CopyProblem {
    // What: Treat only `NotFound` as the missing-source case.
    // Why:  `ENOTDIR` and permission failures are different Node errors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.code === 'ENOENT') return { kind: 'missing-source', path };
    // return { kind: 'io', path, message: error.message };
    // ```
    if error.kind() == std::io::ErrorKind::NotFound {
        return CopyProblem::MissingSource {
            path: path.to_path_buf(),
        };
    }
    return CopyProblem::Io {
        path: path.to_path_buf(),
        message: error.to_string(),
    };
}

/// What:
///  `copy_tree` copies one file,
///  directory tree or symbolic link to a destination path.
/// Why:
///  The wrapper snapshot keeps a relative link verbatim,
///  while Node's plain `cp` for fuzz package inputs rewrites a link target to its resolved absolute source path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copyTree(from: string, to: string, verbatimSymlinks: boolean): Promise<void> {
///   const stats = await lstat(from);
///   if (stats.isSymbolicLink()) {
///     const target = await readlink(from);
///     await symlink(verbatimSymlinks ? target : resolve(dirname(from), target), to);
///   }
///   else if (stats.isDirectory()) { await mkdir(to, { recursive: true }); for (const name of await readdir(from)) await copyTree(join(from, name), join(to, name), verbatimSymlinks); }
///   else { await mkdir(dirname(to), { recursive: true }); await copyFile(from, to); await chmod(to, stats.mode); }
/// }
/// ```
pub(crate) fn copy_tree(
    source: &std::path::Path,
    destination: &std::path::Path,
    verbatim_symlinks: bool,
) -> Result<(), CopyProblem> {
    // What: `metadata` reads the source entry without following a top-level symlink.
    // Why:  A symlink is recreated with its own target instead of copying the file it points to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = await lstat(source);
    // ```
    let metadata = match std::fs::symlink_metadata(source) {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(problem_of(&error, source));
        }
    };
    if metadata.file_type().is_symlink() {
        // What: `target` is the link text as stored in the source tree.
        // Why:  A relative target stays relative inside the copied tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = await readlink(source);
        // ```
        let target = match std::fs::read_link(source) {
            Ok(target) => target,
            Err(error) => {
                return Err(problem_of(&error, source));
            }
        };
        if let Some(parent) = destination.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            return Err(problem_of(&error, parent));
        }
        // What: `link_target` is the stored target or its resolved absolute source path.
        // Why:  Node's plain `cp` rewrites a relative link to the absolute source target,
        //  while `verbatimSymlinks: true` keeps the text unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const linkTarget = verbatimSymlinks ? target : resolve(dirname(source), target);
        // ```
        let link_target: std::path::PathBuf = if verbatim_symlinks {
            target
        } else {
            let parent: &std::path::Path = match source.parent() {
                Some(parent) => parent,
                None => std::path::Path::new("."),
            };
            crate::fuzz_options_paths::resolve_lexically(parent, &target)
        };
        // What: Create the destination link with the chosen target text.
        // Why:  `symlink` stores the target path text as given.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await symlink(linkTarget, destination);
        // ```
        if let Err(error) = std::os::unix::fs::symlink(&link_target, destination) {
            return Err(problem_of(&error, destination));
        }
        return Ok(());
    }
    if metadata.is_dir() {
        // What: Make the destination folder before copying its children.
        // Why:  Children are written below it in the loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await mkdir(destination, { recursive: true });
        // ```
        if let Err(error) = std::fs::create_dir_all(destination) {
            return Err(problem_of(&error, destination));
        }
        // What: `entries` lists every child of the source folder.
        // Why:  Recursive copying visits each child under the matching destination name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = await readdir(source);
        // ```
        let entries = match std::fs::read_dir(source) {
            Ok(entries) => entries,
            Err(error) => {
                return Err(problem_of(&error, source));
            }
        };
        for entry in entries {
            // What: `child` is one directory entry of the source folder.
            // Why:  Its file name is appended to both source and destination paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const child = entries[i];
            // ```
            let child = match entry {
                Ok(child) => child,
                Err(error) => {
                    return Err(problem_of(&error, source));
                }
            };
            let child_source: std::path::PathBuf = source.join(child.file_name());
            let child_destination: std::path::PathBuf = destination.join(child.file_name());
            // What: Propagate a child copy failure with the `?` operator.
            // Why:  The first failing child stops this directory copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await copyTree(childSource, childDestination, verbatimSymlinks);
            // ```
            copy_tree(&child_source, &child_destination, verbatim_symlinks)?;
        }
        // What: Apply the source folder's permission bits after its children are written.
        // Why:  Node's recursive copy preserves the directory mode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await chmod(destination, metadata.mode & 0o7777);
        // ```
        if let Err(error) = std::fs::set_permissions(destination, metadata.permissions()) {
            return Err(problem_of(&error, destination));
        }
        return Ok(());
    }
    if let Some(parent) = destination.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        return Err(problem_of(&error, parent));
    }
    // What: Copy the file bytes and metadata to the destination.
    // Why:  The fixture records the copied contents and permission bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await copyFile(source, destination);
    // ```
    if let Err(error) = std::fs::copy(source, destination) {
        return Err(problem_of(&error, source));
    }
    // What: Apply the source mode after Rust's copy.
    // Why:  The copied file must keep the source permission bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await chmod(destination, metadata.mode & 0o7777);
    // ```
    if let Err(error) = std::fs::set_permissions(destination, metadata.permissions()) {
        return Err(problem_of(&error, destination));
    }
    return Ok(());
}
