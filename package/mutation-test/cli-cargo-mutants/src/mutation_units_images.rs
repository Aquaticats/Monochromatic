//! What:
//!  Making and checking every unit's image tag before any unit starts.
//! Why:
//!  A unit that starts without its image tag dies at once,
//!  so the launcher reads tags with `podman image inspect` and,
//!  with `--from-tag`,
//!  points them at the source image with `podman tag`.
//!  It never removes an image or a tag.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { ensureUnitImages, inspectionEnvironment, imageReferenceOf } from './unit-images.ts';
//! ```

/// Import the validated launcher options read by image preparation.
use crate::mutation_arguments_launcher_options::LauncherOptions;
/// Import JavaScript-compatible string quoting for the image fallback text.
use crate::mutation_arguments_json_text::javascript_json_string;
/// Import the typed command call and runner seam.
use crate::mutation_units_command::{
    CommandCall,
    CommandRunner,
    SharedCommandRunner,
};
/// Import unit environment construction for Podman inspection.
use crate::mutation_units_environment::{
    image_reference_of,
    inspection_environment,
};
/// Import the failure carrier returned by image preparation.
use crate::mutation_units_failure::MutationUnitsError;
/// Import JavaScript-compatible trimming of Podman output.
use crate::mutation_units_text::javascript_trim;
/// Import the planned unit record.
use crate::mutation_units_unit_plan::UnitPlan;
/// Import ordered environment maps for Podman calls.
use std::collections::BTreeMap;

/// What:
///  Characters of an image ID shown in a line for a person.
/// Why:
///  The summary prints a short prefix while commands and errors keep the full ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortIdLength = 12;
/// ```
const SHORT_ID_LENGTH: usize = 12;

/// What:
///  Length of a full content-addressed Podman image or container ID.
/// Why:
///  A short or empty ID must never pass as a full image ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contentAddressedIdLength = 64;
/// ```
const CONTENT_ADDRESSED_ID_LENGTH: usize = 64;

/// What:
///  Digits a full content-addressed Podman ID may contain.
/// Why:
///  Only lowercase hexadecimal identifies one full digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lowercaseHexDigits = '0123456789abcdef';
/// ```
const LOWERCASE_HEX_DIGITS: &str = "0123456789abcdef";

/// What:
///  Check for a full content-addressed Podman ID with one linear scan.
///  The input is borrowed because the caller keeps the stdout text.
/// Why:
///  `podman image inspect` must have answered one full image ID before a tag counts as resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isContentAddressedId(text) // true only for 64 lowercase hex digits
/// ```
pub fn is_content_addressed_id(text: &str) -> bool {
    // What: Count characters once to reject wrong lengths.
    // Why: Full IDs are exactly 64 ASCII lowercase hex digits.
    if text.chars().count() != CONTENT_ADDRESSED_ID_LENGTH {
        return false;
    }
    // What: Check each character for membership in the lowercase hex digits.
    // Why: One linear pass rejects any non-hex character.
    for character in text.chars() {
        if !LOWERCASE_HEX_DIGITS.contains(character) {
            return false;
        }
    }
    return true;
}

/// What:
///  `ImageAnswer` is what looking up one image reference gave:
///  its full ID or the text of why there is none.
///  `String` owns the answer because it outlives the Podman call.
/// Why:
///  A lookup failure is an answer rather than an error,
///  so callers collect missing tags and name them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ImageAnswer = { image: string } | { failure: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
enum ImageAnswer {
    /// Full content-addressed image ID.
    Image(/** The full content-addressed image ID text. */ String),
    /// Why the reference does not resolve to a full ID.
    Failure(/** The text explaining why no full image ID resolved. */ String),
}

/// What:
///  `MissingTag` names one unit image reference and why it did not resolve.
///  `String` owns both texts because the refusal lists every missing unit after lookups.
/// Why:
///  The refusal names each missing tag with the `podman tag` command that fixes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MissingTag = { reference: string; failure: string };
/// ```
struct MissingTag {
    /// Full image reference that did not resolve.
    reference: String,
    /// Podman's refusal or the non-ID answer.
    failure: String,
}

/// What:
///  `SourceImage` is the reference and full ID of the image unit tags are made from.
///  `String` owns both values because the tag loop reuses them.
/// Why:
///  Tagging by full ID keeps a source tag that moves meanwhile from changing the target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourceImage = { reference: string; image: string };
/// ```
struct SourceImage {
    /// Reference of the source image in the launch repository.
    reference: String,
    /// Full image ID the source reference resolved to.
    image: String,
}

/// What:
///  Look up the full ID of an image reference without changing anything.
/// Why:
///  A failed lookup becomes an answer so missing tags can all be reported together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inspected = await call({ args: ['image','inspect',reference,'--format','{{.Id}}'], environment });
/// const image = inspected.stdout.trim();
/// return inspected.status === 0 && isContentAddressedId(image) ? { image } : { failure: ... };
/// ```
async fn look_up_image(
    reference: &str,
    environment: &BTreeMap<String, String>,
    runner: &mut dyn CommandRunner,
) -> Result<ImageAnswer, MutationUnitsError> {
    // What: Build the read-only Podman inspect call with the unit's environment.
    // Why: Inspections must see the same container storage the units will use.
    let call: CommandCall = CommandCall {
        program: String::from("podman"),
        args: vec![
            String::from("image"),
            String::from("inspect"),
            String::from(reference),
            String::from("--format"),
            String::from("{{.Id}}"),
        ],
        capture: true,
        environment: Some(environment.clone()),
    };
    // What: Await the captured inspection result.
    // Why: A failed program start propagates while a nonzero answer becomes an ImageAnswer.
    let inspected = runner.run(call).await?;
    // What: Trim the printed image ID the way JavaScript did.
    // Why: Podman prints a trailing newline and the comparison checks the bare ID.
    let image: String = String::from(javascript_trim(inspected.stdout.as_str()));
    // What: Accept only status zero with a full content-addressed ID.
    // Why: A short or empty answer counts as a missing tag.
    if inspected.status == 0 && is_content_addressed_id(image.as_str()) {
        return Ok(ImageAnswer::Image(image));
    }
    // What: Trim Podman's standard error for the failure text.
    // Why: The captured missing-tag line has no trailing newline.
    let trimmed_stderr: &str = javascript_trim(inspected.stderr.as_str());
    // What: Prefer Podman's own error text when it wrote one.
    // Why: The fallback explains an unexpected short or empty answer with the exact status.
    if !trimmed_stderr.is_empty() {
        return Ok(ImageAnswer::Failure(String::from(trimmed_stderr)));
    }
    // What: Quote the non-ID stdout text the way JSON.stringify did.
    // Why: The fallback message pins quotes and escapes around the answer.
    let shown: String = javascript_json_string(image.as_str());
    return Ok(ImageAnswer::Failure(format!(
        "podman answered status {} and {shown} instead of a full image ID",
        inspected.status
    )));
}

/// What:
///  Look up the image a tag of the launch's repository names.
/// Why:
///  Every tag lookup uses the launch repository and the unit's inspection environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lookUpImage({
///   reference: imageReferenceOf({ repository: options.imageRepository, tag }),
///   environment: inspectionEnvironment({ options, tag, runtimeDirectory }),
///   call,
/// })
/// ```
async fn look_up_tag(
    options: &LauncherOptions,
    tag: &str,
    runtime_directory: Option<&str>,
    runner: &mut dyn CommandRunner,
) -> Result<ImageAnswer, MutationUnitsError> {
    // What: Build the full reference in the launch repository.
    // Why: Podman inspects the tagged reference rather than a bare tag.
    let reference: String = image_reference_of(options.image_repository.as_str(), tag);
    // What: Build the environment the unit with this tag would receive.
    // Why: Podman must inspect the same storage the unit will use.
    let environment: BTreeMap<String, String> =
        inspection_environment(options, tag, runtime_directory);
    // What: Delegate the inspect call to the shared lookup.
    // Why: One lookup path handles every tag and reference.
    return look_up_image(reference.as_str(), &environment, runner).await;
}

/// What:
///  Build the refusal of a launch whose unit tags do not exist.
/// Why:
///  The message names every missing tag and the exact `podman tag` command that makes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new CargoMutantsToolingError([
///   `Nothing was started: ${missing.length === 1 ? 'one unit image tag does' : 'some unit image tags do'} not exist, ...`,
///   ...missing.map(({ reference, failure }) => `- ${reference} (podman: ${failure})`),
///   'Make each with `podman tag` of the image the gate built:',
///   ...missing.map(({ reference }) => `  podman tag ${referenceInLaunch('<gate-tag>')} ${reference}`),
///   `Or pass --from-tag <gate-tag> ...`,
/// ].join('\n'))
/// ```
fn missing_tags_error(
    options: &LauncherOptions,
    missing: &[MissingTag],
) -> MutationUnitsError {
    // What: Choose the singular or plural first sentence from the count.
    // Why: One missing tag reads differently from several.
    let count_phrase: &str = if missing.len() == 1 {
        "one unit image tag does"
    } else {
        "some unit image tags do"
    };
    // What: Start the message lines with the refusal sentence.
    // Why: Every missing launch explains that a unit whose image is missing dies at once.
    let mut lines: Vec<String> = vec![format!(
        "Nothing was started: {count_phrase} not exist, and a unit whose image is missing dies at once with \"image not known\"."
    )];
    // What: Add one line per missing reference with Podman's reason.
    // Why: A person can see which reference failed and why.
    for tag in missing {
        lines.push(format!("- {} (podman: {})", tag.reference, tag.failure));
    }
    // What: Add the heading for the commands that make the missing tags.
    // Why: The next lines are commands a person can run.
    lines.push(String::from(
        "Make each with `podman tag` of the image the gate built:",
    ));
    // What: Compute the placeholder reference for the gate tag.
    // Why: Each suggested command uses the same repository and a visible placeholder.
    let gate_reference: String = image_reference_of(options.image_repository.as_str(), "<gate-tag>");
    for tag in missing {
        lines.push(format!("  podman tag {gate_reference} {}", tag.reference));
    }
    // What: Add the alternative --from-tag sentence naming the repository.
    // Why: The launcher can make every unit tag itself from one gate tag.
    lines.push(format!(
        "Or pass --from-tag <gate-tag> (the tag of the gate image in {}), and the launcher makes every unit's tag itself.",
        options.image_repository
    ));
    // What: Join the lines with newlines into the tooling message.
    // Why: The captured refusal compares the message byte for byte.
    return MutationUnitsError::tooling(lines.join("\n"));
}

/// What:
///  Point one unit's tag at the source image and check that it names it.
/// Why:
///  A moved tag is reported with both IDs,
///  and a tag that fails to land on the source refuses the launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = reference === source.reference ? { image: source.image } : await lookUpTag(...);
/// if (reference !== source.reference) await call({ args: ['tag', source.image, reference], environment });
/// const after = await lookUpTag(...);
/// // refuse unless after names source.image; report a move when before named another image
/// ```
async fn tag_unit(
    options: &LauncherOptions,
    plan: &UnitPlan,
    source: &SourceImage,
    runtime_directory: Option<&str>,
    runner: &mut dyn CommandRunner,
) -> Result<Vec<String>, MutationUnitsError> {
    // What: Build this unit's full image reference.
    // Why: The same reference is inspected, tagged and named in errors.
    let reference: String = image_reference_of(options.image_repository.as_str(), plan.tag.as_str());
    // What: Build the human-readable tag command with full IDs.
    // Why: Error messages quote this exact command.
    let command: String = format!("podman tag {} {reference}", source.image);
    // What: Find what the tag named before the launch.
    // Why: A move from another image must be reported with both IDs.
    let before: ImageAnswer = if reference == source.reference {
        ImageAnswer::Image(source.image.clone())
    } else {
        look_up_tag(options, plan.tag.as_str(), runtime_directory, runner).await?
    };
    // What: Tag the unit reference unless it already is the source reference.
    // Why: Tagging the source onto itself is unnecessary and the capture expects no write call.
    if reference != source.reference {
        // What: Build the environment for this unit's tag call.
        // Why: Podman must write the tag in the same storage the unit uses.
        let environment: BTreeMap<String, String> =
            inspection_environment(options, plan.tag.as_str(), runtime_directory);
        // What: Build the Podman tag call with the full source ID and unit reference.
        // Why: Using the ID keeps a moving source tag from changing the target.
        let call: CommandCall = CommandCall {
            program: String::from("podman"),
            args: vec![
                String::from("tag"),
                source.image.clone(),
                reference.clone(),
            ],
            capture: true,
            environment: Some(environment),
        };
        // What: Await the tag call result.
        // Why: A nonzero status refuses the whole launch before any unit starts.
        let tagged = runner.run(call).await?;
        if tagged.status != 0 {
            // What: Trim Podman's tag failure text.
            // Why: The refusal includes the trimmed text after the status.
            let trimmed: &str = javascript_trim(tagged.stderr.as_str());
            return Err(MutationUnitsError::tooling(format!(
                "Nothing was started: `{command}` failed (status {}): {trimmed}",
                tagged.status
            )));
        }
    }
    // What: Look the unit tag up again after tagging.
    // Why: A tag that does not name the source ID must refuse the launch.
    let after: ImageAnswer =
        look_up_tag(options, plan.tag.as_str(), runtime_directory, runner).await?;
    // What: Check what the tag names now.
    // Why: Only the source's full ID proves the unit will run the intended image.
    match after {
        ImageAnswer::Image(image) => {
            if image != source.image {
                // What: Build the error naming the tag, both IDs and the fix command.
                // Why: The person can see what the tag names and how to make it right.
                return Err(MutationUnitsError::tooling(format!(
                    "Nothing was started: the tag {reference} does not name the image {} that {} names (it names {image}). Make it with `{command}`, then launch again.",
                    source.image, source.reference
                )));
            }
        }
        ImageAnswer::Failure(failure) => {
            // What: Build the same refusal with the missing-reference reason.
            // Why: A tag that resolves to nothing is still not the source image.
            return Err(MutationUnitsError::tooling(format!(
                "Nothing was started: the tag {reference} does not name the image {} that {} names (it names nothing: {failure}). Make it with `{command}`, then launch again.",
                source.image, source.reference
            )));
        }
    }
    // What: Report a move when the tag previously named another image.
    // Why: Moving a tag is never silent and the old image stays in storage.
    return match before {
        ImageAnswer::Image(before_image) => {
            if before_image != source.image {
                return Ok(vec![format!(
                    "Image tag {reference} moved from image {before_image} to {}; the old image stays in storage.",
                    source.image
                )]);
            }
            Ok(Vec::<String>::new())
        }
        ImageAnswer::Failure(_) => Ok(Vec::<String>::new()),
    };
}

/// What:
///  Make every unit's image tag exist before any unit starts,
///  or refuse the whole launch in plain words.
/// Why:
///  Without `--from-tag` every tag must resolve to a full image ID;
///  with it,
///  each tag is pointed at the source ID and read back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ensureUnitImages({ options, plans, runtimeDirectory, call });
/// ```
pub async fn ensure_unit_images(
    options: &LauncherOptions,
    plans: &[UnitPlan],
    runtime_directory: Option<&str>,
    runner: &mut dyn CommandRunner,
) -> Result<Vec<String>, MutationUnitsError> {
    // What: Branch on whether a source tag was given.
    // Why: Without it unit tags must already exist; with it the launcher makes them.
    let from_tag: &str = match options.from_tag.as_deref() {
        Some(tag) => tag,
        None => {
            // What: Collect every unit tag that does not resolve.
            // Why: One refusal lists all missing tags and their fix commands.
            let mut missing: Vec<MissingTag> = Vec::<MissingTag>::new();
            for plan in plans {
                // What: Look up this unit's tag one after another.
                // Why: Sequential lookups keep call order and load predictable.
                let answer =
                    look_up_tag(options, plan.tag.as_str(), runtime_directory, runner).await?;
                if let ImageAnswer::Failure(failure) = answer {
                    missing.push(MissingTag {
                        reference: image_reference_of(
                            options.image_repository.as_str(),
                            plan.tag.as_str(),
                        ),
                        failure,
                    });
                }
            }
            // What: Refuse before returning when any unit tag is missing.
            // Why: Starting a unit without its image dies at once.
            if !missing.is_empty() {
                return Err(missing_tags_error(options, missing.as_slice()));
            }
            // What: Report that every unit tag already exists.
            // Why: The success line names the count and repository.
            return Ok(vec![format!(
                "Image tags: all {} unit tags in {} exist.",
                plans.len(),
                options.image_repository
            )]);
        }
    };
    // What: Build the full source reference in the launch repository.
    // Why: Both lookup and messages address the source by this reference.
    let source_reference: String =
        image_reference_of(options.image_repository.as_str(), from_tag);
    // What: Look up the source image by its tag.
    // Why: A missing source image stops the launch before any tag is written.
    let source_answer = look_up_tag(options, from_tag, runtime_directory, runner).await?;
    // What: Extract the source image or refuse with the exact sentence.
    // Why: A missing source explains how to build or name an existing gate image.
    let source: SourceImage = match source_answer {
        ImageAnswer::Image(image) => SourceImage {
            reference: source_reference.clone(),
            image,
        },
        ImageAnswer::Failure(failure) => {
            return Err(MutationUnitsError::tooling(format!(
                "Nothing was started: the image {source_reference} to make the unit tags from does not exist (podman: {failure}). Build the gate image first, or name the tag of one that exists with --from-tag; `podman images {}` lists them.",
                options.image_repository
            )));
        }
    };
    // What: Tag every unit in plan order and collect any move lines.
    // Why: Each unit is tagged and verified before the next starts.
    let mut moves: Vec<String> = Vec::<String>::new();
    for plan in plans {
        // What: Tag and verify one unit's reference.
        // Why: A failed tag or mismatched read-back refuses the whole launch.
        let lines = tag_unit(options, plan, &source, runtime_directory, runner).await?;
        moves.extend(lines);
    }
    // What: Build the summary line with the short source ID and source reference.
    // Why: The person sees which image every unit tag now names.
    let short_id: &str = match source.image.get(..SHORT_ID_LENGTH) {
        Some(prefix) => prefix,
        None => source.image.as_str(),
    };
    let summary: String = format!(
        "Image tags: {} unit tags in {} now name image {short_id}, the image of {}.",
        plans.len(),
        options.image_repository,
        source.reference
    );
    // What: Put the summary first and the move lines after it.
    // Why: The captured output lists the moved tags only.
    let mut lines: Vec<String> = vec![summary];
    lines.extend(moves);
    return Ok(lines);
}

/// What:
///  Make or check every unit image tag through the shared Podman command runner.
/// Why:
///  This is the production integration point for actual execution later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ensureUnitImages({ options, plans, runtimeDirectory });
/// ```
pub async fn ensure_unit_images_with_shared_runner(
    options: &LauncherOptions,
    plans: &[UnitPlan],
    runtime_directory: Option<&str>,
) -> Result<Vec<String>, MutationUnitsError> {
    // What: Build the stateless shared command runner.
    // Why: Production Podman calls use the shared program-watching library.
    let mut runner: SharedCommandRunner = SharedCommandRunner;
    // What: Delegate to the injectable entry point with that runner.
    // Why: One implementation handles stand-in and production calls.
    return ensure_unit_images(options, plans, runtime_directory, &mut runner).await;
}
