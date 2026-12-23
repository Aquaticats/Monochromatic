//! What:
//!  Waits for the after-commit work of one scenario repository to settle and
//!  reads what a killed commit service held on a landed commit's work records.
//! Why:
//!  A landed commit writes push and maintenance work records,
//!  and a scenario that kills the service observes their claims,
//!  recovery counts and final settlement through these helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { settleServiceWork, waitForServiceWork } from './service-settle-fixture.ts';
//! import { claimsAtKill, claimsRunExpectation } from './scenario-claim-recovery-fixture.ts';
//! ```

/// Import standard filesystem reads and their error type.
/// What:
///     `fs` reads directory listings and `io` carries `io::Result` and `io::Error`
///     (sibling `std::path` carries borrowed and owned path values).
/// Why:
///     Work records live in real directories and a missing directory or non-directory entry
///     must surface as a standard input-output result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir } from 'node:fs/promises';
/// ```
use std::{
    fs,
    io,
};

/// Import borrowed and owned filesystem path types.
/// What:
///     `Path` borrows a repository directory and `PathBuf` owns a joined state directory.
/// Why:
///     Public wait functions accept borrowed Git directories while directory construction owns its paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import a non-negative time span for the wait deadline and poll pause.
/// What:
///     `Duration` is a span of milliseconds (siblings `Instant` is a clock mark and `u64` a count).
/// Why:
///     The settlement wait bounds both its overall wait and the pause between polls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // milliseconds passed as number arguments
/// ```
use std::time::Duration;

/// Import the absent-path predicate shared with the service connection fixture.
/// What:
///     `is_absent` is true for `ENOENT` and `ECONNREFUSED`,
/// the two codes TypeScript treats as absence.
/// Why:
///     A repository without a work directory has no records,
/// while another read failure must propagate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAbsent } from './service-connection-fixture.ts';
/// ```
use crate::concurrent_service_connection::is_absent;

/// Import the live work-record readers and push id builder.
/// What:
///     `WorkRecordRepository` carries the borrowed Git paths and branch,
///     `work_record_placements` lists every placement with its optional tries count,
///     and `push_record_id` builds the branch-specific push item id.
/// Why:
///     Claim recovery reuses the live readers rather than re-listing work states or parsing records again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushRecordId, workRecordPlacements } from './work-record-fixture.ts';
/// ```
use crate::concurrent_report_work_record::{
    WorkRecordPlacement,
    WorkRecordRepository,
    push_record_id,
    work_record_placements,
};

/// Import the live scenario repository record.
/// What:
///     `ScenarioRepository` holds the worktree Git directory,
///     common directory and checked-out branch for one scenario.
/// Why:
///     The live callers hold this repository record,
/// so claim recovery reads its fields directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;

/// Import the expectation record workloads return.
/// What:
///     `ExpectationObservation` holds an expectation name,
/// its holds flag and a detail sentence.
/// Why:
///     Claim recovery returns the same expectation shape the scenario runner checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectations = RunObservation['expectations'];
/// ```
use crate::commit_invariants_observation::ExpectationObservation;

/// Import JavaScript-compatible number spelling for a placement detail.
/// What:
///     `javascript_number_to_string` spells an `f64` the way TypeScript's `String(number)` does.
/// Why:
///     Recovery detail lines print the record's tries count exactly as the TypeScript oracle does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(placement.tries)
/// ```
use crate::seeded_random_number_text::javascript_number_to_string;

/// Import the wrapper's claim lease declaration.
/// What:
///     `CLAIM_LEASE` is the duration a claim of the commit service stays out of reach of another instance.
/// Why:
///     Linking the wrapper library reads the live lease instead of parsing Rust source text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // read the declaration from the wrapper's Rust source
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE;

/// What:
///  Pause between two polls of the work state directories,
///  in milliseconds.
/// Why:
///  The TypeScript settlement wait ticks at ten milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_MILLISECONDS = 10;
/// ```
pub const POLL_MILLISECONDS: u64 = 10;

/// What:
///  How long the default settlement wait watches for after-commit work,
///  in milliseconds.
/// Why:
///  The TypeScript helper uses thirty seconds unless a caller supplies another deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTLE_DEADLINE_MILLISECONDS = 30_000;
/// ```
pub const SETTLE_DEADLINE_MILLISECONDS: u64 = 30_000;

/// What:
///  The kinds of after-commit work a landed commit leaves.
/// Why:
///  The service claims the push and maintenance items together,
///  and the claim recovery observation visits them in this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLAIMED_KINDS = ['push', 'maintenance'] as const;
/// ```
pub const CLAIMED_KINDS: [&str; 2] = ["push", "maintenance"];

/// What:
///  The work state directory of a finished item.
/// Why:
///  A successor service settles each claimed item into this state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DONE = 'done';
/// ```
pub const DONE: &str = "done";

/// What:
///  The expectation name for a service killed while holding the push claim.
/// Why:
///  The scenario report names this expectation,
///  and every captured case pins its exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name: 'service-killed-holding-the-push-claim'
/// ```
const KILLED_HOLDING_PUSH_CLAIM_NAME: &str = "service-killed-holding-the-push-claim";

/// What:
///  The expectation name for claimed items settled once by the successor service.
/// Why:
///  The scenario report names this expectation,
///  and every captured case pins its exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name: 'claimed-work-settled-once-by-the-successor'
/// ```
const CLAIMED_WORK_SETTLED_NAME: &str = "claimed-work-settled-once-by-the-successor";

/// What:
///  Whether a directory entry is the staging file a writer makes beside a work record.
/// Why:
///  The service ignores staging files,
///  so the settlement wait must neither report nor wait for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isStagingName(name: string): boolean {
///   if (!name.startsWith('.') || !name.endsWith('.partial')) return false;
///   const stem = name.slice(1, -'.partial'.length);
///   const separator = stem.lastIndexOf('.');
///   return separator > 0 && separator < stem.length - 1;
/// }
/// ```
fn is_staging_name(name: &str) -> bool {
    // What: The staging file starts with a dot and ends with the literal suffix `.partial`.
    // Why: Those two checks are the TypeScript predicate's first guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!name.startsWith('.') || !name.endsWith('.partial')) return false;
    // ```
    if !name.starts_with('.') || !name.ends_with(".partial") {
        return false;
    }
    // What: The suffix length is the byte count of `.partial`, whose characters are all ASCII.
    // Why: Both ends are ASCII, so slicing the UTF-8 bytes at those offsets stays on character boundaries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const SUFFIX_LENGTH = '.partial'.length;
    // ```
    /// What:
    ///  `SUFFIX_LENGTH` is the byte length of the literal `.partial`,
    ///  held as `usize` because it is subtracted from a string's byte length for
    ///  slicing (siblings `u32` and `u64` would need casts into slice indexing).
    /// Why:
    ///  the stem slice below starts after the leading dot and ends this many bytes
    ///  before the name's end,
    ///  and every character of the suffix is ASCII so bytes equal characters here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const SUFFIX_LENGTH = '.partial'.length;
    /// ```
    const SUFFIX_LENGTH: usize = ".partial".len();
    // What: The stem is the text between the leading dot and the suffix.
    // Why: JavaScript `slice(1, -SUFFIX_LENGTH)` yields an empty string when the suffix starts at or before index one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stem = name.slice(1, -SUFFIX_LENGTH);
    // ```
    let stem: &str = if name.len() > SUFFIX_LENGTH {
        &name[1..name.len() - SUFFIX_LENGTH]
    } else {
        ""
    };
    // What: Find the last dot inside the stem.
    // Why: The random part is separated from the record name by a dot that has text on both sides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const separator = stem.lastIndexOf('.');
    // ```
    let separator: usize = match stem.rfind('.') {
        Some(index) => index,
        None => return false,
    };
    // What: Accept only a separator strictly inside the stem.
    // Why: A leading or trailing dot leaves either the record name or the random part empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return separator > 0 && separator < stem.length - 1;
    // ```
    return separator > 0 && separator < stem.len() - 1;
}

/// What:
///  List published entry names in one directory,
///  treating an absent directory as empty.
/// Why:
///  Work directories appear with the first landed commit,
///  and a staging file beside a record is not a published name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function namesIn(directory: string): Promise<string[]> {
///   try { return (await readdir(directory)).filter((name) => !isStagingName(name)); }
///   catch (error) { if (isAbsent(error)) return []; throw error; }
/// }
/// ```
fn names_in(directory: &Path) -> io::Result<Vec<String>> {
    // What: Read the directory listing or examine the failure.
    // Why: A missing work state directory is normal, while another failure must propagate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { const entries = await readdir(directory); } catch (error) { ... }
    // ```
    let listing = match fs::read_dir(directory) {
        Ok(found) => found,
        Err(error) => {
            // What: Check whether the failure means the path holds nothing.
            // Why: The shared absent predicate mirrors the TypeScript `isAbsent` helper.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isAbsent(error)) return [];
            // ```
            if is_absent(&error) {
                return Ok(Vec::new());
            }
            // What: Propagate every other directory read failure.
            // Why: A non-directory path or permission failure must not look like an empty work state.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(error);
        }
    };
    // What: Collect the published entry names.
    // Why: Callers map each name into `state/name` results.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = [];
    // ```
    let mut names: Vec<String> = Vec::new();
    // What: Visit each directory entry and keep its published name.
    // Why: Every entry must be examined so a staging file is filtered out and a record stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) { ... }
    // ```
    for listed in listing {
        // What: Read one entry or return its boundary failure.
        // Why: A failure while iterating the listing is a real directory read error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = await entryResult;
        // ```
        let entry = listed?;
        // What: Convert the OS file name into the string form the service uses.
        // Why: TypeScript file names are strings and record comparisons use exact text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = String(entry.name);
        // ```
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // What: Skip a staging file left by a killed writer.
        // Why: The TypeScript lister filters out names the staging predicate recognizes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isStagingName(name)) names.push(name);
        // ```
        if !is_staging_name(name.as_str()) {
            names.push(name);
        }
    }
    // What: Return the collected published names.
    // Why: The caller formats them with their state directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names;
    // ```
    return Ok(names);
}

/// What:
///  Collect the `state/name` records still pending,
///  claimed or being recovered.
/// Why:
///  The settlement wait reports every outstanding record once its deadline passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [pending, claimed, recovering] = await Promise.all([
///   namesIn(join(workDirectory, 'pending')),
///   namesIn(join(workDirectory, 'claimed')),
///   namesIn(join(workDirectory, 'recovering')),
/// ]);
/// ```
fn outstanding_records(git_dir: &Path) -> io::Result<Vec<String>> {
    // What: Build the work directory beneath the repository's own Git directory.
    // Why: Service records stand beside the repository metadata in this fixed folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workDirectory = join(gitDir, 'monochromatic-git-policy-cli', 'work');
    // ```
    let work_directory: PathBuf = git_dir
        .join("monochromatic-git-policy-cli")
        .join("work");
    // What: Read the three outstanding state directories in order.
    // Why: A record in done or failed has finished and must not keep the wait open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = await namesIn(join(workDirectory, 'pending'));
    // const claimed = await namesIn(join(workDirectory, 'claimed'));
    // const recovering = await namesIn(join(workDirectory, 'recovering'));
    // ```
    let pending: Vec<String> = names_in(work_directory.join("pending").as_path())?;
    let claimed: Vec<String> = names_in(work_directory.join("claimed").as_path())?;
    let recovering: Vec<String> = names_in(work_directory.join("recovering").as_path())?;
    // What: Format each state's names as `state/name`.
    // Why: The scenario expectation detail prints records in this exact shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [
    //   ...pending.map((name) => `pending/${name}`),
    //   ...claimed.map((name) => `claimed/${name}`),
    //   ...recovering.map((name) => `recovering/${name}`),
    // ];
    // ```
    let mut records: Vec<String> = Vec::new();
    for name in pending {
        records.push(format!("pending/{name}"));
    }
    for name in claimed {
        records.push(format!("claimed/{name}"));
    }
    for name in recovering {
        records.push(format!("recovering/{name}"));
    }
    // What: Return the outstanding records in state order.
    // Why: Callers distinguish emptiness from leftovers and preserve the reported order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return records;
    // ```
    return Ok(records);
}

/// What:
///  Wait until no after-commit work record stays pending,
///  claimed or recovering.
/// Why:
///  Callers use the recorded thirty-second deadline and ten-millisecond poll interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settleServiceWork(gitDir): Promise<readonly string[]>
/// ```
///
/// # Errors
///  Returns the directory read failure when a work state path is not a readable directory.
pub async fn settle_service_work(git_dir: &Path) -> io::Result<Vec<String>> {
    // What: Call the wait with the TypeScript fixture's defaults.
    // Why: The default wrapper must match the recorded deadline and poll constants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await waitForServiceWork({ gitDir, deadlineMilliseconds: SETTLE_DEADLINE_MILLISECONDS });
    // ```
    return wait_for_service_work(
        git_dir,
        Duration::from_millis(SETTLE_DEADLINE_MILLISECONDS),
    )
    .await;
}

/// What:
///  Wait up to a caller-supplied deadline for outstanding after-commit work to settle.
/// Why:
///  A scenario that killed a service waits for the remaining part of its recovery budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForServiceWork({ gitDir, deadlineMilliseconds }): Promise<readonly string[]>
/// ```
///
/// # Errors
///  Returns the directory read failure when a work state path is not a readable directory.
pub async fn wait_for_service_work(
    git_dir: &Path,
    timeout: Duration,
) -> io::Result<Vec<String>> {
    // What: Run the wait with the recorded poll interval.
    // Why: Production callers keep the ten-millisecond pause between directory reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for await (const _tick of ticks(POLL_MILLISECONDS)) { ... }
    // ```
    return wait_for_service_work_with(
        git_dir,
        timeout,
        Duration::from_millis(POLL_MILLISECONDS),
    )
    .await;
}

/// What:
///  Wait for outstanding after-commit work with explicit timeout and poll bounds.
/// Why:
///  Tests exercise the deadline branch without waiting thirty seconds and without sleeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForServiceWorkWith({ gitDir, timeout, poll })
/// ```
///
/// # Errors
///  Returns the directory read failure when a work state path is not a readable directory.
pub async fn wait_for_service_work_with(
    git_dir: &Path,
    timeout: Duration,
    poll: Duration,
) -> io::Result<Vec<String>> {
    // What: Compute the deadline before the first poll pause.
    // Why: The TypeScript wait starts its deadline before awaiting the first interval tick.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + deadlineMilliseconds;
    // ```
    let deadline = tokio::time::Instant::now() + timeout;
    // What: Poll until the records vanish or the deadline passes.
    // Why: The service moves records on its own thread while the caller waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for await (const _tick of ticks(POLL_MILLISECONDS)) { ... }
    // ```
    loop {
        // What: Pause for one poll interval before reading the work directories.
        // Why: The TypeScript interval iterator yields only after its first delay.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(POLL_MILLISECONDS);
        // ```
        tokio::time::sleep(poll).await;
        // What: Read every record still in an outstanding state.
        // Why: Emptiness ends the wait and a directory failure surfaces immediately.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const records = await outstandingRecords(gitDir);
        // ```
        let records: Vec<String> = outstanding_records(git_dir)?;
        // What: Return immediately when nothing is outstanding.
        // Why: A settled repository reports an empty list even at its deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (nothingOutstanding) return [];
        // ```
        if records.is_empty() {
            return Ok(Vec::new());
        }
        // What: Return the leftovers once the deadline has passed.
        // Why: The caller reports records the service did not finish in time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Date.now() >= deadline) return records;
        // ```
        if tokio::time::Instant::now() >= deadline {
            return Ok(records);
        }
    }
}

/// What:
///  One claimed item id and every work-file placement of that item.
/// Why:
///  Claim recovery describes both items of a landed commit from one placement listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Item = Readonly<{ id: string; placements: readonly WorkRecordPlacement[] }>;
/// ```
struct ClaimItem {
    /// Work item id without a claim holder suffix.
    id: String,
    /// Every placement found in the work state directories.
    placements: Vec<WorkRecordPlacement>,
}

/// What:
///  What the killed service held on the items of a landed commit.
/// Why:
///  A scenario records the expectation and the ids whose items were claimed at the kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimsAtKill = Readonly<{ expectation: Expectation; claimed: readonly string[] }>;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimsAtKill {
    /// Expectation that the push was claimed when the service died.
    pub expectation: ExpectationObservation,
    /// Ids of the items that were in `claimed`.
    pub claimed: Vec<String>,
}

/// What:
///  Borrow the live work-record reader over a scenario repository.
/// Why:
///  Placement reads need the scenario's Git directory,
///  common directory and branch together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { gitDir: repository.gitDir, commonDir: repository.commonDir, branch: repository.branch }
/// ```
fn record_repository(repository: &ScenarioRepository) -> WorkRecordRepository<'_> {
    // What: Construct the borrowed work-record repository view.
    // Why: The shared readers accept that view instead of a whole scenario repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { gitDir: repository.gitDir, commonDir: repository.commonDir, branch: repository.branch };
    // ```
    return WorkRecordRepository {
        git_dir: repository.git_dir.as_path(),
        common_dir: repository.common_dir.as_path(),
        branch: repository.branch.as_str(),
    };
}

/// What:
///  List the push and maintenance items of one landed commit with their placements.
/// Why:
///  Both claim recovery expectations read the same two items in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// itemsOf({ repository, commit })
/// ```
///
/// # Errors
///  Returns the work-record read failure when a placement directory or record cannot be read.
fn items_of(
    repository: &ScenarioRepository,
    commit: &str,
) -> io::Result<Vec<ClaimItem>> {
    // What: Borrow the work-record reader once for both item lookups.
    // Why: Every kind reads the same repository paths and branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workRepository = { gitDir: repository.gitDir, commonDir: repository.commonDir, branch: repository.branch };
    // ```
    let work_repository: WorkRecordRepository<'_> = record_repository(repository);
    // What: Collect one item per claimed kind.
    // Why: Push and maintenance records are listed in the fixed TypeScript order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items: Item[] = [];
    // ```
    let mut items: Vec<ClaimItem> = Vec::new();
    for kind in CLAIMED_KINDS {
        // What: Choose the item id for this kind.
        // Why: A push id carries the branch digest, while a maintenance id is the kind and commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = kind === 'push' ? pushRecordId({ branch: repository.branch, commit }) : `${kind}-${commit}`;
        // ```
        let id: String = if kind == "push" {
            push_record_id(repository.branch.as_str(), commit)
        } else {
            format!("{kind}-{commit}")
        };
        // What: List every placement file of this item.
        // Why: The recovery checks need both the states and the recorded tries counts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const placements = await workRecordPlacements({ repository, id });
        // ```
        let placements: Vec<WorkRecordPlacement> =
            work_record_placements(&work_repository, id.as_str())?;
        // What: Store the item id with its placements.
        // Why: Later filters and detail strings read both together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // items.push({ id, placements });
        // ```
        items.push(ClaimItem { id, placements });
    }
    // What: Return the listed items in kind order.
    // Why: Claimed ids and detail text follow this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return items;
    // ```
    return Ok(items);
}

/// What:
///  Name each placement of one item for a report detail.
/// Why:
///  A failed claim expectation shows the state,
///  file name and recovery tries of every placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describePlacements(placements) {
///   if (placements.length === 0) return 'none';
///   return placements.map((p) => `${p.state}/${p.name} (tries ${String(p.tries)})`).join(', ');
/// }
/// ```
fn describe_placements(placements: &[WorkRecordPlacement]) -> String {
    // What: Report an item with no work file as `none`.
    // Why: A missing record is an observation, not an empty detail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (placements.length === 0) return 'none';
    // ```
    if placements.is_empty() {
        return String::from("none");
    }
    // What: Build one description per placement.
    // Why: Multiple placements of one item must all appear in state order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const descriptions: string[] = [];
    // ```
    let mut descriptions: Vec<String> = Vec::new();
    for placement in placements {
        // What: Spell the optional tries count with JavaScript rules.
        // Why: Missing counts print `undefined`, and numbers print exactly as `String(number)` does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tries = placement.tries === undefined ? 'undefined' : String(placement.tries);
        // ```
        let tries_text: String = match placement.tries {
            Some(value) => javascript_number_to_string(value),
            None => String::from("undefined"),
        };
        // What: Format `state/name (tries count)` for this placement.
        // Why: Captured cases pin this exact detail shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // descriptions.push(`${placement.state}/${placement.name} (tries ${tries})`);
        // ```
        descriptions.push(format!(
            "{}/{} (tries {})",
            placement.state, placement.name, tries_text
        ));
    }
    // What: Join placement descriptions with a comma and space.
    // Why: The TypeScript detail joins every placement of an item this way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return descriptions.join(', ');
    // ```
    return descriptions.join(", ");
}

/// What:
///  Name every item of a landed commit for a report detail.
/// Why:
///  Both claim expectations print their detail sentence from the same item listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// items.map((item) => `${item.id}: ${describePlacements(item.placements)}`).join('; ')
/// ```
fn describe_items(items: &[ClaimItem]) -> String {
    // What: Build one description per item.
    // Why: Push precedes maintenance in the captured detail sentences.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const descriptions: string[] = [];
    // ```
    let mut descriptions: Vec<String> = Vec::new();
    for item in items {
        // What: Format the item id and its placement description.
        // Why: Report readers tell which work item is missing or still claimed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // descriptions.push(`${item.id}: ${describePlacements(item.placements)}`);
        // ```
        descriptions.push(format!(
            "{}: {}",
            item.id,
            describe_placements(item.placements.as_slice())
        ));
    }
    // What: Join item descriptions with a semicolon and space.
    // Why: The TypeScript fixtures join the two items this way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return descriptions.join('; ');
    // ```
    return descriptions.join("; ");
}

/// What:
///  Observe what a killed service held on a landed commit's push and maintenance items.
/// Why:
///  The scenario pins that the kill happened while the push claim existed,
///  and passes the claimed ids to the successor expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimsAtKill({ repository, commit }): Promise<ClaimsAtKill>
/// ```
///
/// # Errors
///  Returns the work-record read failure when a placement directory or record cannot be read.
pub fn claims_at_kill(
    repository: &ScenarioRepository,
    commit: &str,
) -> io::Result<ClaimsAtKill> {
    // What: Read both work items of the landed commit.
    // Why: The expectation covers push and maintenance together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items = await itemsOf({ repository, commit });
    // ```
    let items: Vec<ClaimItem> = items_of(repository, commit)?;
    // What: Collect the ids whose single placement is in the claimed state.
    // Why: An item still pending was never held by the dead service,
    //  and an item with several placements is not one live claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const claimed = items
    //   .filter((item) => item.placements.length === 1 && item.placements[0]?.state === 'claimed')
    //   .map((item) => item.id);
    // ```
    let mut claimed: Vec<String> = Vec::new();
    for item in &items {
        // What: Match exactly one placement in the claimed state.
        // Why: The TypeScript filter requires both the count and the state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (item.placements.length === 1 && item.placements[0]?.state === 'claimed') ...
        // ```
        let single_claimed: bool = match item.placements.as_slice() {
            [only] => only.state == "claimed",
            _ => false,
        };
        if single_claimed {
            claimed.push(item.id.clone());
        }
    }
    // What: Build the push id the expectation checks for.
    // Why: Holding the push claim is what proves the kill arrived during after-commit work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pushId = pushRecordId({ branch: repository.branch, commit });
    // ```
    let push_id: String = push_record_id(repository.branch.as_str(), commit);
    // What: Check whether the claimed ids include the push item.
    // Why: The expectation holds only when the push itself was claimed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holds = claimed.includes(pushId);
    // ```
    let holds: bool = claimed
        .iter()
        .any(|claimed_id| return claimed_id == &push_id);
    // What: Build the expectation record with the exact name and detail sentence.
    // Why: Reports compare every field against the captured oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return {
    //   claimed,
    //   expectation: { name: 'service-killed-holding-the-push-claim', holds, detail: describeItems(items) },
    // };
    // ```
    return Ok(ClaimsAtKill {
        expectation: ExpectationObservation {
            name: String::from(KILLED_HOLDING_PUSH_CLAIM_NAME),
            holds,
            detail: describe_items(items.as_slice()),
        },
        claimed,
    });
}

/// What:
///  Expect every item of a landed commit settled once,
///  with each item the dead service claimed recovered at least once.
/// Why:
///  Empty work directories alone cannot tell whether the successor took a claim back
///  or the dead service had already finished the work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimsRunExpectation({ repository, commit, claimed }): Promise<Expectation>
/// ```
///
/// # Errors
///  Returns the work-record read failure when a placement directory or record cannot be read.
pub fn claims_run_expectation(
    repository: &ScenarioRepository,
    commit: &str,
    claimed: &[String],
) -> io::Result<ExpectationObservation> {
    // What: Read both work items of the landed commit again.
    // Why: The successor's settlement state is observed after the recovery wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items = await itemsOf({ repository, commit });
    // ```
    let items: Vec<ClaimItem> = items_of(repository, commit)?;
    // What: Start with every item assumed settled once.
    // Why: The check fails as soon as one item breaks a settlement rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let holds = true;
    // ```
    let mut holds: bool = true;
    for item in &items {
        // What: Require exactly one placement of this item.
        // Why: Two placements mean the item was not settled once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (item.placements.length !== 1) { holds = false; continue; }
        // ```
        let only_placement: &WorkRecordPlacement = match item.placements.as_slice() {
            [only] => only,
            _ => {
                holds = false;
                continue;
            }
        };
        // What: Require that one placement to be in the done state.
        // Why: Pending, claimed, recovering or failed records are not settled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (placement.state !== 'done') { holds = false; continue; }
        // ```
        if only_placement.state != DONE {
            holds = false;
            continue;
        }
        // What: Check whether the dead service had claimed this item.
        // Why: Unclaimed items need no recovery count, while claimed ones were taken back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!claimed.includes(item.id)) continue;
        // ```
        let was_claimed: bool = claimed
            .iter()
            .any(|claimed_id| return claimed_id == &item.id);
        if !was_claimed {
            continue;
        }
        // What: Read the recorded tries count, defaulting absence to zero.
        // Why: A claimed item settled with zero tries was not taken back from its dead holder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tries = placement.tries ?? 0;
        // ```
        let tries: f64 = match only_placement.tries {
            Some(value) => value,
            None => 0.0,
        };
        // What: Require at least one recovery try.
        // Why: The service records each take-back in this count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (tries < 1) holds = false;
        // ```
        if !(tries >= 1.0) {
            holds = false;
        }
    }
    // What: Return the expectation record with the exact name and detail sentence.
    // Why: Reports compare every field against the captured oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: 'claimed-work-settled-once-by-the-successor', holds, detail: describeItems(items) };
    // ```
    return Ok(ExpectationObservation {
        name: String::from(CLAIMED_WORK_SETTLED_NAME),
        holds,
        detail: describe_items(items.as_slice()),
    });
}

/// What:
///  Whether a claim recovery budget outlasts the wrapper's claim lease and fits one scenario.
/// Why:
///  The service leaves a dead service's claim alone until its lease ends,
///  so a shorter budget cannot observe recovery and a longer one outlives the scenario timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// CLAIM_RECOVERY_BUDGET_MS > CLAIM_LEASE_MS && CLAIM_RECOVERY_BUDGET_MS < SCENARIO_TIMEOUT_MS
/// ```
pub fn claim_recovery_budget_fits(
    budget_milliseconds: u64,
    scenario_timeout_milliseconds: u64,
) -> bool {
    // What: Convert the wrapper's duration lease to whole milliseconds.
    // Why: Scenario budgets and timeouts are expressed in milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leaseMs = Number(CLAIM_LEASE_MS);
    // ```
    let lease_milliseconds: u64 = match u64::try_from(CLAIM_LEASE.as_millis()) {
        Ok(value) => value,
        Err(_) => u64::MAX,
    };
    // What: Require the budget to exceed the lease and stay under the scenario timeout.
    // Why: Those two strict bounds are the TypeScript lease test's rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return budget > leaseMs && budget < scenarioTimeoutMs;
    // ```
    return budget_milliseconds > lease_milliseconds
        && budget_milliseconds < scenario_timeout_milliseconds;
}

/// What:
///  Unit controls for settlement waits,
///  claim recovery and the lease budget guard.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see scenario_claim_settlement_tests.rs
/// ```
#[cfg(test)]
#[path = "scenario_claim_settlement_tests.rs"]
mod tests;
