//! What:
//! The removal of container images and volumes that nothing uses and the repository's current sources do not name,
//! after the grace period.
//! Why:
//! Test and build tasks leave an image per run (3462 images of 391.6 GB and 33 volumes of 87.6 GB on 2026-11-04,
//! `doc/planning/lean-build-dirs.md`),
//! and Podman never removes them.
//! The owner's answer ("Podman images,
//! volumes (Recommended)"):
//! remove images and volumes no container uses and no current image tag of this repository names,
//! each after the grace period,
//! as the user and never as root.
//! A container in any state uses its image,
//! so an image a container holds is kept (a person decides about containers),
//! except for a Buildah working container of a build that ended:
//! one past the grace period that no running build of this account holds is removed with `podman rm --force`,
//! because a leftover can stay mounted after its build ended,
//! and it then stops counting as a user of its image.
//! A Buildah working container holds its image too and is invisible to `podman ps --all`,
//! which needs `--external` to list it (measured 2026-11-08,
//! `lean_podman_real.rs`).
//! A working container stays when it is young,
//! when a build of this account is running,
//! or when that cannot be told,
//! and a container Podman itself made is never touched whatever its state.
//! The newest image of each repository is kept as the repository's current one.
//! Images and volumes are still asked for plainly (never with `--force`),
//! so Podman itself refuses an image a container started in the meantime.
//! The removal loop stops at the run's deadline before it starts another removal,
//! so the mechanism is bounded by the run like every other one.
//! Each judged image is asked for by every tag it carries,
//! because Podman refuses an image with more than one tag by id;
//! Removing one image also removes the untagged parents only it referenced,
//! so a judged image can be gone when the pass comes to it:
//! `podman image exists` answers that,
//! and such an image is counted in the summary and in no line of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function cleanPodman(api: PodmanApi, references: Set<string>, graceSeconds: number, now: number, dryRun: boolean, log: string[]): PodmanOutcome
//! ```
//!
//! The cleanup's parts are one file each:
//! what it asks of Podman and what it did (`podman_api.rs`),
//! the one refusal of a removal it reads by its words (`refusals.rs`),
//! the five questions the judgement asks (`image_checks.rs`),
//! and the two judgements (`judgement.rs`).

/// The run's deadline,
/// which the removal loop obeys like every other mechanism.
use crate::lean_identity::Deadline;
/// The streaming log line.
use crate::lean_run_report::emit;
/// The writer of a time a person reads.
use crate::time_text::format_iso_millis;
/// The set the current sources' words are held in.
use std::collections::HashSet;

/// The five questions the judgement asks of Podman's lists.
mod image_checks;
/// Which images and dangling volumes to remove.
mod judgement;
/// What the cleanup asks of Podman and what it did.
mod podman_api;
/// The words Podman refuses a held image with.
mod refusals;
/// Whether a build of this account is running.
mod running_builds;
/// Which working containers to remove and which to keep.
mod working_containers;

/// Re-exports the two judgements.
pub use self::judgement::{
    judge_images,
    judge_volumes,
};
/// Re-exports what the cleanup asks of Podman and what it did.
pub use self::podman_api::{
    Container,
    Image,
    PodmanApi,
    PodmanOutcome,
    Volume,
};
/// Re-exports the words Podman refuses a held image with.
pub use self::refusals::IN_USE;
/// Re-exports the question whether a build of this account is running.
pub use self::running_builds::builds_running;
/// Re-exports the working-container removal.
pub use self::working_containers::remove_working_containers;

/// What:
/// `pub fn image_references(rows: &[&Image], id: &str) -> Vec<String>` is what Podman is asked to remove for one image:
/// every `repository:tag` it carries,
/// or its id when it carries none.
/// Why:
/// Podman refuses an image with more than one tag by id ("unable to delete image ... by ID with more than one tag"),
/// and untags rather than deletes while another tag of it remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function imageReferences(rows: Image[], id: string): string[]
/// ```
pub fn image_references(
    rows: &[&Image],
    id: &str,
) -> Vec<String> {
    let mut references: Vec<String> = Vec::new();
    for row in rows {
        if row.repository == "<none>" || row.tag == "<none>" {
            continue;
        }
        let reference: String = format!("{}:{}", row.repository, row.tag);
        if !references.contains(&reference) {
            references.push(reference);
        }
    }
    if references.is_empty() {
        references.push(id.to_string());
    }
    return references;
}

/// What:
/// `pub fn clean_podman(api: &dyn PodmanApi, references: &HashSet<String>, grace_seconds: i64, now: i64, dry_run: bool, deadline: &Deadline, log: &mut Vec<String>) -> PodmanOutcome`
/// removes what the judgements allow,
/// and stops starting removals once the run's deadline has passed.
/// Why:
/// Every removed id has a log line with the proof it was judged on.
/// One deadline covers the whole run,
/// and a removal started after it is a call the run never promised to make:
/// each `podman rmi` has its own limit of minutes,
/// so a loop that never looks at the deadline runs for the image count times that limit.
/// A removal already begun is allowed to finish,
/// because Podman is asked plainly and a call cut in the middle leaves its own storage part done;
/// the loop checks before each one,
/// reports that it was cut,
/// and the next run judges the rest again from Podman's own lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cleanPodman(api: PodmanApi, refs: Set<string>, graceSeconds: number, now: number, dryRun: boolean, deadline: Deadline, log: string[]): PodmanOutcome
/// ```
pub fn clean_podman(
    api: &dyn PodmanApi,
    references: &HashSet<String>,
    grace_seconds: i64,
    now: i64,
    dry_run: bool,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> PodmanOutcome {
    let mut outcome: PodmanOutcome = PodmanOutcome::default();
    match (api.images(), api.containers()) {
        (Ok(images), Ok(containers)) => {
            outcome.images_listed = true;
            let containers_outcome = remove_working_containers(
                api,
                &containers,
                grace_seconds,
                now,
                dry_run,
                deadline,
                log,
            );
            outcome.containers = containers_outcome.removed;
            outcome.kept_containers = containers_outcome.kept;
            outcome.failures.extend(containers_outcome.failures);
            outcome.cut = containers_outcome.cut;
            let mut container_images: Vec<String> = Vec::new();
            for container in &containers {
                if outcome.containers.contains(&container.id) {
                    continue;
                }
                container_images.push(container.image_id.clone());
            }
            let (remove, keep) =
                judge_images(&images, &container_images, references, grace_seconds, now);
            outcome.kept_images = keep;
            // What: a `HashSet` holds each value once, so after every row's id went in its `len` is the number of images.
            // Why: one image has one row per tag, and the summary's numbers have to add up to the images listed, counted apart from
            // what the judgement answered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // outcome.listedImages = new Set(images.map((row) => row.id)).size;
            // ```
            let mut listed: HashSet<&str> = HashSet::new();
            for row in &images {
                listed.insert(row.id.as_str());
            }
            outcome.listed_images = listed.len();
            let proof: String = format!(
                "podman listed {} image rows and {} containers (any state); none of the containers that remain uses it, no current source names a tag of it, it is not the newest of its repository, and it is older than {grace_seconds} s",
                images.len(),
                containers.len()
            );
            for id in remove {
                // What: `deadline.passed()` stops the loop before another removal is started.
                // Why: a removal already begun is allowed to finish, so the check is here and not inside the call: a `podman rmi` cut
                // in the middle leaves Podman's own storage part done, and the next run judges the rest from Podman's lists.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (deadline.passed()) { outcome.cut = true; break; }
                // ```
                // An image the loop did not come to is still one of the listed ones, so it is counted as kept.
                if deadline.passed() {
                    outcome.cut = true;
                    outcome.kept_images.push((
                        id,
                        String::from("the run's deadline passed before this run came to it"),
                    ));
                    continue;
                }
                // What: `match` takes the three answers of the question one by one:
                // `Ok(false)` is "there is no such image", `Ok(true)` that there is, `Err` that Podman could not tell.
                // Why: removing a child removes its untagged parents, so many judged images are gone by now.
                // Nothing is left of one to keep or to remove, and it gets no line, only its place in the summary's count.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // try { if (!api.imageExists(id)) { outcome.gone.push(id); continue; } } catch (reason) { keep(id, reason); continue; }
                // ```
                match api.image_exists(&id) {
                    Ok(true) => {}
                    Ok(false) => {
                        outcome.gone_images.push(id);
                        continue;
                    }
                    Err(reason) => {
                        let why: String =
                            format!("whether it still exists could not be asked: {reason}");
                        emit(log, format!("keeping image {id}: {why}"));
                        outcome.kept_images.push((id, why));
                        continue;
                    }
                }
                let mut rows: Vec<&Image> = Vec::new();
                for row in &images {
                    if row.id == id {
                        rows.push(row);
                    }
                }
                let named: Vec<String> = image_references(&rows, &id);
                // What: the second question is asked before any line is printed, and a dry run asks it too.
                // Why: the line used to say `removing` before the tag was asked again, so a real pass printed "removing" and then
                // "keeping", and a dry run printed "would remove" without asking at all
                // (Low 7 of the alpha.21 read).
                // The question is one `podman image inspect`, which reads and changes nothing, so a dry run can ask it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const answers = named.map((reference) => api.imageIdOf(reference));
                // ```
                //
                // What: `still_naming` is the references that name the judged image now, `moved` the first that names another,
                // `gone` the first that names none, and `unaskable` the first that could not be asked.
                // Why: the listing may be up to `LIST_LIMIT` old, and `rmi repo:tag` removes whatever that tag names at the
                // moment it runs, which a build can have moved to a fresh image (Low 9 of the alpha.20 read).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const stillNaming = [], moved = [], gone = [], unaskable = [];
                // for (const reference of named) { const answer = api.imageIdOf(reference); ... }
                // ```
                let mut still_naming: Vec<String> = Vec::new();
                let mut moved: Option<String> = None;
                let mut gone: Option<String> = None;
                let mut unaskable: Option<String> = None;
                for reference in &named {
                    match api.image_id_of(reference) {
                        Ok(Some(names)) if names == id => still_naming.push(reference.clone()),
                        Ok(Some(other)) => {
                            if moved.is_none() {
                                moved = Some(format!(
                                    "the reference {reference} now names the image {other}, not the judged {id}"
                                ));
                            }
                        }
                        Ok(None) => {
                            if gone.is_none() {
                                gone =
                                    Some(format!("the reference {reference} names no image now"));
                            }
                        }
                        Err(reason) => {
                            if unaskable.is_none() {
                                unaskable = Some(format!(
                                    "the reference {reference} could not be asked again: {reason}"
                                ));
                            }
                        }
                    }
                }
                if unaskable.is_some() || moved.is_some() || still_naming.is_empty() {
                    // What: `== Ok(false)` is true only for the answer "there is no such image".
                    // Why: another program can have removed it since the first question, and then nothing is kept.
                    // Every other answer leaves the image kept for the reason already found.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (stillExists(id) === false) { outcome.gone.push(id); continue; }
                    // ```
                    if api.image_exists(&id) == Ok(false) {
                        outcome.gone_images.push(id);
                        continue;
                    }
                    // What: `or` takes the first of the three that holds a text, and `unwrap_or` takes the text out, or the fallback
                    // when none does.
                    // Why: a question that failed or a moved tag says more than a tag that names nothing.
                    // The fallback cannot be reached, because at least one reference is always asked.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const why = unaskable ?? moved ?? gone ?? 'no reference names it';
                    // ```
                    let why: String = unaskable
                        .or(moved)
                        .or(gone)
                        .unwrap_or(String::from("no reference names it"));
                    emit(log, format!("keeping image {id}: {why}"));
                    outcome.kept_images.push((id, why));
                    continue;
                }
                let remaining: Vec<String> = still_naming;
                // What: the line that names the removal is printed once every reference still names the judged image.
                // Why: a line that says "removing" and then keeps the image reads as two removals' worth of work undone, and a dry
                // run's line is the promise the real pass keeps (Low 7 of the alpha.21 read).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // emit(`${dryRun ? 'would remove' : 'removing'} image ${id} (${remaining.join(' ')}): ${proof}`);
                // if (dryRun) { outcome.images.push(id); continue; }
                // ```
                emit(
                    log,
                    format!(
                        "{} image {id} ({}): {proof}",
                        if dry_run { "would remove" } else { "removing" },
                        remaining.join(" ")
                    ),
                );
                if dry_run {
                    outcome.images.push(id);
                    continue;
                }
                match api.remove_image(&remaining) {
                    Ok(()) => outcome.images.push(id),
                    // What: the same question decides what a refused removal left behind.
                    // Why: an image that went between the question and the removal is gone, whatever words the refusal had.
                    // One that is still there, or that cannot be asked about, is kept with Podman's reason.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (stillExists(id) === false) outcome.gone.push(id); else if (reason.includes(IN_USE)) keep(...); else { fail(...); keep(...) }
                    // ```
                    Err(reason) => {
                        if api.image_exists(&id) == Ok(false) {
                            outcome.gone_images.push(id);
                        } else if reason.contains(IN_USE) {
                            emit(log, format!("keeping image {id}: {reason}"));
                            outcome
                                .kept_images
                                .push((id, format!("a container holds it: {reason}")));
                        } else {
                            let failure: String =
                                format!("podman rmi {}: {reason}", remaining.join(" "));
                            outcome.kept_images.push((id, failure.clone()));
                            outcome.failures.push(failure);
                        }
                    }
                }
            }
        }
        (Err(reason), _) | (_, Err(reason)) => outcome.failures.push(format!(
            "podman could not list images or containers, so no image was judged: {reason}"
        )),
    }
    match api.dangling_volumes() {
        Ok(volumes) => {
            outcome.volumes_listed = true;
            let (remove, keep) = judge_volumes(&volumes, references, grace_seconds, now);
            outcome.kept_volumes = keep;
            for name in remove {
                if deadline.passed() {
                    outcome.cut = true;
                    break;
                }
                let created: i64 = created_of(&volumes, &name);
                // What: the volume's creation time as a person reads it, and the words that say creation and not last use is what
                // was read.
                // Why: a volume's age is its creation, so a data volume an occasional `--rm` container uses looks dangling between
                // runs and its line must say so (Medium 4 of the alpha.20 read).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const when = formatIsoMillis(created * 1000);
                // ```
                let when: String = format_iso_millis(created * 1_000);
                emit(
                    log,
                    format!(
                        "{} volume {name}: podman reports it dangling (no container in any state mounts it), no current source names it, and it was created {when}, longer than {grace_seconds} s ago; what was read is when it was created, never when anything last used it",
                        if dry_run { "would remove" } else { "removing" }
                    ),
                );
                if dry_run {
                    outcome.volumes.push(name);
                    continue;
                }
                match api.remove_volume(&name) {
                    Ok(()) => outcome.volumes.push(name),
                    Err(reason) => outcome
                        .failures
                        .push(format!("podman volume rm {name}: {reason}")),
                }
            }
        }
        Err(reason) => outcome.failures.push(format!(
            "podman could not list volumes, so no volume was judged: {reason}"
        )),
    }
    return outcome;
}

/// What:
/// `fn created_of(volumes: &[Volume], name: &str) -> i64` is the creation time of the volume of that name,
/// and zero when the list holds none,
/// which cannot happen to a name the judgement took from that same list.
/// Why:
/// The judgement answers names,
/// and the line a reader sees must name the age it was judged on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const createdOf = (volumes: Volume[], name: string): number => volumes.find((one) => one.name === name)?.created ?? 0;
/// ```
fn created_of(
    volumes: &[Volume],
    name: &str,
) -> i64 {
    for volume in volumes {
        if volume.name == name {
            return volume.created;
        }
    }
    return 0;
}

/// The tests of the Podman cleanup.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_podman_cleanup_tests.rs"]
mod lean_podman_cleanup_tests;

/// The tests of what goes after a day:
/// images that carry no name,
/// and working containers of builds that ended.
#[cfg(test)]
#[path = "lean_podman_nameless_tests.rs"]
mod lean_podman_nameless_tests;
