//! What:
//!  Disposable build-context directories for the Git wrapper's native checks.
//! Why:
//!  The TypeScript helper creates each check's context directly under the shared scratch directory
//!  and removes it when its scope ends.
//!  Each context owns only its uniquely named child,
//!  so overlapping runs and sibling logs survive one context's cleanup.
//!  Captured from `package/git-policy/cli/bin/native-container-scratch.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const context = await createNativeContext({ prefix });
//! await using context = ...; // removed on scope exit
//! ```

/// Import the repository root helper so the default scratch path is independent of the working directory.
///
/// What:
///     `repository_root` returns the checkout root above the sidecar crate.
/// Why:
///     the default scratch base lives under the wrapper package in this checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.join(import.meta.dirname, '..', 'node_modules', '.monochromatic')
/// ```
use crate::container_image_base_image_constants::repository_root;
/// Import directory creation and error types.
///
/// What:
///     `std::fs::create_dir_all` makes the shared scratch base when it is missing,
///     and `std::io::Result` carries the refusal when the base is unusable.
/// Why:
///     a base that is a regular file must fail the same way `mkdir` does in the TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(base, { recursive: true });
/// ```
use std::fs;
/// Import the input/output result type.
///
/// What:
///     `std::io::Result` wraps either a context or one operating-system error.
/// Why:
///     both base creation and temporary directory creation return the same error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<DisposableTempDir>
/// ```
use std::io;
/// Import borrowed and owned path types.
///
/// What:
///     `Path` borrows a directory path and `PathBuf` owns one.
/// Why:
///     callers pass a shared base by reference and receive an owned absolute scratch path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the temporary directory builder and owning guard.
///
/// What:
///     `tempfile::TempDir` owns one uniquely named directory and removes its tree when dropped;
///     `tempfile::Builder` makes its name from the requested prefix.
/// Why:
///     Rust has no `await using`;
///     an owned guard gives the same automatic cleanup on every exit path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = await mkdtempDisposable(join(base, prefix));
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// Repository-relative shared scratch directory of the Git wrapper checks.
///
/// What:
///     the path below the wrapper package that holds each check's uniquely named child
///     and the logs beside them.
/// Why:
///     one fixed relative path matches the TypeScript `nativeScratchBase` without hardcoding a home directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.join(import.meta.dirname, '..', 'node_modules', '.monochromatic')
/// ```
pub const NATIVE_SCRATCH_RELATIVE_PATH: &str =
    "package/git-policy/cli/node_modules/.monochromatic";

/// One disposable native check context that removes its own directory on drop.
///
/// What:
///     `NativeContext` wraps the owning `TempDir`;
///     its sibling a bare `PathBuf` would not clean up.
/// Why:
///     a dropping guard removes the directory on success,
///     failure and panic alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using context = await createNativeContext({ prefix });
/// ```
#[derive(Debug)]
pub struct NativeContext {
    /// The owning temporary directory whose drop removes the context tree.
    directory: TempDir,
}

/// Lends the context's folder path so callers can write files into it without taking ownership.
impl NativeContext {
    /// The absolute path of this context's directory.
    ///
    /// What:
    ///     lends the directory path owned by the temporary directory guard.
    /// Why:
    ///     callers write files into the context without taking ownership of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// context.path
    /// ```
    pub fn path(&self) -> &Path {
        return self.directory.path();
    }

    /// Remove this context explicitly and report any cleanup error.
    ///
    /// What:
    ///     consumes the guard through `TempDir::close`,
    ///     so a caller can await cleanup when it wants the refusal instead of a drop.
    /// Why:
    ///     tests can assert cleanup from one place while normal callers still get drop cleanup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await context[Symbol.asyncDispose]();
    /// ```
    pub fn close(self) -> io::Result<()> {
        return self.directory.close();
    }
}

/// The shared scratch base path of this checkout.
///
/// What:
///     joins the repository root with `NATIVE_SCRATCH_RELATIVE_PATH`.
/// Why:
///     the package default must stay independent of the current working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const nativeScratchBase = join(import.meta.dirname, '..', 'node_modules', '.monochromatic');
/// ```
pub fn native_scratch_base() -> PathBuf {
    return repository_root().join(NATIVE_SCRATCH_RELATIVE_PATH);
}

/// Create one disposable context directly under the default scratch base.
///
/// What:
///     delegates to `create_native_context_in` with `native_scratch_base()`.
/// Why:
///     callers that want the shared location state only the prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await createNativeContext({ prefix });
/// ```
pub fn create_native_context(prefix: &str) -> io::Result<NativeContext> {
    // What: `base` is the owned default scratch base.
    // Why:  the shared helper borrows it for the duration of the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = nativeScratchBase;
    // ```
    let base: PathBuf = native_scratch_base();
    return create_native_context_in(prefix, base.as_path());
}

/// Create one disposable context directly under the given base.
///
/// What:
///     creates `base` recursively when missing and creates one uniquely named child directory with `prefix`.
///     Its sibling a shared fixed name would let overlapping runs delete one another's files.
/// Why:
///     every check owns only its own directory and leaves sibling logs and contexts alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(base, { recursive: true });
/// return await mkdtempDisposable(join(base, prefix));
/// ```
pub fn create_native_context_in(
    prefix: &str,
    base: &Path,
) -> io::Result<NativeContext> {
    // What: `?` propagates the base creation error, including EEXIST for a regular file base.
    // Why:  a base that cannot be a directory must refuse before any temporary child is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(base, { recursive: true });
    // ```
    fs::create_dir_all(base)?;
    // What: `Builder::prefix` names the unique child with the caller's prefix before a random suffix.
    // Why:  overlapping contexts keep distinct paths and recognizable names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdtempDisposable(join(base, prefix))
    // ```
    let directory: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(base)?;
    // What: `NativeContext` takes ownership of the temporary directory guard.
    // Why:  dropping the context removes its own directory and nothing above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return context;
    // ```
    return Ok(NativeContext {
        directory,
    });
}
