//! What:
//!  The replay implementation of the concurrent observation read trait over captured fixture data.
//! Why:
//!  Rust tests run the real observation logic against the durable TypeScript oracle without invoking Git or services.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reads = new FixtureReads(case.reads);
//! ```

/// Import ordered maps and paths used by trait signatures and lookup keys.
/// What:
///     `BTreeMap` carries complete environments and `Path` names executables and directories.
/// Why:
///     The trait boundary uses these concrete public types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::{
    collections::BTreeMap,
    path::Path,
};

/// Import the shared ledger and process outcome records.
/// What:
///     `ProcessOutcome` and `WorkloadLedger` are trait boundary types.
/// Why:
///     The replay adds captured notice auxiliaries to the real workload ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
///  These four types are the shared ledger records the fixture reads answer with:
///  `AttemptRecord` one finished attempt,
///  `AuxiliaryRecord` one finished auxiliary command,
///  `ProcessOutcome` a settled child's exit code,
///  signal,
///  streams and duration,
///  and `CapturedBytes` the captured byte column of a read.
///  Its sibling `WorkloadLedger` above is the mutable ledger the reads record into.
/// Why:
///  the read methods below answer these records from the captured fixture tables
///  and pass attempt records to the shared rejection check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord, CapturedBytes, ProcessOutcome } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    CapturedBytes,
    ProcessOutcome,
};

/// Import the fixture lookup tables and captured result type.
/// What:
///     `CapturedResult` and `FixtureReadsData` hold every captured external read.
/// Why:
///     Each trait method resolves its call from these tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FixtureReadsData } from './fixture-cases.ts';
/// ```
use crate::concurrent_observations_fixture_cases::{
    CapturedResult,
    FixtureReadsData,
    FixtureShowPushNotices,
    map_key,
};
/// What:
///  `classify_leftovers` sorts leftover filesystem entries into the invariant's categories,
///  and `rejection_reached_person` says whether a rejected commit's message reached a person.
///  Its sibling `map_key` in the fixture cases module keys the captured read tables.
/// Why:
///  the two trait methods below delegate to these two helpers,
///  so the fixture reads classify and judge exactly as the live reads do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classifyLeftovers, rejectionReachedPerson } from './fixture-pure-reads.ts';
/// ```
use crate::concurrent_observations_fixture_pure_reads::{
    classify_leftovers,
    rejection_reached_person,
};

/// Import the repository boundary and read trait under test.
/// What:
///     `HistoryCommit`,
///     `MergeOutcome`,
///     `ObservationRepositoryReads` and `ScenarioRepository` define the replay contract.
/// Why:
///     The fixture reader implements the same trait the observation modules await.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HistoryCommit } from './git-read-fixture.ts';
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    HistoryCommit,
    MergeOutcome,
    ObservationRepositoryReads,
    ScenarioRepository,
};

/// What:
///  Replays captured reads for one fixture case.
/// Why:
///  It lets the real observation logic run deterministically against the TypeScript corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FixtureReads { constructor(private reads: FixtureReadsData) {} }
/// ```
#[derive(Clone, Debug)]
pub struct FixtureReads {
    /// Captured reads for the current case.
    reads: FixtureReadsData,
}

/// Methods that create and inspect the replay reader.
impl FixtureReads {
    /// What:
    ///  Create one replay reader from a case's captured read tables.
    /// Why:
    ///  Tests pass one reader to every observation call of a case.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new FixtureReads(case.reads)
    /// ```
    pub fn new(reads: FixtureReadsData) -> Self {
        return Self {
            reads,
        };
    }

    /// What:
    ///  Expose the captured tables mutably for a focused fixture control.
    /// Why:
    ///  Tests may replace one captured read without changing the corpus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reads.process['git\u001fverify-commit'] = { ok: ... }
    /// ```
    pub fn reads_mut(&mut self) -> &mut FixtureReadsData {
        return &mut self.reads;
    }
}

/// What:
///  Look up one captured result by key and reject a missing fixture entry.
/// Why:
///  A missing entry means the observation asked for a read the TypeScript capture did not record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = table[key]; if (entry === undefined) throw new Error(`missing ${key}`);
/// ```
fn lookup<'table, T>(
    table: &'table BTreeMap<String, CapturedResult<T>>,
    lookup_key: &str,
    kind: &str,
) -> Result<&'table CapturedResult<T>, String> {
    // What: Return the captured entry or name the missing table and key.
    // Why: Failing loudly keeps a fixture gap from looking like a passing observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return table.get(key) ?? throwMissing(kind, key);
    // ```
    return match table.get(lookup_key) {
        Some(entry) => Ok(entry),
        None => Err(format!("fixture has no {kind} read for {lookup_key:?}")),
    };
}

/// What:
///  Convert a captured result holding optional captured bytes into optional byte vectors.
/// Why:
///  Trait tree and worktree reads return owned bytes rather than the fixture wire wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// result.ok === null ? null : [...result.ok.data]
/// ```
fn optional_bytes(
    result: CapturedResult<Option<CapturedBytes>>
) -> Result<Option<Vec<u8>>, String> {
    // What: Keep absent values and unwrap present Buffer wire bytes.
    // Why: The boundary uses plain byte vectors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result.ok?.data ?? null;
    // ```
    return match result {
        CapturedResult::Ok {
            ok,
        } => Ok(ok.map(|bytes| return bytes.0)),
        CapturedResult::Error {
            error,
        } => Err(error),
    };
}

/// What:
///  Build the lookup parts for one process call.
/// Why:
///  Process reads are keyed by executable and complete argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [program, ...args].join('\u001f')
/// ```
fn process_key(
    program: &Path,
    args: &[String],
) -> String {
    // What: Collect the executable spelling followed by each argument part.
    // Why: The captured corpus stores process keys with the same unit separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = [String(program), ...args];
    // ```
    let mut parts: Vec<String> = Vec::new();
    parts.push(program.to_string_lossy().into_owned());
    for argument in args {
        parts.push(argument.clone());
    }
    return map_key(parts.as_slice());
}

/// The trait implementation that replays captured external reads.
impl ObservationRepositoryReads for FixtureReads {
    /// What:
    ///  Return the captured local history or its rejection.
    /// Why:
    ///  Observation reads history once per run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.history
    /// ```
    async fn read_history(
        &self,
        _repository: &ScenarioRepository,
    ) -> Result<Vec<HistoryCommit>, String> {
        // What: Require the captured history result.
        // Why: A missing entry names the missing read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reads.history === undefined) throw new Error('missing history');
        // ```
        let Some(result) = self.reads.history.as_ref() else {
            return Err(String::from("fixture has no history read"));
        };
        return result.clone().into_result();
    }

    /// What:
    ///  Return captured bytes or absence for one commit path.
    /// Why:
    ///  Landed,
    ///  parent and base bytes reduce to content digests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.treeBytes.get(key)
    /// ```
    async fn tree_bytes(
        &self,
        _repository: &ScenarioRepository,
        commit: &str,
        path: &str,
    ) -> Result<Option<Vec<u8>>, String> {
        // What: Build the commit and path lookup key.
        // Why: Captured tree reads are keyed by those two values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lookupKey = [commit, path].join('\u001f');
        // ```
        let parts: Vec<String> = vec![String::from(commit), String::from(path)];
        let lookup_key: String = map_key(parts.as_slice());
        let result: &CapturedResult<Option<CapturedBytes>> =
            lookup(&self.reads.tree_bytes, lookup_key.as_str(), "tree bytes")?;
        return optional_bytes(result.clone());
    }

    /// What:
    ///  Return the captured ancestry answer or rejection.
    /// Why:
    ///  Remote and local ancestry are separate captured entries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.isAncestor.get([side, oid, ref].join('\u001f'))
    /// ```
    async fn is_ancestor(
        &self,
        repository: &ScenarioRepository,
        git_dir: Option<&Path>,
        oid: &str,
        reference: &str,
    ) -> Result<bool, String> {
        // What: Choose the local or remote side and reject an unexpected remote path.
        // Why: The corpus stores remote and local ancestry under different keys.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const side = gitDir === undefined ? 'local' : 'remote';
        // ```
        let side: &str = match git_dir {
            Some(path) => {
                if path != repository.remote.as_path() {
                    return Err(format!(
                        "fixture expected remote Git directory {}, got {}",
                        repository.remote.display(),
                        path.display()
                    ));
                }
                "remote"
            }
            None => "local",
        };
        // What: Look up the ancestry result by side,
        //  commit and reference.
        // Why: Repeated ancestry checks share one deterministic answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = [side, oid, reference];
        // ```
        let parts: Vec<String> = vec![
            String::from(side),
            String::from(oid),
            String::from(reference),
        ];
        let lookup_key: String = map_key(parts.as_slice());
        let result: &CapturedResult<bool> =
            lookup(&self.reads.is_ancestor, lookup_key.as_str(), "ancestry")?;
        return result.clone().into_result();
    }

    /// What:
    ///  Return captured changed paths for one commit and first parent.
    /// Why:
    ///  Landing scope compares changed paths with selected paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.changedPaths.get([commit.oid, commit.parent ?? ''].join('\u001f'))
    /// ```
    async fn changed_paths(
        &self,
        _repository: &ScenarioRepository,
        commit: &HistoryCommit,
    ) -> Result<Vec<String>, String> {
        // What: Build the commit and first-parent lookup key.
        // Why: An in-place amend asks about the same commit with its replaced parent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = [commit.oid, commit.parent ?? ''];
        // ```
        let parent_text: &str = commit.parent.as_deref().unwrap_or("");
        let parts: Vec<String> = vec![commit.oid.clone(), String::from(parent_text)];
        let lookup_key: String = map_key(parts.as_slice());
        let result: &CapturedResult<Vec<String>> = lookup(
            &self.reads.changed_paths,
            lookup_key.as_str(),
            "changed paths",
        )?;
        return result.clone().into_result();
    }

    /// What:
    ///  Return one captured first-parent chain.
    /// Why:
    ///  Acceptable content and later capture checks walk preparation bases.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.firstParentChain.get([newest, oldest].join('\u001f'))
    /// ```
    async fn first_parent_chain(
        &self,
        _repository: &ScenarioRepository,
        newest: &str,
        oldest: &str,
    ) -> Result<Vec<String>, String> {
        // What: Build the newest and oldest lookup key.
        // Why: Captured chains are keyed by their two ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = [newest, oldest];
        // ```
        let parts: Vec<String> = vec![String::from(newest), String::from(oldest)];
        let lookup_key: String = map_key(parts.as_slice());
        let result: &CapturedResult<Vec<String>> = lookup(
            &self.reads.first_parent_chain,
            lookup_key.as_str(),
            "first-parent chain",
        )?;
        return result.clone().into_result();
    }

    /// What:
    ///  Return one captured three-way merge outcome matched by its byte inputs.
    /// Why:
    ///  Merge results cannot be keyed by commit alone because several bases merge the same bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.mergeOnto.find(entry => equalBytes(entry, current, base, other)).outcome
    /// ```
    async fn merge_onto(
        &self,
        _repository: &ScenarioRepository,
        current: &[u8],
        base: &[u8],
        other: &[u8],
    ) -> Result<MergeOutcome, String> {
        // What: Find the entry whose three byte inputs equal this call.
        // Why: Each captured outcome depends on all three inputs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = reads.mergeOnto.find(entry => entry.current.equals(current) && ...);
        // ```
        for entry in &self.reads.merge_onto {
            let matches: bool = entry.current.0.as_slice() == current
                && entry.base.0.as_slice() == base
                && entry.other.0.as_slice() == other;
            if !matches {
                continue;
            }
            return match &entry.outcome {
                crate::concurrent_observations_fixture_cases::FixtureMergeOutcome::Merged {
                    bytes,
                } => Ok(MergeOutcome::Merged {
                    bytes: bytes.0.clone(),
                }),
                crate::concurrent_observations_fixture_cases::FixtureMergeOutcome::Conflict => {
                    Ok(MergeOutcome::Conflict)
                }
            };
        }
        return Err(format!(
            "fixture has no merge outcome for inputs of {} {} {} bytes",
            current.len(),
            base.len(),
            other.len()
        ));
    }

    /// What:
    ///  Return captured checked Git text or its rejection.
    /// Why:
    ///  Leftover references and staged paths use checked Git text reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.gitText.get(args.join('\u001f'))
    /// ```
    async fn git_text(
        &self,
        _repository: &ScenarioRepository,
        args: Vec<String>,
    ) -> Result<String, String> {
        // What: Build the argument lookup key.
        // Why: Captured Git text reads are keyed by their complete argument list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lookupKey = args.join('\u001f');
        // ```
        let lookup_key: String = map_key(args.as_slice());
        let result: &CapturedResult<String> =
            lookup(&self.reads.git_text, lookup_key.as_str(), "Git text")?;
        return result.clone().into_result();
    }

    /// What:
    ///  Return one captured settled process outcome or its rejection.
    /// Why:
    ///  Signature verification and repository fsck read settled outcomes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.process.get([program, ...args].join('\u001f'))
    /// ```
    async fn run_process(
        &self,
        program: &Path,
        args: Vec<String>,
        _cwd: &Path,
        _env: &BTreeMap<String, String>,
    ) -> Result<ProcessOutcome, String> {
        // What: Build the executable and argument lookup key.
        // Why: Captured process outcomes are keyed by that call identity.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lookupKey = [String(program), ...args].join('\u001f');
        // ```
        let lookup_key: String = process_key(program, args.as_slice());
        let result: &CapturedResult<ProcessOutcome> =
            lookup(&self.reads.process, lookup_key.as_str(), "process")?;
        return result.clone().into_result();
    }

    /// What:
    ///  Return captured checked process bytes or its rejection.
    /// Why:
    ///  Staged blob reads require exact bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.processBytes.get([program, ...args].join('\u001f'))
    /// ```
    async fn run_bytes(
        &self,
        program: &Path,
        args: Vec<String>,
        _cwd: &Path,
        _env: &BTreeMap<String, String>,
    ) -> Result<Vec<u8>, String> {
        // What: Build the executable and argument lookup key.
        // Why: Captured byte reads share the process key shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lookupKey = [String(program), ...args].join('\u001f');
        // ```
        let lookup_key: String = process_key(program, args.as_slice());
        let result: &CapturedResult<CapturedBytes> = lookup(
            &self.reads.process_bytes,
            lookup_key.as_str(),
            "process bytes",
        )?;
        return match result.clone().into_result() {
            Ok(bytes) => Ok(bytes.0),
            Err(error) => Err(error),
        };
    }

    /// What:
    ///  Return captured worktree bytes or absence for one path.
    /// Why:
    ///  Worktree expectations compare final bytes with harness intent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.worktree.get(path)
    /// ```
    async fn read_worktree(
        &self,
        _repository: &ScenarioRepository,
        path: &str,
    ) -> Result<Option<Vec<u8>>, String> {
        // What: Look up the captured worktree read by relative path.
        // Why: Worktree observations identify files by repository-relative names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = reads.worktree.get(path);
        // ```
        let result: &CapturedResult<Option<CapturedBytes>> =
            lookup(&self.reads.worktree, path, "worktree")?;
        return optional_bytes(result.clone());
    }

    /// What:
    ///  Return the captured recursive common-directory listing or its rejection.
    /// Why:
    ///  Leftover classification consumes those relative entries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.commonEntries
    /// ```
    async fn read_common_entries(
        &self,
        _common_dir: &Path,
    ) -> Result<Vec<String>, String> {
        // What: Require the captured listing result.
        // Why: A missing entry names the missing read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reads.commonEntries === undefined) throw new Error('missing common entries');
        // ```
        let Some(result) = self.reads.common_entries.as_ref() else {
            return Err(String::from("fixture has no common entries read"));
        };
        return result.clone().into_result();
    }

    /// What:
    ///  Replay the sibling leftover-classification check for captured entries.
    /// Why:
    ///  The observation module delegates root classification through the typed seam.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return classifyLeftovers(entries)
    /// ```
    fn classify_leftovers(
        &self,
        entries: &[String],
    ) -> Vec<String> {
        // What: Run the captured-replay sibling classifier over the entries.
        // Why: The observation module no longer duplicates its rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return classifyLeftovers(entries);
        // ```
        return classify_leftovers(entries);
    }

    /// What:
    ///  Replay the sibling push-rejection surfacing check for one attempt.
    /// Why:
    ///  Attempt observation delegates the pure rejection predicate through the typed seam.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return rejectionReachedPerson({ attempt, attempts, auxiliaries })
    /// ```
    fn rejection_reached_person(
        &self,
        attempt: &AttemptRecord,
        attempts: &[AttemptRecord],
        auxiliaries: &[AuxiliaryRecord],
    ) -> bool {
        // What: Run the captured-replay sibling rejection check.
        // Why: The observation module no longer duplicates its rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return rejectionReachedPerson({ attempt, attempts, auxiliaries });
        // ```
        return rejection_reached_person(attempt, attempts, auxiliaries);
    }

    /// What:
    ///  Return the captured service settlement result or its rejection.
    /// Why:
    ///  Run observation reads unsettled records and rejection text from this call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return reads.settleServiceWork
    /// ```
    async fn settle_service_work(
        &self,
        _git_dir: &Path,
    ) -> Result<Vec<String>, String> {
        // What: Require the captured settlement result.
        // Why: A missing entry names the missing read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reads.settleServiceWork === undefined) throw new Error('missing settle result');
        // ```
        let Some(result) = self.reads.settle_service_work.as_ref() else {
            return Err(String::from("fixture has no service settle read"));
        };
        return result.clone().into_result();
    }

    /// What:
    ///  Apply the captured notice-display effect or return its rejection.
    /// Why:
    ///  Showing a notice may append one auxiliary command to the ledger.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (effect.auxiliary !== null) ledger.addAuxiliary(effect.auxiliary);
    /// ```
    async fn show_push_notices(
        &self,
        _repository: &ScenarioRepository,
        ledger: &mut WorkloadLedger,
    ) -> Result<(), String> {
        // What: Require the captured notice-display result.
        // Why: A missing entry names the missing read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reads.showPushNotices === undefined) throw new Error('missing notice effect');
        // ```
        let Some(result) = self.reads.show_push_notices.as_ref() else {
            return Err(String::from("fixture has no notice display read"));
        };
        // What: Convert the captured effect into the boundary result.
        // Why: A rejection propagates and a success may add its captured auxiliary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const effect = await result;
        // ```
        let effect: FixtureShowPushNotices = result.clone().into_result()?;
        if let Some(auxiliary) = effect.auxiliary {
            ledger.add_auxiliary(auxiliary);
        }
        return Ok(());
    }
}
