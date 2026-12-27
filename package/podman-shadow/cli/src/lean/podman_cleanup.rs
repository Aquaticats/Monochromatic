//! What:
//! The removal of stopped containers,
//! and of container images,
//! working containers and volumes that nothing uses and the repository's current sources do not name,
//! each after its age.
//! Why:
//! Test and build tasks leave an image per run (3462 images of 391.6 GB and 33 volumes of 87.6 GB on 2026-11-04,
//! `doc/planning/lean-build-dirs.md`),
//! and Podman never removes them.
//! The owner's answer ("Podman images,
//! volumes (Recommended)"):
//! remove images and volumes no container uses and no current image tag of this repository names,
//! each after the grace period,
//! as the user and never as root.
//! Since 2026-12-24 an image with no name and a working container go after the day of the build folders
//! (`BUILD_LEFTOVER_AGE_SECONDS`) instead,
//! and while free room is below that step's bound the images with no name go before the day too,
//! oldest first;
//! a named image and a volume keep the grace period.
//! No image is removed while a build of this account runs or cannot be ruled out,
//! and an image with no name that another one that stays is built on is not asked for.
//! A container in any state uses its image,
//! so an image a container holds is kept until the container is gone:
//! a stopped one that this pass removes,
//! or a Buildah working container of a build that ended:
//! one older than the day that no running build of this account holds is removed with `podman rm --force`,
//! because a leftover can stay mounted after its build ended,
//! and it then stops counting as a user of its image.
//! A Buildah working container holds its image too and is invisible to `podman ps --all`,
//! which needs `--external` to list it (measured 2026-11-08,
//! `podman_real.rs`).
//! A working container stays when it is young,
//! when a build of this account is running,
//! or when that cannot be told.
//! A container Podman itself made goes once it was started,
//! has ended and its end is older than the grace period,
//! by a plain `podman rm`
//! (`stopped_containers.rs`);
//! one that runs,
//! is paused or was never started is not touched.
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
//! the two judgements (`judgement.rs`),
//! who is built on whom (`listing_tree.rs`),
//! why a thing stays (`kept.rs`),
//! the two removals of containers (`working_containers.rs`,
//! `stopped_containers.rs`),
//! the state of the image removals (`image_pass.rs`),
//! the removal of one image (`removal_of_one_image.rs`),
//! of the judged ones (`image_removal.rs`) and of those room asks for (`removal_for_room.rs`),
//! and the summary (`report.rs`).

/// The bar a working container is weighed against.
use crate::lean::age_bars::BUILD_LEFTOVER_AGE_SECONDS;
/// The streaming log line.
use crate::lean::report_lines::emit;
/// The run's deadline,
/// which the removal loop obeys like every other mechanism.
use monochromatic_old_leftover_removal::deadline::Deadline;
/// The writer of a time a person reads.
use monochromatic_old_leftover_removal::time_stamps::format_iso_millis;
/// The set the current sources' words are held in.
use std::collections::HashSet;

/// The five questions the judgement asks of Podman's lists.
mod image_checks;
/// What the removals of one pass share.
mod image_pass;
/// The removal of the judged images.
mod image_removal;
/// Which images and dangling volumes to remove.
mod judgement;
/// Why a listed thing stays.
mod kept;
/// Who is built on whom among the listed images.
mod listing_tree;
/// What the cleanup asks of Podman and what it did.
mod podman_api;
/// The words Podman refuses a held image with.
mod refusals;
/// The removal of images while room is short.
mod removal_for_room;
/// The removal of one image.
mod removal_of_one_image;
/// The lines a pass ends with.
mod report;
/// Whether a build of this account is running.
mod running_builds;
/// Which stopped containers to remove and which to keep.
mod stopped_containers;
/// Which working containers to remove and which to keep.
mod working_containers;

/// Imports the removal of the judged images.
use self::image_pass::ImagePass;
/// Re-exports the two judgements.
pub use self::judgement::{
    ImageJudgement,
    judge_images,
    judge_images_with,
    judge_volumes,
    judge_volumes_with,
};
/// Re-exports why a listed thing stays.
pub use self::kept::{
    KeepCause,
    Kept,
};
/// Re-exports what the cleanup asks of Podman and what it did.
pub use self::podman_api::{
    Container,
    ContainerNow,
    Image,
    PodmanApi,
    PodmanOutcome,
    Volume,
};
/// Re-exports the words Podman refuses a held image with.
pub use self::refusals::IN_USE;
/// Re-exports the summary of a pass.
pub use self::report::summary_lines;
/// Re-exports the question whether a build of this account is running.
pub use self::running_builds::{
    builds_running,
    process_ended,
};
/// Re-exports the stopped-container removal.
pub use self::stopped_containers::remove_stopped_containers;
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
/// a working container and an image with no name after the day of the build folders (`BUILD_LEFTOVER_AGE_SECONDS`),
/// a named image,
/// a volume and a stopped container (counted from its end) after `grace_seconds`,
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
    return clean_podman_with(
        api,
        references,
        None,
        grace_seconds,
        now,
        dry_run,
        deadline,
        log,
    );
}

/// What:
/// `pub fn clean_podman_with(api, references, keep_all_named, grace_seconds, now, dry_run, deadline, log)` is
/// `clean_podman` with the reason a pass keeps every named image and volume.
/// Why:
/// A pass with no remembered checkout,
/// or with one it cannot read,
/// keeps every named image and volume while it still removes what is unnamed or ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cleanPodmanWith(api: PodmanApi, refs: Set<string>, keepAllNamed: KeepCause | undefined, graceSeconds: number, now: number, dryRun: boolean, deadline: Deadline, log: string[]): PodmanOutcome
/// ```
pub fn clean_podman_with(
    api: &dyn PodmanApi,
    references: &HashSet<String>,
    keep_all_named: Option<KeepCause>,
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
            // A working container goes after the day of the build folders, not after the grace period.
            let containers_outcome = remove_working_containers(
                api,
                &containers,
                BUILD_LEFTOVER_AGE_SECONDS,
                now,
                dry_run,
                deadline,
                log,
            );
            outcome.containers = containers_outcome.removed;
            outcome.kept_containers = containers_outcome.kept;
            outcome.failures.extend(containers_outcome.failures);
            outcome.cut = containers_outcome.cut;
            // A stopped container goes the grace period after it ended, judged from the same listing.
            let stopped_outcome = remove_stopped_containers(
                api,
                &containers,
                grace_seconds,
                now,
                dry_run,
                deadline,
                log,
            );
            outcome.stopped = stopped_outcome.removed;
            outcome.kept_stopped = stopped_outcome.kept;
            outcome.failures.extend(stopped_outcome.failures);
            outcome.cut = outcome.cut || stopped_outcome.cut;
            let mut container_images: Vec<String> = Vec::new();
            for container in &containers {
                if outcome.containers.contains(&container.id)
                    || outcome.stopped.contains(&container.id)
                {
                    continue;
                }
                container_images.push(container.image_id.clone());
            }
            let mut judged = judge_images_with(
                &images,
                &container_images,
                references,
                keep_all_named,
                grace_seconds,
                now,
            );
            outcome.kept_images = std::mem::take(&mut judged.keep);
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
            let mut pass: ImagePass = ImagePass {
                api,
                images: &images,
                containers: containers.len(),
                grace_seconds,
                now,
                dry_run,
                deadline,
                log,
                outcome: &mut outcome,
                held_by_builds: None,
            };
            pass.remove_judged(judged);
        }
        (Err(reason), _) | (_, Err(reason)) => outcome.failures.push(format!(
            "podman could not list images or containers, so no image was judged: {reason}"
        )),
    }
    match api.dangling_volumes() {
        Ok(mut volumes) => {
            outcome.volumes_listed = true;
            // What: in a dry run no container was removed, so Podman still counts the volumes of the ones named for removal
            // as mounted; `append` moves those that only they mount onto the list to judge.
            // Why: a real pass lists the volumes after its removals and judges these too, and a dry run has to say so.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (dryRun) volumes.push(...freedWithTheirContainers(api, gone));
            // ```
            if dry_run {
                volumes.append(&mut freed_with_their_containers(api, &mut outcome));
            }
            let (remove, keep) =
                judge_volumes_with(&volumes, references, keep_all_named, grace_seconds, now);
            outcome.kept_volumes = keep;
            for name in remove {
                if deadline.passed() {
                    outcome.cut = true;
                    outcome.kept_volumes.push((
                        name,
                        KeepCause::Deadline,
                        String::from("the run's deadline passed before this run came to it"),
                    ));
                    continue;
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
                        "{} volume {name}: no container in any state that stays mounts it, no current source names it, and it was created {when}, longer than {grace_seconds} s ago; what was read is when it was created, never when anything last used it",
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
///     `fn freed_with_their_containers(api, outcome) -> Vec<Volume>` is the volumes mounted by at least one container and
///     only by containers this pass would remove;
///     a question Podman did not answer goes into `outcome.failures`.
///     `&mut PodmanOutcome` lends the outcome to be added to.
/// Why:
///     Removing those containers leaves the volumes without a user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freedWithTheirContainers(api: PodmanApi, outcome: PodmanOutcome): Volume[]
/// ```
fn freed_with_their_containers(
    api: &dyn PodmanApi,
    outcome: &mut PodmanOutcome,
) -> Vec<Volume> {
    let mut freed: Vec<Volume> = Vec::new();
    // What: `is_empty()` is a list with nothing in it.
    // Why: with no container to remove nothing can become free, and Podman is not asked.
    if outcome.stopped.is_empty() && outcome.containers.is_empty() {
        return freed;
    }
    let volumes: Vec<Volume> = match api.all_volumes() {
        Ok(found) => found,
        Err(reason) => {
            outcome.failures.push(format!(
                "podman could not list all volumes, so the volumes that would become free with their containers are not named: {reason}"
            ));
            return freed;
        }
    };
    for volume in volumes {
        let users: Vec<Container> = match api.volume_users(&volume.name) {
            Ok(found) => found,
            Err(reason) => {
                outcome.failures.push(format!(
                    "podman could not say which containers mount volume {}: {reason}",
                    volume.name
                ));
                continue;
            }
        };
        // What: `all(..)` is true when every user's id is among the containers to be removed.
        // Why: one user that stays keeps the volume mounted.
        let every_user_goes: bool = users.iter().all(|user| {
            return outcome.stopped.contains(&user.id) || outcome.containers.contains(&user.id);
        });
        // A volume with no user is dangling already and is on the list to judge.
        if !users.is_empty() && every_user_goes {
            freed.push(volume);
        }
    }
    return freed;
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
#[path = "podman_cleanup_tests.rs"]
mod podman_cleanup_tests;

/// The tests of what goes after a day:
/// images that carry no name,
/// and working containers of builds that ended.
#[cfg(test)]
#[path = "podman_nameless_tests.rs"]
mod podman_nameless_tests;

/// The tests of which stopped containers go.
#[cfg(test)]
#[path = "podman_stopped_tests.rs"]
mod podman_stopped_tests;
