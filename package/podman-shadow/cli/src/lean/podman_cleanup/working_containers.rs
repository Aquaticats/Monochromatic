//! What:
//! Which Buildah working containers to remove and which to keep,
//! and the removal of the old ones that no running build holds.
//! Why:
//! A build that ended without removing its working container leaves the container holding its image,
//! and `podman ps --external` counts it as a user of that image even though no build runs.
//! A container Podman itself made is not judged here
//! (`stopped_containers.rs` judges those),
//! and neither touched is a young working container,
//! one while a build of this account runs,
//! or one whose build cannot be ruled out.
//! A working container is removed with `podman rm --force` after the build check,
//! because a leftover can stay mounted after its build ended,
//! and Podman's plain `rm` refuses a mounted container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function removeWorkingContainers(api: PodmanApi, containers: Container[], graceSeconds: number, now: number, dryRun: boolean, deadline: Deadline, log: string[]): WorkingContainersOutcome
//! ```

/// Why a thing stays.
use super::kept::KeepCause;
/// Why a thing stays,
/// with its id.
use super::kept::Kept;
/// The cleanup's interface and container rows.
use super::podman_api::{
    Container,
    PodmanApi,
};
/// The cleanup's log writer.
use crate::lean::podman_cleanup::emit;
/// The run's deadline.
use monochromatic_old_leftover_removal::deadline::Deadline;

/// What one pass over the working containers did.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WorkingContainersOutcome {
    /// Working container ids removed or that would be.
    pub removed: Vec<String>,
    /// Working container ids kept,
    /// with the reason of each.
    pub kept: Vec<Kept>,
    /// Failures.
    pub failures: Vec<String>,
    /// Whether the run's deadline stopped the loop with old working containers still to judge.
    pub cut: bool,
}

/// What:
/// `pub fn remove_working_containers(api: &dyn PodmanApi, containers: &[Container], grace_seconds: i64, now: i64, dry_run: bool, deadline: &Deadline, log: &mut Vec<String>) -> WorkingContainersOutcome`
/// removes every working container older than `grace_seconds` when no build of this account is running,
/// and keeps every other container.
/// Why:
/// The container list is Podman's answer for all containers,
/// and a working container this pass removed must no longer count as a user of its image.
/// A dry run makes the same promise as the real pass without asking Podman to remove anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removeWorkingContainers(api: PodmanApi, containers: Container[], graceSeconds: number, now: number, dryRun: boolean, deadline: Deadline, log: string[]): WorkingContainersOutcome
/// ```
pub fn remove_working_containers(
    api: &dyn PodmanApi,
    containers: &[Container],
    grace_seconds: i64,
    now: i64,
    dry_run: bool,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> WorkingContainersOutcome {
    let mut outcome: WorkingContainersOutcome = WorkingContainersOutcome::default();
    let mut old: Vec<&Container> = Vec::new();
    for container in containers {
        // What: `is_working_container()` tells a Buildah working container from a container Podman made or another tool stored.
        // Why: only working containers are judged here; Podman's own containers are judged by their end in `stopped_containers.rs`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!container.isWorkingContainer()) continue;
        // ```
        if !container.is_working_container() {
            continue;
        }
        let age: i64 = now - container.created;
        if age <= grace_seconds {
            outcome.kept.push((
                container.id.clone(),
                KeepCause::WithinADay,
                format!("created {age} s ago, within the grace period of {grace_seconds} s"),
            ));
            continue;
        }
        old.push(container);
    }
    if old.is_empty() {
        return outcome;
    }
    // What: `deadline.passed()` before the build scan keeps every old container and marks the pass cut.
    // Why: a scan the deadline stopped cannot show that no build runs, so the containers stay for the next pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (deadline.passed()) { outcome.cut = true; for (const c of old) outcome.kept.push([c.id, "the run's deadline passed before the build check"]); return outcome; }
    // ```
    if deadline.passed() {
        outcome.cut = true;
        for container in old {
            outcome.kept.push((
                container.id.clone(),
                KeepCause::Deadline,
                String::from("the run's deadline passed before the build check"),
            ));
        }
        return outcome;
    }
    // What: `api.builds_running(deadline)` answers whether a build of this account is running now.
    // Why: any running build keeps every old working container,
    // and an answer that could not be read keeps them too: when that cannot be known, the container stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let builds: boolean;
    // try { builds = api.buildsRunning(deadline); } catch (error) { for (const c of old) outcome.kept.push([c.id, `cannot tell whether a build of this account is running (${error}), so the container stays`]); return outcome; }
    // if (builds) { ... keep all old ...; return outcome; }
    // ```
    match api.builds_running(deadline) {
        Ok(false) => {}
        Ok(true) => {
            for container in old {
                let reason: String = String::from(
                    "a build of this account is running, so its working container cannot be told apart and stays",
                );
                emit(
                    log,
                    format!("keeping working container {}: {reason}", container.id),
                );
                outcome
                    .kept
                    .push((container.id.clone(), KeepCause::BuildRunning, reason));
            }
            return outcome;
        }
        Err(reason) => {
            for container in old {
                let why: String = format!(
                    "cannot tell whether a build of this account is running ({reason}), so the container stays"
                );
                emit(
                    log,
                    format!("keeping working container {}: {why}", container.id),
                );
                outcome
                    .kept
                    .push((container.id.clone(), KeepCause::BuildRunning, why));
            }
            return outcome;
        }
    }
    let listed: usize = containers.len();
    for container in old {
        if deadline.passed() {
            outcome.cut = true;
            outcome.kept.push((
                container.id.clone(),
                KeepCause::Deadline,
                String::from("the run's deadline passed before its removal started"),
            ));
            continue;
        }
        let age: i64 = now - container.created;
        let proof: String = format!(
            "podman listed {listed} containers, this one is state {} with command {}, created {age} s ago (older than {grace_seconds} s), and no build of this account is running",
            container.state,
            container.command.join(" ")
        );
        emit(
            log,
            format!(
                "{} working container {} (image {}): {proof}",
                if dry_run { "would remove" } else { "removing" },
                container.id,
                container.image_id
            ),
        );
        if dry_run {
            outcome.removed.push(container.id.clone());
            continue;
        }
        match api.remove_container(&container.id) {
            Ok(()) => outcome.removed.push(container.id.clone()),
            Err(reason) => {
                let why: String = format!("Podman did not remove it: {reason}");
                emit(
                    log,
                    format!("keeping working container {}: {why}", container.id),
                );
                // What: a refusal because the container is mounted or in use keeps it without a failure.
                // Why: a build can start between the scan and the removal, and Podman's own refusal then protects its container.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!reason.includes('mounted') && !reason.includes('in use')) outcome.failures.push(`${reason}`);
                // ```
                if !reason.contains("mounted") && !reason.contains("in use") {
                    outcome
                        .failures
                        .push(format!("podman rm --force {}: {reason}", container.id));
                }
                outcome
                    .kept
                    .push((container.id.clone(), KeepCause::Refused, why));
            }
        }
    }
    return outcome;
}
