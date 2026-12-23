//! What:
//!  What a gate build does with the image its build replaced,
//!  read from the Podman image store listing.
//! Why:
//!  A build leaves its previous tag holder untagged.
//!  The gate removes only that replaced image and only while nothing else names it:
//!  a tag another worktree made,
//!  and an image a container still runs,
//!  stay untouched.
//!  Captured from `package/git-policy/cli/bin/native-image-retention.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names = imageNames({ output: await podmanImages });
//! const removed = imagesToRemove({ before, after, name });
//! ```

/// Import the typed refusal branches of the two fallible operations.
///
/// What:
///     `ImageRetentionRefusal` carries the start refusal and the added deadline branch.
/// Why:
///     `local_image_names` reports a command that cannot start or ends at its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throws NativeVerificationError
/// ```
use crate::image_retention_refusal::ImageRetentionRefusal;
/// Import the existing ECMAScript whitespace trimmer so line trimming matches JavaScript.
///
/// What:
///     `trim_javascript_whitespace` removes the code points `String.prototype.trim` removes,
///     including U+FEFF and excluding U+0085.
/// Why:
///     Podman output lines are trimmed by JavaScript text rules in the captured source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trim()
/// ```
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// Import the shared bounded child runner.
///
/// What:
///     `output_of_within_bound` starts one program with output kept in anonymous files,
///     stops it at a duration ceiling and returns its status and captured output.
///     Its sibling `Command::output` would block with no ceiling.
/// Why:
///     repository program control uses the shared supervisor and forbids unbounded waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand({ command: 'podman', args, capture: true, allowFailure: true })
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the operating-system error kind used to tell a deadline stop apart from a failed start.
///
/// What:
///     `std::io::ErrorKind` classifies a start or wait error;
///     its sibling comparing message text would depend on platform wording.
/// Why:
///     `TimedOut` selects the deadline refusal branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // instanceof CommandStoppedAtItsDeadlineError
/// ```
use std::io;
/// Import the owned path type for the program a test may substitute.
///
/// What:
///     `PathBuf` owns the program path used for the listing;
///     its sibling `&Path` would borrow a temporary string.
/// Why:
///     the listing request keeps its own path beside its environment additions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = 'podman';
/// ```
use std::path::PathBuf;
/// Import the process builder.
///
/// What:
///     `std::process::Command` holds the program,
///     arguments and child-only environment of one child.
/// Why:
///     the shared supervisor starts a prepared command without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(command, args)
/// ```
use std::process::Command;
/// Import the duration type of the listing bound.
///
/// What:
///     `Duration` holds the ceiling span;
///     its sibling `u64` milliseconds would be an untyped number.
/// Why:
///     `output_of_within_bound` takes one duration ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMilliseconds = 600_000;
/// ```
use std::time::Duration;

/// Text Podman prints for both repository and tag when no name points at an image.
///
/// What:
///     the literal `<none>` marker.
/// Why:
///     only an image whose every listed name uses both markers counts as unnamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noName = '<none>';
/// ```
const NO_IMAGE_NAME: &str = "<none>";

/// The argument array after the program word for one image store listing.
///
/// What:
///     `images --format {{.ID}} {{.Repository}}:{{.Tag}}` in Podman's order.
/// Why:
///     the captured typescript asks for exactly one ID and one name per line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = ['images', '--format', '{{.ID}} {{.Repository}}:{{.Tag}}'];
/// ```
pub const PODMAN_IMAGES_ARGUMENTS: [&str; 3] = [
    "images",
    "--format",
    "{{.ID}} {{.Repository}}:{{.Tag}}",
];

/// The command and first argument words a refusal names.
///
/// What:
///     the fixed step text `podman images`.
/// Why:
///     TypeScript refusals name the program word and first argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = 'podman images';
/// ```
const PODMAN_IMAGES_STEP: &str = "podman images";

/// Milliseconds one local image listing may run before it is stopped.
///
/// What:
///     matches the package's existing host Git query bound of 600,000 ms in
///     `package/git-policy/cli/bin/native-gate-paths.ts`.
/// Why:
///     the TypeScript listing had no bound;
///     the repository forbids waiting forever,
///     so the port gives it the package's existing host command ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitDeadlineMilliseconds = 600_000;
/// ```
pub const PODMAN_LISTING_DEADLINE_MILLISECONDS: u64 = 600_000;

/// One name of one local image,
/// as Podman prints it.
///
/// What:
///     `ImageName` owns the image ID,
///     repository and tag strings;
///     its siblings separate variables would lose that the three form one line entry.
/// Why:
///     retention decisions compare the ID and the repository:tag pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ImageName = { readonly id: string; readonly repository: string; readonly tag: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageName {
    /// The image ID Podman printed first on the line.
    pub id: String,
    /// The repository part before the last colon.
    pub repository: String,
    /// The tag part after the last colon.
    pub tag: String,
}

/// The program,
/// child-only environment and ceiling of one image listing.
///
/// What:
///     `PodmanListing` holds the program path,
///     environment additions and deadline;
///     its sibling three function arguments would separate the bound from its program.
/// Why:
///     production names the word `podman`,
///     while tests substitute a native stand-in path without changing the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListingRequest = { command: string; env: Record<string, string>; deadlineMilliseconds: number };
/// ```
#[derive(Debug, Clone)]
pub struct PodmanListing {
    /// The program word or absolute path to start.
    pub program: PathBuf,
    /// Child-only environment additions.
    pub environment: Vec<(String, String)>,
    /// The ceiling after which the child and its descendants are stopped.
    pub deadline: Duration,
}

/// Builds the production listing request for `podman` under the package's own ceiling.
impl PodmanListing {
    /// The production listing request for `podman` under the package ceiling.
    ///
    /// What:
    ///     names the program word `podman`,
    ///     adds no environment variables and uses the captured 600,000 ms ceiling.
    /// Why:
    ///     production behavior keeps the inherited environment and the program search path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { command: 'podman', env: {}, deadlineMilliseconds: 600_000 }
    /// ```
    pub fn podman() -> Self {
        return Self {
            program: PathBuf::from("podman"),
            environment: Vec::new(),
            deadline: Duration::from_millis(PODMAN_LISTING_DEADLINE_MILLISECONDS),
        };
    }
}

/// Read Podman's listing into one entry per readable line.
///
/// What:
///     splits on newlines,
///     trims each line with JavaScript whitespace rules,
///     drops blank lines,
///     splits the ID at the first space and repository:tag at the last colon.
///     Its sibling dropping a malformed line silently would not say which line failed;
///     the TypeScript drops unreadable lines.
/// Why:
///     Podman prints one name per line and an untagged image under `<none>:<none>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function imageNames({ output }) {
///   const names = [];
///   for (const line of output.split('\n')) {
///     const trimmed = line.trim();
///     if (!trimmed) continue;
///     const idEnd = trimmed.indexOf(' ');
///     if (idEnd === -1) continue;
///     const name = trimmed.slice(idEnd + 1);
///     const tagStart = name.lastIndexOf(':');
///     if (tagStart === -1) continue;
///     names.push({ id: trimmed.slice(0, idEnd), repository: name.slice(0, tagStart), tag: name.slice(tagStart + 1) });
///   }
///   return names;
/// }
/// ```
pub fn image_names(output: &str) -> Vec<ImageName> {
    // What: `names` collects owned entries in Podman's printed order.
    // Why:  retention keeps that order and returns IDs in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: ImageName[] = [];
    // ```
    let mut names: Vec<ImageName> = Vec::new();
    for line in output.split('\n') {
        // What: `trimmed` borrows the line without JavaScript whitespace at either end.
        // Why:  Podman can print whitespace around its fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trim();
        // ```
        let trimmed: &str = trim_javascript_whitespace(line);
        if trimmed.is_empty() {
            continue;
        }
        // What: `id_end` is the first ASCII space byte offset when one exists.
        // Why:  the TypeScript splits the ID from the name at the first space.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const idEnd = trimmed.indexOf(' ');
        // ```
        let id_end: Option<usize> = trimmed.find(' ');
        let Some(space_index) = id_end else {
            continue;
        };
        // What: `name` borrows the text after the first space unchanged.
        // Why:  extra spaces after the first one stay in the repository part as in TypeScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = trimmed.slice(idEnd + 1);
        // ```
        let name: &str = &trimmed[space_index + 1..];
        // What: `tag_start` is the byte offset of the last colon in the name part.
        // Why:  a registry port before the repository cannot be mistaken for the tag separator.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tagStart = name.lastIndexOf(':');
        // ```
        let tag_start: Option<usize> = name.rfind(':');
        let Some(colon_index) = tag_start else {
            continue;
        };
        // What: `ImageName` owns the three copied slices.
        // Why:  the output text may be dropped after parsing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // names.push({ id: ..., repository: ..., tag: ... });
        // ```
        names.push(ImageName {
            id: trimmed[..space_index].to_owned(),
            repository: name[..colon_index].to_owned(),
            tag: name[colon_index + 1..].to_owned(),
        });
    }
    return names;
}

/// Tell whether nothing but the untagged marker names an image.
///
/// What:
///     requires that the store lists the ID at least once and that every entry of that ID uses both `<none>` markers.
/// Why:
///     a tag another worktree created and an absent image are both kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isUnnamedImage({ names, id }) {
///   const listed = names.filter((candidate) => candidate.id === id);
///   if (listed.length === 0) return false;
///   return listed.every((candidate) => candidate.repository === noName && candidate.tag === noName);
/// }
/// ```
pub fn is_unnamed_image(
    names: &[ImageName],
    id: &str,
) -> bool {
    // What: `listed_any` records whether the store listed this ID at all.
    // Why:  an absent ID is kept rather than removed twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let listedAny = false;
    // ```
    let mut listed_any: bool = false;
    for candidate in names {
        if candidate.id != id {
            continue;
        }
        listed_any = true;
        if candidate.repository != NO_IMAGE_NAME || candidate.tag != NO_IMAGE_NAME {
            return false;
        }
    }
    return listed_any;
}

/// The IDs the listing prints under one `repository:tag` name,
/// in printed order.
///
/// What:
///     compares each entry's combined repository and tag with the requested name.
/// Why:
///     one tag is asked for before and after the build to find the replaced ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function idsNamed({ names, name }) {
///   const ids = [];
///   for (const candidate of names) {
///     if (`${candidate.repository}:${candidate.tag}` === name) ids.push(candidate.id);
///   }
///   return ids;
/// }
/// ```
fn ids_named(
    names: &[ImageName],
    name: &str,
) -> Vec<String> {
    // What: `ids` collects matching image IDs in list order.
    // Why:  the TypeScript filter preserves and repeats entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ids: string[] = [];
    // ```
    let mut ids: Vec<String> = Vec::new();
    for candidate in names {
        // What: `full_name` combines this entry as `repository:tag`.
        // Why:  the tag lookup compares against one string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fullName = `${candidate.repository}:${candidate.tag}`;
        // ```
        let full_name: String = format!("{}:{}", candidate.repository, candidate.tag);
        if full_name == name {
            ids.push(candidate.id.clone());
        }
    }
    return ids;
}

/// The image IDs a build superseded while removing them destroys nothing else.
///
/// What:
///     keeps the IDs the name carried before the build,
///     drops any the name still carries after,
///     and drops any whose after listing still has another name or no listing at all.
/// Why:
///     only an image left untagged behind the build's own tag is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function imagesToRemove({ before, after, name }) {
///   const carried = idsNamed({ names: before, name });
///   const current = idsNamed({ names: after, name });
///   return carried
///     .filter((candidate) => !current.includes(candidate))
///     .filter((candidate) => isUnnamedImage({ names: after, id: candidate }));
/// }
/// ```
pub fn images_to_remove(
    before: &[ImageName],
    after: &[ImageName],
    name: &str,
) -> Vec<String> {
    // What: `carried` lists the IDs the tag held before the build.
    // Why:  only an ID the build replaced is a candidate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const carried = idsNamed({ names: before, name });
    // ```
    let carried: Vec<String> = ids_named(before, name);
    // What: `current` lists the IDs the tag holds after the build.
    // Why:  a reused image stayed current and must not be removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const current = idsNamed({ names: after, name });
    // ```
    let current: Vec<String> = ids_named(after, name);
    // What: `removable` collects the IDs that passed both filters.
    // Why:  the caller removes these IDs in the captured order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removable: string[] = [];
    // ```
    let mut removable: Vec<String> = Vec::new();
    for candidate in carried {
        if current.contains(&candidate) {
            continue;
        }
        if !is_unnamed_image(after, candidate.as_str()) {
            continue;
        }
        removable.push(candidate);
    }
    return removable;
}

/// Read every name of the local image store through Podman.
///
/// What:
///     runs `podman images --format {{.ID}} {{.Repository}}:{{.Tag}}`,
///     allows a nonzero exit and parses standard output.
///     Its sibling treating nonzero as a refusal would fail on a host without a usable store.
/// Why:
///     the gate never fails over an unreadable listing,
///     and only a start or deadline failure is a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function localImageNames() {
///   const listing = await runCommand({ command: 'podman', args: ['images', '--format', '{{.ID}} {{.Repository}}:{{.Tag}}'], capture: true, allowFailure: true });
///   return imageNames({ output: listing.stdout });
/// }
/// ```
pub fn local_image_names() -> Result<Vec<ImageName>, ImageRetentionRefusal> {
    // What: `listing` is the production Podman request.
    // Why:  tests call the seam below while production uses the plain program word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = { command: 'podman' };
    // ```
    let listing: PodmanListing = PodmanListing::podman();
    return local_image_names_with(&listing);
}

/// Read the local image store through an explicit program and ceiling.
///
/// What:
///     starts the listing program with the captured arguments and child-only environment additions,
///     maps a deadline stop to its own refusal and converts stdout as lossy UTF-8.
/// Why:
///     tests use a native stand-in program without changing this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function localImageNamesWith({ command, env, deadlineMilliseconds }) { ... }
/// ```
pub fn local_image_names_with(
    listing: &PodmanListing,
) -> Result<Vec<ImageName>, ImageRetentionRefusal> {
    // What: `command` is the prepared child description.
    // Why:  the shared runner attaches output capture and applies the ceiling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(commandName, args, { env });
    // ```
    let mut command: Command = Command::new(listing.program.as_path());
    command.args(PODMAN_IMAGES_ARGUMENTS);
    for (name, value) in &listing.environment {
        command.env(name, value);
    }
    // What: `listing_output` is the captured child status and output or its error.
    // Why:  nonzero status is allowed while start and timeout errors become refusals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listingOutput = await outputOfWithinBound(command, deadline);
    // ```
    let listing_output = match output_of_within_bound(&mut command, listing.deadline) {
        Ok(output) => output,
        Err(error) => {
            if error.kind() == io::ErrorKind::TimedOut {
                let deadline_milliseconds: u64 =
                    u64::try_from(listing.deadline.as_millis()).unwrap_or(u64::MAX);
                return Err(ImageRetentionRefusal::PodmanListingStoppedAtDeadline {
                    step: String::from(PODMAN_IMAGES_STEP),
                    deadline_milliseconds,
                });
            }
            return Err(ImageRetentionRefusal::PodmanListingFailed {
                step: String::from(PODMAN_IMAGES_STEP),
                source: error,
            });
        }
    };
    // What: `stdout` decodes the captured bytes the way Node decodes UTF-8 text with replacement.
    // Why:  malformed bytes must not turn a listing into an unexpected refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = listingOutput.stdout.toString('utf8');
    // ```
    let stdout: String = String::from_utf8_lossy(&listing_output.stdout).into_owned();
    return Ok(image_names(stdout.as_str()));
}
