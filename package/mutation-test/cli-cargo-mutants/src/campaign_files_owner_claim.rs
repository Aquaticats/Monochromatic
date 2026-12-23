//! What:
//!  Numbered claim acquisition,
//!  live owner lookup and idempotent release of one campaign item.
//! Why:
//!  The newest `<prefix>.<generation>` file is the claim,
//!  an exclusive link lets exactly one caller create a generation,
//!  and a killed owner's claim is replaced by the next generation without cleanup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { takeClaim, liveOwnerOf } from './owner-claim.ts';
//! ```

/// Import the claim file operations.
use crate::campaign_files_claim_files::{
    ClaimFileLookup,
    publish_new,
    read_claim_record,
    remove_generations,
    rewrite_as_released,
};
/// Import the typed refusals and error type.
use crate::campaign_files_errors::{
    CampaignFilesError,
    CampaignFilesToolingError,
};
/// Re-export the optional claim test pauses.
pub use crate::campaign_files_owner_claim_hooks::ClaimHooks;
/// Re-export the claim runtime record and its host constructor.
pub use crate::campaign_files_owner_claim_runtime::ClaimRuntime;
/// Import claim liveness judgement.
use crate::claim_identity_claim_liveness::live_owner_pid;
/// Import the read-only filesystem trait used by identity reads.
use crate::claim_identity_proc_files::SYSTEM_PROC_FILES;
/// Import the process identity reader.
use crate::claim_identity_process_identity::current_process_identity_with;
/// Import the existing claim record helpers and record shape.
use crate::claim_identity_record::{
    ClaimPathInput,
    ClaimRecord,
    ListGenerationsInput,
    claim_path,
    list_generations,
};
/// Import filesystem removal for a lost publication.
use std::fs;
/// Import borrowed paths for the liveness readers.
use std::path::Path;

/// What:
///  `MOST_ROUNDS` is the largest number of claim rounds one call tries.
/// Why:
///  More rounds mean claimants keep arriving faster than this caller can look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mostRounds = 64;
/// ```
const MOST_ROUNDS: u64 = 64;

/// What:
///  `BusyOwner` names the live process that stopped a claim.
/// Why:
///  Callers report the owner process id and its claim file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BusyOwner = { readonly pid: number; readonly path: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusyOwner {
    /// Live owner process id.
    pub pid: u64,
    /// Claim file recording that owner.
    pub path: String,
}

/// What:
///  `OwnerClaim` is a generation this process holds and can release.
/// Why:
///  Release rewrites the newest generation as a released tombstone once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnerClaim = { path: string; generation: number; release(): Promise<void> };
/// ```
#[derive(Debug)]
pub struct OwnerClaim {
    /// Directory holding the claim series.
    directory: String,
    /// Claim file this process created.
    path: String,
    /// Generation number this claim published.
    generation: u64,
    /// Whether release already rewrote the file.
    released: bool,
}

/// What:
///  `impl OwnerClaim` exposes and releases one held claim series generation.
/// Why:
///  Callers read the published path and rewrite the file once as a tombstone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claim.path; await claim.release();
/// ```
impl OwnerClaim {
    /// What:
    ///  `new(directory, path, generation)` builds one unreleased claim handle.
    /// Why:
    ///  Only a held claim outcome creates a handle for the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// createClaim({ directory, path, generation });
    /// ```
    fn new(
        directory: String,
        path: String,
        generation: u64,
    ) -> Self {
        return Self {
            directory,
            path,
            generation,
            released: false,
        };
    }

    /// What:
    ///  `path(&self) -> &str` borrows the claim file path.
    /// Why:
    ///  Callers name the held claim file in diagnostics and records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return claim.path;
    /// ```
    pub fn path(&self) -> &str {
        return self.path.as_str();
    }

    /// What:
    ///  `generation(&self) -> u64` returns the published generation number.
    /// Why:
    ///  Tests and records report which numbered claim was taken.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return claim.generation;
    /// ```
    pub fn generation(&self) -> u64 {
        return self.generation;
    }

    /// What:
    ///  `release(&mut self)` rewrites the claim as released once.
    /// Why:
    ///  Giving the item back leaves the newest generation as a released tombstone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (released) return; released = true; await rewriteAsReleased({ directory, path });
    /// ```
    pub fn release(&mut self) -> Result<(), CampaignFilesError> {
        if self.released {
            // What: Return early when release already ran.
            // Why:  Giving back twice does nothing the second time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (state.released) return;
            // ```
            return Ok(());
        }
        // What: Mark the claim released before the rewrite.
        // Why:  The TypeScript claim does not retry a rewrite that failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state.released = true;
        // ```
        self.released = true;
        // What: Rewrite the claim file atomically as released.
        // Why:  The next caller takes the next generation without judging a process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await rewriteAsReleased({ directory, path });
        // ```
        return rewrite_as_released(self.directory.as_str(), self.path.as_str());
    }
}

/// What:
///  `ClaimOutcome` is either a held claim or the live owner that refused this call.
/// Why:
///  A busy item is a normal answer rather than an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// HeldOutcome | BusyOutcome;
/// ```
#[derive(Debug)]
pub enum ClaimOutcome {
    /// This process now holds the item.
    Held {
        /// The held claim handle.
        claim: OwnerClaim,
    },
    /// Another live process holds the item.
    Busy {
        /// The live owner.
        owner: BusyOwner,
    },
}

/// What:
///  `Decision` is what one round decides from its generation listing.
/// Why:
///  Publication,
///  a live owner and a stale listing are distinct typed outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'publish'; generation } | { kind: 'busy'; owner } | { kind: 'again' };
/// ```
enum Decision {
    /// A live owner holds the newest generation.
    Busy {
        /// The live owner.
        owner: BusyOwner,
    },
    /// Publish this generation number.
    Publish {
        /// Next generation to link exclusively.
        generation: u64,
    },
    /// The listing went stale;
    /// look again.
    Again,
}

/// What:
///  `decide` judges the newest listed generation.
/// Why:
///  A released or dead owner frees the next number while a live owner stops the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await decide({ directory, prefix, existing });
/// ```
fn decide(
    directory: &str,
    prefix: &str,
    existing: &[u64],
    runtime: &ClaimRuntime,
) -> Result<Decision, CampaignFilesError> {
    // What: Read the newest listed generation number.
    // Why:  The newest generation file is the claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newest = existing.at(-1);
    // ```
    let Some(newest) = existing.last().copied() else {
        return Ok(Decision::Publish {
            generation: 1,
        });
    };
    // What: Build the path of that generation.
    // Why:  The record is read from this exact file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = claimPath({ directory, prefix, generation: newest });
    // ```
    let path: String = claim_path(&ClaimPathInput {
        directory,
        prefix,
        generation: newest,
    });
    // What: Read the newest claim record or its gone marker.
    // Why:  A concurrent removal makes the listing stale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = await readClaimRecord(path);
    // ```
    let record: ClaimRecord = match read_claim_record(path.as_str())? {
        ClaimFileLookup::Gone => return Ok(Decision::Again),
        ClaimFileLookup::Record {
            record,
        } => record,
    };
    // What: Judge whether the record names a live process.
    // Why:  Only a live owner stops the call;
    //  a released record or dead process frees the next generation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = await liveOwnerPid({ record, path });
    // ```
    let pid: Option<u64> = live_owner_pid(
        &record,
        path.as_str(),
        runtime.self_pid,
        Path::new(runtime.proc_root.as_str()),
        Path::new(runtime.boot_id_path.as_str()),
    )?;
    return match pid {
        Some(owner_pid) => Ok(Decision::Busy {
            owner: BusyOwner {
                pid: owner_pid,
                path,
            },
        }),
        None => Ok(Decision::Publish {
            generation: newest + 1,
        }),
    };
}

/// What:
///  `withdraw(path)` removes a published generation this call lost.
/// Why:
///  A newer generation appeared;
///  removing the lower one leaves only the winner's claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await unlink(path); } catch (error) { if (!isMissing(error)) throw error; }
/// ```
fn withdraw(path: &str) -> Result<(), CampaignFilesError> {
    // What: Try removing the lost generation file.
    // Why:  An already removed file is the same successful outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await unlink(path); } catch (error) { if (!isMissing(error)) throw error; }
    // ```
    return match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    };
}

/// What:
///  `take_claim_with_runtime(directory, prefix, runtime, hooks)` runs the claim rounds.
/// Why:
///  Each round lists,
///  judges,
///  publishes exclusively,
///  confirms no newer generation appeared and removes older ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await takeClaim({ directory, prefix, afterListing, afterPublishing });
/// ```
pub fn take_claim_with_runtime(
    directory: &str,
    prefix: &str,
    runtime: &ClaimRuntime,
    hooks: &mut ClaimHooks<'_>,
) -> Result<ClaimOutcome, CampaignFilesError> {
    // What: Read this process's identity from the runtime proc tree.
    // Why:  An owned claim records the process id,
    //  birth and namespace that later calls judge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = await currentProcessIdentity();
    // ```
    let identity = current_process_identity_with(
        &SYSTEM_PROC_FILES,
        runtime.self_pid,
        Path::new(runtime.proc_root.as_str()),
        Path::new(runtime.boot_id_path.as_str()),
    )?;
    // What: Build the owned record this process would publish.
    // Why:  Every publication links the same process identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { kind: 'owned', ...own };
    // ```
    let record: ClaimRecord = ClaimRecord::Owned {
        pid: identity.pid,
        birth: identity.birth,
        namespace: identity.namespace,
    };
    // What: Start at the first claim round.
    // Why:  A stale listing or lost link moves to the next round.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let round = 1;
    // ```
    let mut round: u64 = 1;
    loop {
        if round > MOST_ROUNDS {
            // What: Refuse when claimants kept taking the claim too fast.
            // Why:  The caller is told nothing changed and to run again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new CargoMutantsToolingError(`Other commands kept taking the claim ...`);
            // ```
            return Err(CampaignFilesToolingError::ClaimRoundsExhausted {
                directory: directory.to_owned(),
            }
            .into());
        }
        // What: List the generations now in the series.
        // Why:  The newest listed generation is the claim to judge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const existing = await listGenerations({ directory, prefix });
        // ```
        let existing: Vec<u64> = list_generations(&ListGenerationsInput {
            directory,
            prefix,
        })?;
        if let Some(callback) = hooks.after_listing.as_mut() {
            // What: Let an injected control act after the listing.
            // Why:  Another claimant may move the series before this round decides.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (afterListing !== undefined) await afterListing();
            // ```
            callback()?;
        }
        // What: Decide from this listing.
        // Why:  The decision uses the listing read before any control pause.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decision = await decide({ directory, prefix, existing });
        // ```
        let decision: Decision = decide(directory, prefix, existing.as_slice(), runtime)?;
        match decision {
            Decision::Busy {
                owner,
            } => {
                return Ok(ClaimOutcome::Busy {
                    owner,
                });
            }
            Decision::Again => {
                // What: Move to the next round after a stale listing.
                // Why:  The newest generation vanished between listing and reading.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // round += 1; continue;
                // ```
                round += 1;
                continue;
            }
            Decision::Publish {
                generation,
            } => {
                // What: Build this round's target claim path.
                // Why:  The exclusive link publishes exactly this generation.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const path = claimPath({ directory, prefix, generation });
                // ```
                let path: String = claim_path(&ClaimPathInput {
                    directory,
                    prefix,
                    generation,
                });
                // What: Try publishing the generation exclusively.
                // Why:  Only one caller can create the generation number.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const created = await publishNew({ directory, target: path, record });
                // ```
                let created: bool = publish_new(directory, path.as_str(), &record)?;
                if !created {
                    // What: Move to the next round after losing the exclusive link.
                    // Why:  Another caller published the same number first.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // round += 1; continue;
                    // ```
                    round += 1;
                    continue;
                }
                if let Some(callback) = hooks.after_publishing.as_mut() {
                    // What: Let an injected control act after publication.
                    // Why:  Another claimant may publish a newer generation before the check.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (afterPublishing !== undefined) await afterPublishing();
                    // ```
                    callback()?;
                }
                // What: List the generations after this publication.
                // Why:  A newer generation than this one means this claim lost.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const after = await listGenerations({ directory, prefix });
                // ```
                let after: Vec<u64> = list_generations(&ListGenerationsInput {
                    directory,
                    prefix,
                })?;
                if after.iter().any(|found| return *found > generation) {
                    // What: Withdraw this lost generation.
                    // Why:  The newer winner remains the only claim.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // await withdraw(path); round += 1; continue;
                    // ```
                    withdraw(path.as_str())?;
                    round += 1;
                    continue;
                }
                // What: Remove generations older than the published one.
                // Why:  Only the newest generation stays as the claim or tombstone.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await removeGenerations({ directory, prefix, older: existing.filter((g) => g < generation) });
                // ```
                let mut older: Vec<u64> = Vec::new();
                for found in &existing {
                    if *found < generation {
                        older.push(*found);
                    }
                }
                remove_generations(directory, prefix, older.as_slice())?;
                // What: Return the held claim handle.
                // Why:  The caller releases it when its work ends.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'held', claim };
                // ```
                return Ok(ClaimOutcome::Held {
                    claim: OwnerClaim::new(directory.to_owned(), path, generation),
                });
            }
        }
    }
}

/// What:
///  `take_claim(directory, prefix)` takes the claim through this process's host runtime.
/// Why:
///  Production callers need no injected process tree or test pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await takeClaim({ directory, prefix });
/// ```
pub fn take_claim(
    directory: &str,
    prefix: &str,
) -> Result<ClaimOutcome, CampaignFilesError> {
    // What: Create empty hooks and the host runtime.
    // Why:  The production entry point uses the same round code without pauses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = ClaimRuntime.system(); const hooks = {};
    // ```
    let runtime: ClaimRuntime = ClaimRuntime::system();
    let mut hooks = ClaimHooks::none();
    // What: Run the claim rounds.
    // Why:  The result is a held claim or the live owner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await takeClaimWithRuntime({ directory, prefix, runtime, hooks });
    // ```
    return take_claim_with_runtime(directory, prefix, &runtime, &mut hooks);
}

/// What:
///  `take_claim_with_hooks(directory, prefix, hooks)` uses the host runtime with test pauses.
/// Why:
///  Controls reproduce stale-listing and lost-publication races deterministically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await takeClaim({ directory, prefix, afterListing, afterPublishing });
/// ```
pub fn take_claim_with_hooks(
    directory: &str,
    prefix: &str,
    hooks: &mut ClaimHooks<'_>,
) -> Result<ClaimOutcome, CampaignFilesError> {
    // What: Build the host runtime for this process.
    // Why:  The injected pauses run over real process identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = ClaimRuntime.system();
    // ```
    let runtime: ClaimRuntime = ClaimRuntime::system();
    // What: Run the claim rounds with the caller's hooks.
    // Why:  The control decides when another claimant acts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await takeClaimWithRuntime({ directory, prefix, runtime, hooks });
    // ```
    return take_claim_with_runtime(directory, prefix, &runtime, hooks);
}

/// What:
///  `list_or_none(directory, prefix)` lists generations and treats a missing directory as empty.
/// Why:
///  Looking for a live owner creates nothing and an absent directory has no owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await listGenerations({ directory, prefix }); }
/// catch (error) { if (isMissing(error)) return []; throw error; }
/// ```
fn list_or_none(
    directory: &str,
    prefix: &str,
) -> Result<Vec<u64>, CampaignFilesError> {
    // What: List the series and inspect any failure.
    // Why:  Only `ENOENT` means the directory is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return await listGenerations({ directory, prefix }); } catch ...
    // ```
    return match list_generations(&ListGenerationsInput {
        directory,
        prefix,
    }) {
        Ok(found) => Ok(found),
        Err(system) => {
            if system.code == "ENOENT" {
                Ok(Vec::new())
            } else {
                Err(crate::claim_identity_errors::ClaimIdentityError::from(system).into())
            }
        }
    };
}

/// What:
///  `live_owner_of_with_runtime(directory, prefix, runtime)` names the live owner without creating anything.
/// Why:
///  Tests with a fake process tree judge foreign and earlier-boot owners through the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await liveOwnerOf({ directory, prefix });
/// ```
pub fn live_owner_of_with_runtime(
    directory: &str,
    prefix: &str,
    runtime: &ClaimRuntime,
) -> Result<Option<BusyOwner>, CampaignFilesError> {
    // What: List the generations and take the newest number.
    // Why:  Only the newest generation is the claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newest = (await listOrNone({ directory, prefix })).at(-1);
    // ```
    let existing: Vec<u64> = list_or_none(directory, prefix)?;
    let Some(newest) = existing.last().copied() else {
        return Ok(None);
    };
    // What: Build the newest claim file path.
    // Why:  The record is read from that generation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = claimPath({ directory, prefix, generation: newest });
    // ```
    let path: String = claim_path(&ClaimPathInput {
        directory,
        prefix,
        generation: newest,
    });
    // What: Read the newest claim record or its gone marker.
    // Why:  A released or vanished claim has no live owner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = await readClaimRecord(path);
    // if (record === claimGone) return noLiveOwner;
    // ```
    let record: ClaimRecord = match read_claim_record(path.as_str())? {
        ClaimFileLookup::Gone => return Ok(None),
        ClaimFileLookup::Record {
            record,
        } => record,
    };
    // What: Judge whether that record names a live process.
    // Why:  Only evidence about the process ends a claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = await liveOwnerPid({ record, path });
    // ```
    let pid: Option<u64> = live_owner_pid(
        &record,
        path.as_str(),
        runtime.self_pid,
        Path::new(runtime.proc_root.as_str()),
        Path::new(runtime.boot_id_path.as_str()),
    )?;
    return match pid {
        Some(owner_pid) => Ok(Some(BusyOwner {
            pid: owner_pid,
            path,
        })),
        None => Ok(None),
    };
}

/// What:
///  `live_owner_of(directory, prefix)` finds the live owner using this process's host runtime.
/// Why:
///  Production callers ask whether another run owns the item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await liveOwnerOf({ directory, prefix });
/// ```
pub fn live_owner_of(
    directory: &str,
    prefix: &str,
) -> Result<Option<BusyOwner>, CampaignFilesError> {
    // What: Build the host runtime.
    // Why:  Owner liveness is judged against this process's proc tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = ClaimRuntime.system();
    // ```
    let runtime: ClaimRuntime = ClaimRuntime::system();
    // What: Look up the newest claim owner.
    // Why:  The caller receives the owner or no owner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await liveOwnerOfWithRuntime({ directory, prefix, runtime });
    // ```
    return live_owner_of_with_runtime(directory, prefix, &runtime);
}
