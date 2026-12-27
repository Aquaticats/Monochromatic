//! What:
//! Which containers Podman made to remove once they have ended and which to keep,
//! and the removal of the ones that ended longer ago than the grace period.
//! Why:
//! A container that was started and has ended holds its image and its own files until somebody removes it,
//! and nothing else removes it
//! (the owner's answer of 2026-12-24:
//! "A:
//! Seven days after they ended",
//! for every stopped container,
//! also one this repository did not make).
//!
//! What Podman calls each state,
//! and what happens to a container in it
//! (`libpod/define/containerstate.go` of Podman 6.2.1,
//! the text `podman ps --format json` and `podman container inspect` both print):
//! `exited` and `stopped` were started and have ended,
//! and are the only two that are judged by age;
//! `running`,
//! `paused`,
//! `stopping` and `removing` are in use;
//! `created` (made,
//! never started) and `initialized` (handed to the runtime,
//! not started) have not run;
//! every other word keeps the container.
//! Podman has no state called restarting:
//! a container its restart policy starts again is `running`,
//! and between two runs it is `exited` with a new end.
//!
//! The end is the `ExitedAt` of the listing,
//! and it counts only while the listing's `Exited` is true.
//! Podman keeps the end of an earlier run when it starts a container again and only clears `Exited`
//! (`init` in `libpod/container_internal.go`),
//! so a container the computer restarted under is `exited` with an end that is not the end of its last run.
//!
//! Each removal is a plain `podman rm`,
//! never `--force`,
//! after the state,
//! the start and the end are asked again,
//! so Podman itself refuses a container that runs by then.
//! What that leaves open is a container that is started and ends again between the question and the removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function removeStoppedContainers(api: PodmanApi, containers: Container[], graceSeconds: number, now: number, dryRun: boolean, deadline: Deadline, log: string[]): StoppedContainersOutcome
//! ```

/// Import why a thing stays.
/// What:
///     `KeepCause` is a fixed list of kinds of reason (an `enum`),
///     and `Kept` is a triple of an id,
///     one of those kinds and a sentence.
///     `super::` means "the folder module this file is in".
/// Why:
///     The summary counts the kept containers by kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeepCause, Kept } from './kept';
/// ```
use super::kept::{
    KeepCause,
    Kept,
};
/// Import the listed container row and what this module asks of Podman.
/// What:
///     `Container` is one row of the listing,
///     `ContainerNow` what Podman says about one container at this moment,
///     and `PodmanApi` the interface both come from
///     (a `trait`).
/// Why:
///     The tests hand in a Podman made of lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Container, ContainerNow, PodmanApi } from './podman_api';
/// ```
use super::podman_api::{
    Container,
    ContainerNow,
    PodmanApi,
};
/// Import the two refusals of a removal that are expected.
/// What:
///     Two fixed texts Podman puts in the sentence it refuses with.
/// Why:
///     Either one keeps the container without a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEPENDENTS_REFUSAL, RUNNING_REFUSAL } from './refusals';
/// ```
use super::refusals::{
    DEPENDENTS_REFUSAL,
    RUNNING_REFUSAL,
};
/// Import the cleanup's log writer.
/// What:
///     `emit` prints one line at once and keeps it in the list of lines.
/// Why:
///     Each removal is said before it happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { emit } from '../lean_run_report';
/// ```
use crate::lean::report_lines::emit;
/// Import the run's deadline.
/// What:
///     `Deadline` is the moment the whole run has to end by.
/// Why:
///     No removal starts after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Deadline } from '../lean_identity';
/// ```
use monochromatic_old_leftover_removal::deadline::Deadline;
/// Import the writer of a size a person reads.
/// What:
///     `gib` writes a number of bytes as gibibytes.
/// Why:
///     The line of a removed container names its size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gib } from '../lean_run_report';
/// ```
use monochromatic_old_leftover_removal::free_room::gib;
/// Import the writer of a moment a person reads.
/// What:
///     `format_iso_millis` writes milliseconds since 1970 as an ISO 8601 time.
/// Why:
///     The line of a removed container names when it ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const formatIsoMillis = (millis: number): string => new Date(millis).toISOString();
/// ```
use monochromatic_old_leftover_removal::time_stamps::format_iso_millis;

/// What:
///     `struct StoppedContainersOutcome { ... }` is a record of what one pass did.
///     `Vec<String>` is a growable list of owned texts
///     (`&str`,
///     its sibling,
///     is a borrowed text),
///     and `bool` is true or false.
///     `#[derive(...)]` writes the usual abilities for the record:
///     copy,
///     print,
///     compare,
///     and an empty starting value.
/// Why:
///     The record owns its texts because it outlives the listing they came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoppedContainersOutcome = { removed: string[]; kept: Kept[]; failures: string[]; cut: boolean };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StoppedContainersOutcome {
    /// Container ids removed or that would be.
    pub removed: Vec<String>,
    /// Container ids kept,
    /// with the reason of each.
    pub kept: Vec<Kept>,
    /// Failures.
    pub failures: Vec<String>,
    /// Whether the run's deadline stopped the loop with old containers still to judge.
    pub cut: bool,
}

/// What:
///     `fn has_ended(state: &str) -> bool` answers whether Podman's word for a state is one of the two ended ones.
///     `&str` is borrowed text:
///     the function only reads it.
///     `eq_ignore_ascii_case` compares two texts without regard to capitals.
/// Why:
///     The listing and the later question are judged by one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasEnded = (state: string): boolean => ['exited', 'stopped'].includes(state.toLowerCase());
/// ```
fn has_ended(state: &str) -> bool {
    // What: a last expression without `;` is what the function answers, and `||` is "or" as in TS.
    // Why: these are the only two words for "was started and has ended".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return state === 'exited' || state === 'stopped';
    // ```
    return state.eq_ignore_ascii_case("exited") || state.eq_ignore_ascii_case("stopped");
}

/// What:
///     `fn kept_for_its_state(state: &str) -> Option<(KeepCause, String)>` is why a container stays for its state alone.
///     `Option<...>` is "a value or nothing":
///     `Some(x)` holds one,
///     `None` is nothing.
///     `(KeepCause, String)` is a pair of the kind of reason and the sentence.
/// Why:
///     Nothing means the container has ended and is judged by its age.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptForItsState(state: string): [KeepCause, string] | undefined
/// ```
fn kept_for_its_state(state: &str) -> Option<(KeepCause, String)> {
    if has_ended(state) {
        // What: `None` is the "nothing" of an `Option`.
        // Why: the state does not keep it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: `to_ascii_lowercase()` makes a new owned copy with small letters, and `match` picks the arm the text equals.
    // `.as_str()` lends that copy as `&str` so it can be compared with literals, `|` means "or" between them,
    // and `_` is the default arm.
    // Why: each of Podman's words gets the reason a person can act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (state.toLowerCase()) { case 'running': /* ... */ }
    // ```
    let (cause, why): (KeepCause, &str) = match state.to_ascii_lowercase().as_str() {
        "running" | "paused" | "stopping" | "removing" => (
            KeepCause::InUse,
            "it is running, paused, stopping or being removed",
        ),
        "created" | "configured" | "initialized" => (
            KeepCause::NeverStarted,
            "it was made and has not been started",
        ),
        _ => (
            KeepCause::UnknownState,
            "its state is one this release does not know",
        ),
    };
    // What: `Some(...)` wraps the pair as "there is a reason", and `format!` builds an owned text from a pattern.
    // Why: the sentence names Podman's own word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [cause, `${why} (state ${state})`];
    // ```
    return Some((cause, format!("{why} (state {state})")));
}

/// What:
///     `fn sort_out(...) -> Vec<(&'a Container, i64)>` goes through the listing and answers the containers old enough to remove,
///     each with its end.
///     `&[Container]` is a borrowed view of a list,
///     `&mut StoppedContainersOutcome` a borrowed record the function may change,
///     `i64` a whole number of 64 bits with a sign (`u64` has none).
///     `'a` is a lifetime:
///     it says the answered references point into `containers` and live no longer than it.
/// Why:
///     Judging is apart from removing,
///     and seconds since 1970 are subtracted from one another,
///     which needs a sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sortOut(containers: Container[], graceSeconds: number, now: number, outcome: Outcome, log: string[]): [Container, number][]
/// ```
fn sort_out<'a>(
    containers: &'a [Container],
    grace_seconds: i64,
    now: i64,
    outcome: &mut StoppedContainersOutcome,
    log: &mut Vec<String>,
) -> Vec<(&'a Container, i64)> {
    // What: `Vec::new()` is an empty growable list, and `mut` lets it change.
    // Why: the containers to remove, and the ids whose end cannot be read, which are said together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const old: [Container, number][] = []; const unread: string[] = [];
    // ```
    let mut old: Vec<(&Container, i64)> = Vec::new();
    let mut unread: Vec<&str> = Vec::new();
    for container in containers {
        // What: `is_external()` is true for a row Podman itself did not make (a build's working container or another tool's).
        // Why: working containers are judged in `working_containers.rs`, and the others stay as they are.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (container.isExternal()) continue;
        // ```
        if container.is_external() {
            continue;
        }
        // What: `if let Some((cause, why)) = ...` runs the block only when there is a value, and names its two parts.
        // `&container.state` lends the text, and `.clone()` makes an owned copy of the id.
        // Why: a container that has not ended is never judged by age.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reason = keptForItsState(container.state); if (reason) { outcome.kept.push([container.id, ...reason]); continue; }
        // ```
        if let Some((cause, why)) = kept_for_its_state(&container.state) {
            outcome.kept.push((container.id.clone(), cause, why));
            continue;
        }
        if container.infra {
            // What: `String::from` makes an owned text from a literal.
            // Why: Podman removes a pod's infra container only with its pod, so asking would fail in every pass.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // outcome.kept.push([container.id, 'pod-infra', '...']);
            // ```
            outcome.kept.push((
                container.id.clone(),
                KeepCause::PodInfra,
                String::from("it is the infra container of a pod, which goes only with its pod"),
            ));
            continue;
        }
        // What: `ended_at()` answers `Some(seconds)` or `None`, and `let ... else` takes the number out or runs the block,
        // which has to leave this turn of the loop.
        // Why: an end that cannot be read keeps the container.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = container.endedAt(); if (end === undefined) { unread.push(container.id); continue; }
        // ```
        let Some(end) = container.ended_at() else {
            unread.push(&container.id);
            outcome.kept.push((
                container.id.clone(),
                KeepCause::EndUnread,
                String::from("Podman records no end of its last run"),
            ));
            continue;
        };
        let age: i64 = now - end;
        if age <= grace_seconds {
            outcome.kept.push((
                container.id.clone(),
                KeepCause::WithinGrace,
                format!("it ended {age} s ago, within the grace period of {grace_seconds} s"),
            ));
            continue;
        }
        old.push((container, end));
    }
    if !unread.is_empty() {
        // What: `join(", ")` glues the ids with commas, and `log` is handed on as the borrowed list it already is.
        // Why: one line for the pass, not one for each.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // emit(log, `keeping stopped containers ...: ${unread.join(', ')}`);
        // ```
        emit(
            log,
            format!(
                "keeping stopped containers whose end cannot be read, because Podman records no end of their last run: {}",
                unread.join(", ")
            ),
        );
    }
    return old;
}

/// What:
///     `fn proof(...) -> String` writes what a removal line says about one container:
///     its name,
///     image,
///     end and size.
///     `&Result<u64, String>` is a borrowed "number of bytes or why there is none":
///     `Ok` holds the number,
///     `Err` the reason.
/// Why:
///     A person reads from the line what went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function proof(container: Container, end: number, size: number | Error): string
/// ```
fn proof(
    container: &Container,
    end: i64,
    size: &Result<u64, String>,
) -> String {
    // What: `match` takes the value out of the `Result`, one arm for each case. `*bytes` reads the number behind the reference.
    // Why: a size Podman did not answer is said as such and keeps nothing: the age alone decides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sizeText = size instanceof Error ? `not answered (${size.message})` : gib(size);
    // ```
    let size_text: String = match size {
        Ok(bytes) => format!("{} ({bytes} bytes)", gib(*bytes)),
        Err(reason) => format!("not answered ({reason})"),
    };
    // What: `end * 1_000` turns seconds into milliseconds; `_` only groups digits.
    // Why: the time writer takes milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `...${new Date(end * 1000).toISOString()}...`;
    // ```
    return format!(
        "name {}, image {} ({}), ended {}, its own files {size_text}",
        container.name,
        container.image_name,
        container.image_id,
        format_iso_millis(end * 1_000)
    );
}

/// What:
///     `fn changed(...) -> Option<String>` asks Podman about one container again
///     and answers why it must stay,
///     or nothing when it is as the listing said.
///     `&dyn PodmanApi` is a borrowed value of any type that has the interface.
/// Why:
///     The listing may be many minutes old,
///     and a container started again since then stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changed(api: PodmanApi, container: Container): string | undefined
/// ```
fn changed(
    api: &dyn PodmanApi,
    container: &Container,
) -> Option<String> {
    let now: ContainerNow = match api.container_now(&container.id) {
        Ok(answer) => answer,
        Err(reason) => {
            return Some(format!("Podman did not answer about it again: {reason}"));
        }
    };
    // What: `!=` compares two values as in TS, and these are numbers.
    // Why: the same ended state with the same start and the same end is the run that was judged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!hasEnded(now.state) || now.started !== container.started || now.finished !== container.finished) return '...';
    // ```
    if !has_ended(&now.state)
        || now.started != container.started
        || now.finished != container.finished
    {
        return Some(format!(
            "it changed since the listing and is now state {}",
            now.state
        ));
    }
    return None;
}

/// What:
///     `pub fn remove_stopped_containers(...) -> StoppedContainersOutcome`
///     removes every container Podman made that ended more than `grace_seconds` ago and keeps every other one.
///     `pub` lets other files call it.
///     `bool` `dry_run` says that nothing is removed.
/// Why:
///     The caller needs the removed ids,
///     because a removed container no longer holds its image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removeStoppedContainers(api: PodmanApi, containers: Container[], graceSeconds: number, now: number, dryRun: boolean, deadline: Deadline, log: string[]): StoppedContainersOutcome
/// ```
pub fn remove_stopped_containers(
    api: &dyn PodmanApi,
    containers: &[Container],
    grace_seconds: i64,
    now: i64,
    dry_run: bool,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> StoppedContainersOutcome {
    // What: `::default()` is the empty record the `derive` line wrote.
    // Why: the pass fills it as it goes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = { removed: [], kept: [], failures: [], cut: false };
    // ```
    let mut outcome: StoppedContainersOutcome = StoppedContainersOutcome::default();
    // What: `&mut outcome` lends the record to be changed; it stays owned here.
    // Why: the judging writes the kept ones into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const old = sortOut(containers, graceSeconds, now, outcome, log);
    // ```
    let old: Vec<(&Container, i64)> = sort_out(containers, grace_seconds, now, &mut outcome, log);
    for (container, end) in old {
        if deadline.passed() {
            outcome.cut = true;
            outcome.kept.push((
                container.id.clone(),
                KeepCause::Deadline,
                String::from("the run's deadline passed before its removal started"),
            ));
            continue;
        }
        // The size is asked first, because Podman walks the container's files for it,
        // so that the question about the state stands right before the removal.
        let size: Result<u64, String> = api.container_size(&container.id);
        if let Some(why) = changed(api, container) {
            emit(
                log,
                format!("keeping stopped container {}: {why}", container.id),
            );
            outcome
                .kept
                .push((container.id.clone(), KeepCause::ChangedOrUnanswered, why));
            continue;
        }
        emit(
            log,
            format!(
                "{} stopped container {}: {}, longer than {grace_seconds} s ago",
                if dry_run { "would remove" } else { "removing" },
                container.id,
                proof(container, end, &size)
            ),
        );
        if dry_run {
            outcome.removed.push(container.id.clone());
            continue;
        }
        // What: `Ok(())` is success with nothing to hand back; `()` is the empty value.
        // Why: Podman's refusal keeps the container.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { api.removeStoppedContainer(id); outcome.removed.push(id); } catch (reason) { /* kept */ }
        // ```
        match api.remove_stopped_container(&container.id) {
            Ok(()) => outcome.removed.push(container.id.clone()),
            Err(reason) => {
                let why: String = format!("Podman did not remove it: {reason}");
                emit(
                    log,
                    format!("keeping stopped container {}: {why}", container.id),
                );
                // What: `contains` asks whether a text holds another, like TS `includes`.
                // Why: a container started meanwhile, or one another container depends on, is refused as intended
                // and is no failure of the pass.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!reason.includes(RUNNING) && !reason.includes(DEPENDENTS)) outcome.failures.push(...);
                // ```
                if !reason.contains(RUNNING_REFUSAL) && !reason.contains(DEPENDENTS_REFUSAL) {
                    outcome
                        .failures
                        .push(format!("podman rm {}: {reason}", container.id));
                }
                outcome
                    .kept
                    .push((container.id.clone(), KeepCause::Refused, why));
            }
        }
    }
    return outcome;
}
