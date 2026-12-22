//! What:
//!  One step of the ZFS binding's own guest recipe:
//!  where its driver lives
//!  and the argument words one step is run with.
//! Why:
//!  The TypeScript module `mvm-guest-recipe-step.ts` builds the recipe's
//!  command line and refuses a nonzero step status.
//!  The pure port owns the
//!  path,
//!  the typed request and the argument words;
//!  starting the process is
//!  left to the eventual Rust runner through the shared program supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function guestRecipePath(): string;
//! export async function runGuestRecipeStep({ name, logDirectory, step, extraArgumentWords, backend }): Promise<void>;
//! ```

/// Import `Path` and `PathBuf` for the recipe driver path.
/// What:
///     `Path` is a borrowed filesystem path view and `PathBuf` owns one
///     (siblings `String` would lose platform path handling and `&str`
///     would not own a constructed path).
/// Why:
///     The recipe driver path is resolved from this crate's own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Import the backend record that selects `--backend` and the create words.
/// What:
///     `GuestBackend` owns `mvm_argument_words` and
///     `create_machine_kind_words` (sibling modules resolve backends and
///     build other command lines).
/// Why:
///     The recipe refuses a run that names no backend,
/// so its argument words
///     carry the backend's own selection and,
/// on create,
/// its machine words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use crate::guest_options_backend::GuestBackend;

/// Import the guest facts record that carries a run's name and log folder.
/// What:
///     `GuestFacts` is the typed name and log folder pair (sibling
///     `GuestDriverOptions` adds step and keep flag).
/// Why:
///     `recipeStepOf` builds one recipe request from those two facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use crate::guest_options_guest_facts::GuestFacts;

/// Import the one refusal a guest driver's steps return.
/// What:
///     `GuestDriverError` names the failed recipe step and its exit status
///     (sibling module wraps caught values into the same refusal).
/// Why:
///     A nonzero recipe step returns that refusal sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverError } from './mvm-guest-error.ts';
/// ```
use crate::guest_options_error::GuestDriverError;

/// What:
///  The recipe driver's own file,
///  found from this crate's folder so a step
///  never depends on the directory the run started in.
///  The returned `PathBuf` owns the joined path (sibling `&Path` would
///  borrow a temporary),
///  and `../../zfs/...` climbs from
///  `package/git-policy/cli.container-tests` to the ZFS binding's package
///  beside `git-policy`.
/// Why:
///  The recipe owns guest creation,
///  preparation and destruction,
///  and a wrong
///  path dies at the driver's first step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECIPE_DRIVER = resolve(import.meta.dirname, '..', '..', '..', 'zfs', 'request-to-openzfs-kernel-device', 'e2e', 'run-fixture.ts');
/// ```
pub fn guest_recipe_path() -> PathBuf {
    // What: `Path::new(env!("CARGO_MANIFEST_DIR"))` borrows the package
    // folder the build recorded for this crate.
    // Why: The recipe path must not depend on the current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageFolder = import.meta.dirname;
    // ```
    let package_folder: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    // What: `.join("../../zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts")`
    // builds the unresolved recipe path as an owned `PathBuf`.
    // Why: The ZFS binding's package sits beside this Git-policy package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = `${packageFolder}/../../zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`;
    // ```
    let joined: PathBuf = package_folder.join(
        "../../zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts",
    );
    // What: `PathBuf::new()` creates the empty normalized path.
    // Why: `node:path`'s `resolve` removes `..` components; this loop does
    // the same lexical normalization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let normalized = '';
    // ```
    let mut normalized: PathBuf = PathBuf::new();
    // What: `.components()` walks each path piece; `match` handles a parent
    // component by popping the previous normal one.
    // Why: The captured argument word is the resolved path without `..`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const component of joined.components()) {
    // ```
    for component in joined.components() {
        // What: `match component` treats `Component::ParentDir` as one pop and
        // every other component as one push.
        // Why: Lexical normalization matches `path.resolve` without touching
        // the filesystem.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (component === '..') normalized = dirname(normalized); else normalized = join(normalized, component);
        // ```
        match component {
            // What: `Component::ParentDir` is the `..` path piece.
            // Why: It removes the last normal piece of the owned path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case '..': normalized.pop(); break;
            // ```
            Component::ParentDir => {
                // What: `.pop()` removes the last normal path component.
                // Why: The resolved path never keeps `..`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // normalized.pop();
                // ```
                normalized.pop();
            }
            // What: `_` is every other component kind (root, prefix, normal
            // or current directory).
            // Why: Those components are copied into the normalized path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: normalized.push(component.as_os_str());
            // ```
            _ => {
                // What: `.push(component.as_os_str())` appends the borrowed
                // path piece to the owned path.
                // Why: The normalized path keeps every normal component.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // normalized = join(normalized, component);
                // ```
                normalized.push(component.as_os_str());
            }
        }
    }
    // What: Return the normalized absolute recipe path.
    // Why: A step never depends on the current directory and its argument
    // word matches the TypeScript `resolve` answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return normalized;
    // ```
    return normalized;
}

/// What:
///  One recipe step request:
///  the guest name,
///  its log folder,
///  the recipe's own step word and any further words the step takes.
///  All fields own `String` values because a request can outlive the argv
///  or facts it was built from (sibling `&str` would borrow).
/// Why:
///  Building argument words from a typed request keeps the eventual runner
///  free of stringly-typed calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestRecipeStepRequest = {
///   readonly name: string;
///   readonly logDirectory: string;
///   readonly step: string;
///   readonly extraArgumentWords: readonly string[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestRecipeStepRequest {
    /// What:
    ///  The guest's `mvm` name,
    ///  which every later recipe step uses;
    ///  `String` owns the name.
    /// Why:
    ///  The recipe names the guest it creates,
    ///  prepares or destroys.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly name: string;
    /// ```
    pub name: String,
    /// What:
    ///  The folder the recipe keeps one log per command in;
    ///  `String` owns the folder text.
    /// Why:
    ///  The recipe's log reader and later steps use the same folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly logDirectory: string;
    /// ```
    pub log_directory: String,
    /// What:
    ///  The recipe's own step word,
    ///  such as `create`,
    ///  `prepare` or `destroy`;
    ///  `String` owns the step word.
    /// Why:
    ///  The recipe's driver dispatches on this word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly step: string;
    /// ```
    pub step: String,
    /// What:
    ///  Further words the recipe's step takes,
    ///  such as the custom template
    ///  `prepare` reads;
    ///  `Vec<String>` owns those words in order (sibling
    ///  `&[String]` would borrow from the caller).
    /// Why:
    ///  A prepare step forwards its template words after the shared options.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly extraArgumentWords: readonly string[];
    /// ```
    pub extra_argument_words: Vec<String>,
}

/// What:
///  The argument words one recipe step is started with,
///  using an explicit
///  recipe driver path.
///  `recipe_path: &Path`,
///  `request: &GuestRecipeStepRequest` and
///  `backend: &GuestBackend` are borrowed for this build pass (sibling owned
///  values would consume them);
///  the returned `Vec<String>` owns every word
///  in order.
/// Why:
///  Separating the path makes the word builder testable without an absolute
///  worktree path and keeps the runner free to pass its own resolved path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recipeArgumentWords(recipePath: string, request: GuestRecipeStepRequest, backend: GuestBackend): string[] {
///   return [recipePath, request.step, ...backend.mvmArgumentWords, '--name', request.name, '--log-dir', request.logDirectory, ...(request.step === 'create' ? backend.createMachineKindWords : []), ...request.extraArgumentWords];
/// }
/// ```
pub fn guest_recipe_argument_words_for(
    recipe_path: &Path,
    request: &GuestRecipeStepRequest,
    backend: &GuestBackend,
) -> Vec<String> {
    // What: `Vec::new()` creates the empty argument word list.
    // Why: Words are appended in the order the recipe expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: string[] = [];
    // ```
    let mut words: Vec<String> = Vec::new();
    // What: `recipe_path.to_string_lossy().into_owned()` copies the driver
    // path text into an owned String.
    // Why: The first argument word is the recipe driver file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push(recipePath);
    // ```
    words.push(recipe_path.to_string_lossy().into_owned());
    // What: `.clone()` copies the recipe step word into the argument list.
    // Why: The step is the recipe driver's first word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push(request.step);
    // ```
    words.push(request.step.clone());
    // What: Copy every backend selection word.
    // Why: The recipe refuses a run that names no backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push(...backend.mvmArgumentWords);
    // ```
    for word in &backend.mvm_argument_words {
        // What: `.clone()` copies the borrowed backend word.
        // Why: The argument list owns every word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // words.push(word);
        // ```
        words.push(word.clone());
    }
    // What: Push `--name` and the guest name.
    // Why: The recipe knows which guest to act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push('--name', request.name);
    // ```
    words.push(String::from("--name"));
    words.push(request.name.clone());
    // What: Push `--log-dir` and the log folder.
    // Why: The recipe writes each command's log under this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push('--log-dir', request.logDirectory);
    // ```
    words.push(String::from("--log-dir"));
    words.push(request.log_directory.clone());
    // What: `if request.step == "create"` checks for the create step.
    // Why: Only create needs the guest's virtual-machine words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (request.step === 'create') words.push(...backend.createMachineKindWords);
    // ```
    if request.step == "create" {
        // What: Copy every machine-kind word from the backend record.
        // Why: A create runs on a virtual machine and never in a container.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // words.push(...backend.createMachineKindWords);
        // ```
        for word in &backend.create_machine_kind_words {
            // What: `.clone()` copies the borrowed machine word.
            // Why: The argument list owns every word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // words.push(word);
            // ```
            words.push(word.clone());
        }
    }
    // What: Copy every extra step word last.
    // Why: A prepare step forwards its template after the shared options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push(...request.extraArgumentWords);
    // ```
    for word in &request.extra_argument_words {
        // What: `.clone()` copies the borrowed extra word.
        // Why: The argument list owns every word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // words.push(word);
        // ```
        words.push(word.clone());
    }
    // What: Return the ordered argument words.
    // Why: The runner starts the recipe driver with these words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return words;
    // ```
    return words;
}

/// What:
///  The argument words one recipe step is started with,
///  using the recipe
///  driver path resolved from this crate's folder.
///  `request` and `backend` are borrowed and the returned `Vec<String>` owns
///  every word.
/// Why:
///  A real run uses the package's own recipe driver beside this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = [RECIPE_DRIVER, step, ...backend.mvmArgumentWords, ...];
/// ```
pub fn guest_recipe_argument_words(
    request: &GuestRecipeStepRequest,
    backend: &GuestBackend,
) -> Vec<String> {
    // What: `guest_recipe_path()` returns the resolved driver path as an
    // owned PathBuf.
    // Why: The argument list's first word is that file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const driver = RECIPE_DRIVER;
    // ```
    let driver: PathBuf = guest_recipe_path();
    // What: `guest_recipe_argument_words_for(&driver, request, backend)`
    // borrows the path and builds the words.
    // Why: One builder owns the argument order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return recipeArgumentWords(driver, request, backend);
    // ```
    return guest_recipe_argument_words_for(&driver, request, backend);
}

/// What:
///  The refusal a nonzero recipe step produces.
///  `step` is borrowed for its name and `status` is a signed 32-bit process
///  exit status (sibling `i64` is wider than an exit code;
///  `u32` would need
///  a cast before formatting).
///  The returned `GuestDriverError` owns the
///  sentence.
/// Why:
///  The recipe's step exited nonzero,
///  and a person reads which step and
///  which status in the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (status !== 0) throw new GuestDriverError(`the guest recipe's ${step} step exited ${String(status)}`);
/// ```
pub fn guest_recipe_step_failure(step: &str, status: i32) -> GuestDriverError {
    // What: `format!` builds the refusal sentence naming the step and its
    // status.
    // Why: A person reads what failed and the exit status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = `the guest recipe's ${step} step exited ${String(status)}`;
    // ```
    let message: String = format!("the guest recipe's {step} step exited {status}");
    // What: `GuestDriverError::new(message)` wraps the sentence in the named
    // refusal.
    // Why: Every guest driver step refuses with that type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new GuestDriverError(message);
    // ```
    return GuestDriverError::new(message);
}

/// What:
///  Build one recipe request for a driver's `all` step from its chosen guest
///  facts,
///  step word and extra words.
///  `step` and `extra_argument_words` are borrowed;
///  `chosen: &GuestFacts` borrows the name and log folder;
///  the returned `GuestRecipeStepRequest` owns copies.
/// Why:
///  A driver's `all` step makes three recipe entries without repeating the
///  name and log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recipeStepOf({ step, extraArgumentWords = [] }: ...): (run: { chosen: GuestFacts }) => Promise<void>
/// ```
pub fn recipe_step_request_for_chosen(
    step: &str,
    extra_argument_words: &[String],
    chosen: &GuestFacts,
) -> GuestRecipeStepRequest {
    // What: `.to_owned()` copies the step word into an owned String.
    // Why: The request outlives the borrowed step argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recipeStep = step;
    // ```
    let recipe_step: String = step.to_owned();
    // What: `.to_vec()` copies the extra words into an owned Vec<String>.
    // Why: The request owns its extra words in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extra = [...extraArgumentWords];
    // ```
    let extra: Vec<String> = extra_argument_words.to_vec();
    // What: `.clone()` copies the chosen guest name.
    // Why: The request carries the guest name to the recipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = chosen.name;
    // ```
    let name: String = chosen.name.clone();
    // What: `.clone()` copies the chosen log folder.
    // Why: The request carries the log folder to the recipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logDirectory = chosen.logDir;
    // ```
    let log_directory: String = chosen.log_dir.clone();
    // What: Return the typed recipe request.
    // Why: The runner builds argument words from it with its resolved
    // backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name, logDirectory, step: recipeStep, extraArgumentWords: extra };
    // ```
    return GuestRecipeStepRequest {
        name,
        log_directory,
        step: recipe_step,
        extra_argument_words: extra,
    };
}
