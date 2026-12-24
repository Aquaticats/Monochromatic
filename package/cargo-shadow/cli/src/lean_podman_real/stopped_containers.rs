//! What:
//! The three `podman` calls about one stopped container:
//! what it is now,
//! how many bytes it wrote,
//! and its removal.
//! Why:
//! They live beside `lean_podman_real.rs` because that file has no room left under `rust/max-lines`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function containerNow(program: string, id: string): ContainerNow
//! export function containerSize(program: string, id: string): number
//! export function removeStoppedContainer(program: string, id: string): void
//! ```

/// Import the bounded run of `podman` and its two time limits.
/// What:
///     `super::` is the module this file belongs to,
///     `lean_podman_real.rs`.
///     `run` starts `podman` under a time limit and hands back what it printed.
/// Why:
///     Every Podman call goes through one bounded run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { INSPECT_LIMIT, REMOVE_LIMIT, run } from '../lean_podman_real';
/// ```
use super::{
    INSPECT_LIMIT,
    REMOVE_LIMIT,
    run,
};
/// Import what Podman says about one container.
/// What:
///     A record of the state,
///     the start and the end.
/// Why:
///     It is what the first call answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContainerNow } from '../lean_podman_cleanup';
/// ```
use crate::lean_podman_cleanup::ContainerNow;
/// Import the type of a file system path.
/// What:
///     `Path` is a borrowed path
///     (`PathBuf` is its owned sibling).
/// Why:
///     The program to run is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// The line `container_now` asks Podman to print:
/// the state,
/// then the start and the end as seconds from the epoch,
/// the unit the listing carries them in.
const NOW_FORMAT: &str = "{{.State.Status}} {{.State.StartedAt.Unix}} {{.State.FinishedAt.Unix}}";

/// What:
///     `fn container_now(program: &Path, id: &str) -> Result<ContainerNow, String>` asks Podman about one container.
///     `Result<A, B>` is "a value of type `A` or an error of type `B`",
///     `Ok` and `Err`.
/// Why:
///     The caller keeps a container Podman does not answer about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerNow(program: string, id: string): ContainerNow // throws
/// ```
pub fn container_now(
    program: &Path,
    id: &str,
) -> Result<ContainerNow, String> {
    // What: `&[...]` lends a fixed list of texts, and `?` hands an error on to the caller and otherwise takes the value out.
    // Why: a failed call is the whole answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = run(program, ['container', 'inspect', '--format', NOW_FORMAT, id], INSPECT_LIMIT);
    // ```
    let said: String = run(
        program,
        &["container", "inspect", "--format", NOW_FORMAT, id],
        INSPECT_LIMIT,
    )?;
    // What: `split_whitespace()` cuts the line into words, and `collect()` gathers them into a list.
    // Why: the format above prints three words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = said.trim().split(/\s+/);
    // ```
    let words: Vec<&str> = said.split_whitespace().collect();
    if words.len() != 3 {
        // What: `Err(...)` is the failure side, and `format!` builds an owned text.
        // Why: an answer of another shape is no answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(...);
        // ```
        return Err(format!("podman container inspect answered {said:?}"));
    }
    // What: `Ok(...)` is the success side, and `to_string()` makes an owned copy of a borrowed word.
    // Why: the record outlives the printed line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { state: words[0], started: Number(words[1]), finished: Number(words[2]) };
    // ```
    return Ok(ContainerNow {
        state: words[0].to_string(),
        started: number(words[1])?,
        finished: number(words[2])?,
    });
}

/// What:
///     `fn number<T: std::str::FromStr>(word: &str) -> Result<T, String>` reads a number from text.
///     `<T: FromStr>` means "any type that can be read from text":
///     here `i64` (with a sign) and `u64` (without).
/// Why:
///     A time before 1970 is negative and a size never is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function number(word: string): number // throws
/// ```
fn number<T: std::str::FromStr>(word: &str) -> Result<T, String> {
    // What: `parse::<T>()` tries to read a `T`, and `match` takes its two outcomes apart:
    // `Ok(value)` holds the number, and `Err(_)` the reason, which `_` drops.
    // Why: the sentence shows what was printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = Number(word); if (Number.isNaN(value)) throw new Error(...); return value;
    // ```
    return match word.parse::<T>() {
        Ok(value) => Ok(value),
        Err(_) => Err(format!(
            "podman container inspect answered {word:?} for a number"
        )),
    };
}

/// What:
///     `fn container_size(program: &Path, id: &str) -> Result<u64, String>` is the bytes of the files the container wrote itself
///     (`SizeRw`),
///     which is what its removal gives back.
///     `u64` is a whole number without a sign.
/// Why:
///     The removal line names a size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerSize(program: string, id: string): number // throws
/// ```
pub fn container_size(
    program: &Path,
    id: &str,
) -> Result<u64, String> {
    let said: String = run(
        program,
        &[
            "container",
            "inspect",
            "--size",
            "--format",
            "{{json .SizeRw}}",
            id,
        ],
        INSPECT_LIMIT,
    )?;
    return number(said.trim());
}

/// What:
///     `fn remove_stopped_container(program: &Path, id: &str) -> Result<(), String>` runs a plain `podman rm`.
///     `()` is the empty value:
///     success carries nothing.
/// Why:
///     Without `--force` Podman refuses a container that runs or is paused.
///     Without `--volumes` it removes no volume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeStoppedContainer(program: string, id: string): void // throws
/// ```
pub fn remove_stopped_container(
    program: &Path,
    id: &str,
) -> Result<(), String> {
    run(program, &["rm", id], REMOVE_LIMIT)?;
    return Ok(());
}
