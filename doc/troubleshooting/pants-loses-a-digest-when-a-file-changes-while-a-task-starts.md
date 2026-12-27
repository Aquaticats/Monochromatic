# Pants 2.34.0 loses a file digest when a file changes during a snapshot and a crate task ends red

Status:
unapproved and non-final.
**Written by Claude**.
The source trace was read from Pants `release_2.34.0` (commit `a174b8e950d2ca828c353f5353a6dd75129815de`).
The single-process harness and the two-Pants-process harness ran on rented Google Cloud machines on 2026-12-27.
The repository applies the consumer-side one-more-start workaround in `package/monorepo-task/core-exec`.
Open work is named under "What does not work" and "Upstream filing decision".

## Symptom

A Pants process running a workspace `adhoc_tool` task can end before the task's own program starts,
red with Pants's lost-digest answer.
In run 52100239504 of branch `perf/monorepo-task-core-exec-two-namespace-machines-for-a-long-rust-job`
on 2026-12-27,
job "Rust crate tests (1/2)" line 10066 on,
`package/desktop-notification/core-rust:test` ended that way:

```text
# GitHub run 52100239504, job "Rust crate tests (1/2)", package/desktop-notification/core-rust:test
11:19:43.71 [INFO] Starting: Running the `adhoc_tool` at package/desktop-notification/core-rust:test
11:19:44.11 [INFO] Filesystem changed during run: retrying `@rule(pants.backend.adhoc.adhoc_tool.run_in_sandbox_request())` in 500ms...
11:19:44.12 [INFO] Canceled: Running the `adhoc_tool` at package/desktop-notification/core-rust:test (0.4s)
11:19:44.63 [INFO] Starting: Running the `adhoc_tool` at package/desktop-notification/core-rust:test
11:19:44.69 [INFO] Completed: Running the `adhoc_tool` at package/desktop-notification/core-rust:test (0.1s)
IntrinsicError: Could not identify a process to backtrack to for: Missing digest: An error occurred when attempting to materialize a working directory at "/tmp/pants-sandbox-UKXzTo": Was not present in the local store: Digest { …, size_bytes: 177 }
```

No test ran and no `cargo nextest` line appears before the answer.
The same answer appeared in a minimal project when one file smaller than 512 KiB was replaced while Pants
snapshotted it;
the 64 KiB harness failed 7 of 9 tries,
with `size_bytes: 65541` in place of 177.
The answer is also reported upstream in open issues
[19748](https://github.com/pantsbuild/pants/issues/19748)
and [21497](https://github.com/pantsbuild/pants/issues/21497).

Pants's `maybe_backtrack` only looks for a live `ExecuteProcess` whose output digest is the missing digest
([`context.rs`][context]).
A file read from the workspace is stored by a `DigestFile` node,
not by a process,
so when its bytes are absent Pants cannot identify a producer to restart and throws this answer.
The file whose change Pants saw in run 52100239504 was not identified.
What was ruled out:

- The concurrent crates in that shard were `package/ide/app`,
  `package/git-policy/cli.fuzz`,
  `package/zfs/request-to-openzfs-kernel-device` and `package/music-player/truepeak-core`;
  `package/waiting-in-tests/core-rust` ended at 11:19:43.46.
  Their `BUILD` files and writes put their work under their own `target` folders or sandbox or temporary
  folders,
  and none names a path in `package/desktop-notification/core-rust/BUILD`'s
  `workspace_invalidation_sources`.
- The root files that target watches (`pants.toml`,
  `.gitignore`,
  the lock files and the Oxlint configs)
  have no writer among those tasks;
  they read them.
- Every Pants process writes `dist/codegen` at the repository root through `Workspace.write_digest`,
  and `package/desktop-notification/core-rust/BUILD`'s globs do not include `dist/`.
- `workspace_invalidation_sources` and the source snapshot of `package/desktop-notification/core-rust`
  at the run's commit `bf5bc5a6b848eceb5865066ed271f6427b265c9a` hold no tracked file of 177 bytes:
  the smallest non-symlink file is 609 bytes and the directory protos of that tree are not 177 bytes.
  An untracked file in a watched path or a write not found by this reading is still open.
- The crate's own Cargo command does create `target/` inside the crate folder while running in the workspace;
  Pants watched that folder through its source snapshot `Scandir`,
  which can explain a retry,
  but `target/**` is excluded from the sources and is not a file named by this missing digest.

No change of ours wrote into another crate's watched path in that run,
so no site of ours was mended.

## Root cause

### Pants hashes a small file and then discards the result of storing its bytes

`DigestFile` reads one workspace file through `Store::store_file`
([`digest_file.rs`][digest-file]):

```rust
// src/rust/engine/src/nodes/digest_file.rs (release_2.34.0, lines 22-31)
impl DigestFile {
    pub(super) async fn run_node(self, context: Context) -> NodeResult<hashing::Digest> {
        let path = context.core.vfs.file_path(&self.file);
        context
            .core
            .store()
            .store_file(true, false, path)
            .map_err(throw)
            .await
    }
}
```

`ByteStore::store` hashes the file in a first pass.
For a file of at least `LARGE_FILE_SIZE_LIMIT` (512 KiB) it stores through the filesystem store and
propagates the result with `?`.
For a smaller file it calls `dbs.store(...)` and throws its result away with `let _ =`
([`local.rs` lines 883 to 928][store-file]):

```rust
// src/rust/fs/store/src/local.rs (release_2.34.0, lines 902-928)
        if ByteStore::should_use_fsdb(entry_type, digest.size_bytes) {
            self.inner
                .file_fsdb
                .store(
                    initial_lease,
                    src_is_immutable,
                    digest,
                    &self.inner.file_source,
                    src,
                )
                .await?;
        } else {
            let dbs = match entry_type {
                EntryType::Directory => self.inner.directory_lmdb.clone()?,
                EntryType::File => self.inner.file_lmdb.clone()?,
            };
            let _ = dbs
                .store(initial_lease, src_is_immutable, digest, move || {
                    // NB: This file access is bounded by the number of blocking threads on the runtime, and
                    // so we don't bother to acquire against the file handle limit in this case.
                    std::fs::File::open(&src)
                })
                .await;
        }

        Ok(digest)
```

The store reads the file a second time and compares its bytes with the hash from the first pass
([`sharded_lmdb` lines 747 to 828][sharded-store],
[`hashing` lines 365 to 382][sync-verified-copy]):

```rust
// src/rust/sharded_lmdb/src/lib.rs (release_2.34.0, lines 772-797)
                            // Second pass: copy into the reserved memory.
                            let mut writer = txn
                                .reserve(
                                    db,
                                    &effective_key,
                                    expected_digest.size_bytes,
                                    WriteFlags::NO_OVERWRITE,
                                )?
                                .writer();
                            let mut read =
                                data_provider().map_err(|e| format!("Failed to read: {e}"))?;
                            let should_retry = !sync_verified_copy(
                                expected_digest,
                                data_is_immutable,
                                &mut read,
                                &mut writer,
                            )
                            .map_err(|e| {
                                format!("Failed to copy from {read:?} or store in {env:?}: {e:?}")
                            })?;

                            if should_retry {
                                let msg = format!("Input {read:?} changed while reading.");
                                log::debug!("{msg}");
                                return Err(StoreError::Retry(msg));
                            }
```

After eleven retries with mismatched bytes,
`ShardedLmdb::store` returns `Err(msg)`
([`sharded_lmdb` lines 811 to 828][sharded-store]).
`ByteStore::store` discards that error and returns `Ok(digest)` for the bytes hashed in the first pass,
which were never stored.

### The snapshot keeps the absent digest, and materialization cannot backtrack to a file

A later attempt to materialize a snapshot containing that digest asks the store for the bytes.
The workspace runner prepares its sandbox before starting the task
([`workspace.rs` lines 96 to 108][workspace-run]):

```rust
// src/rust/process_execution/src/workspace.rs (release_2.34.0, lines 96-108)
                let exclusive_spawn = prepare_workdir(
                    tempdir.path().to_owned(),
                    &self.work_dir_base,
                    &req,
                    req.input_digests.inputs.clone(),
                    &self.store,
                    self.sandboxer.as_ref(),
                    &self.named_caches,
                    &self.immutable_inputs,
                    None,
                    None,
                )
                .await?;
```

The sandboxer reports that the working directory cannot be materialized.
`prepare_workdir` asks `ensure_downloaded`,
receives the typed `StoreError::MissingDigest`,
and returns the error naming the working directory and the digest
([`local.rs` lines 720 to 758][materialize]):

```rust
// src/rust/process_execution/src/local.rs (release_2.34.0, lines 720-722, 750-758)
        let materialize_error = |se: StoreError| {
            CapturedWorkdirError::from(se.enrich(format!("An error occurred when attempting to materialize a working directory at {workdir_path:#?}").as_str()))
        };
        // ...
                if let Err(se @ StoreError::MissingDigest(..)) = store
                    .ensure_downloaded(HashSet::new(), HashSet::from([persisted_digest.clone()]))
                    .await
                {
                    return Err(materialize_error(se));
                }
```

The engine handles that `Failure::MissingDigest` in `SessionCore::maybe_backtrack`
([`context.rs` lines 907 to 952][context]):

```rust
// src/rust/engine/src/context.rs (release_2.34.0, lines 913-923, 941-952)
        let digest = if let Err(Failure::MissingDigest(_, d)) = result.as_ref() {
            *d
        } else {
            return result;
        };

        // Locate live source(s) of this Digest and their backtracking levels.
        let mut candidate_roots = Vec::new();
        self.core.graph.visit_live(context, |k, v| match k {
            NodeKey::ExecuteProcess(p) if v.digests().contains(&digest) => {
                if let NodeOutput::ProcessResult(pr) = v {
                    candidate_roots.push((p.clone(), pr.backtrack_level));
                }
            }
            _ => (),
        });
        // ...
            } else {
                // There are no live or invalidated sources of this Digest. Directly fail.
                return result.map_err(|e| {
                    // ...
                    throw(format!(
                        "Could not identify a process to backtrack to for: {e}{suffix}"
                    ))
                });
            }
```

A digest produced by `DigestFile` from a workspace file has no `ExecuteProcess` producer,
so `candidate_roots` is empty and Pants throws the answer quoted under "Symptom" instead of retrying
the snapshot.

When the filesystem watcher reports a change while a rule runs,
the graph retries the rule after its invalidation delay
([`graph.rs` lines 531 to 545][graph-retry]):

```rust
// src/rust/graph/src/lib.rs (release_2.34.0, lines 540-545)
                    info!(
                        "Filesystem changed during run: retrying `{}` in {:?}...",
                        node, self.invalidation_delay
                    );
                    sleep(self.invalidation_delay).await;
                    // fall through and retry
```

In run 52100239504 that retry line precedes the cancelled process and the second start that ended with the
missing digest.
With the watcher disabled in the minimal harness,
a file rewritten during its snapshot leaves no retry to
heal the digest,
and the answer is frequent (7 of 9 tries).

## Verification

Versions under test:
Pants 2.34.0,
tag `release_2.34.0`,
commit `a174b8e950d2ca828c353f5353a6dd75129815de`,
Linux x64 asset `pants.2.34.0-cp314t-linux_x86_64`
with SHA-256 `32c085bfdf3e35ea2bb604fb13561368eb3e6dce82846ca177cf88a33e11590d`
from `chromapm.lock.json`,
on rented Google Cloud Ubuntu 24.04 machines,
under the repository's pinned Pants install and Node 26.15.1.

### One Pants process with a file rewritten during its snapshot

The harness is a minimal project with its own `pants.toml` (`pants_version = "2.34.0"`,
`backend_packages = ["pants.backend.experimental.adhoc"]`,
`pants_ignore = [".*/"]`,
`watch_filesystem = false`,
`[environments-preview.names] workspace = "//:workspace"`) and this `BUILD`:

```python
# fixture project BUILD
experimental_workspace_environment(name="workspace")
system_binary(name="bash", binary_name="bash", fingerprint_args=["--version"])
files(name="sources", sources=["input.txt"])

adhoc_tool(
    name="test",
    runnable="//:bash",
    args=["-c", "cat input.txt >/dev/null; echo crate-program-ran"],
    execution_dependencies=[":sources"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["input.txt"],
    timeout=900,
    log_output=True,
)
```

The loop starts when Pants prints `Using sandboxer socket path`,
then for a chosen burst atomically replaces
`input.txt` with a 64 KiB line carrying a new counter,
and stops.
Each trial uses its own local store and runs
`pants --no-pantsd --no-local-cache --no-watch-filesystem --local-store-dir=<trial store> export-codegen //:test`.

Patterns that work cleanly:

- A warm-up run without the loop exits 0 and prints `crate-program-ran`.
- Two of the nine loop trials also passed,
  when the snapshot read one version for both passes.

Patterns that fail:

- Seven of nine loop trials ended exit 1 with the exact answer;
  the failed trials were 0.2 s burst trials 2 and 3,
  all three 0.5 s burst trials,
  and 1.0 s burst trials 7 and 9.
  The first failed trial printed:

```text
# Pants 2.34.0, fixture project, 64 KiB input.txt rewritten during snapshot
12:43:22.68 [INFO] Starting: Running the `adhoc_tool` at //:test
12:43:22.68 [INFO] Completed: Running the `adhoc_tool` at //:test (0.0s)
12:43:22.68 [ERROR] 1 Exception encountered:

Engine traceback:
  in `export-codegen` goal

IntrinsicError: Could not identify a process to backtrack to for: Missing digest: An error occurred when attempting to materialize a working directory at "/tmp/pants-sandbox-nvg6eH": Was not present in the local store: Digest { hash: Fingerprint<911031dff5f913a8d9f20f54b81010c8fb5cc8e59fb580b2f51dc2edb2fb9d70>, size_bytes: 65541 }, with workunit: Workunit { name: "process", level: Debug, span_id: SpanId(3519822964855279031), parent_ids: [SpanId(3436121691985040283)], state: Started { start_time: SystemTime { tv_sec: 1798375402, tv_nsec: 680532804 }, blocked: false }, metadata: Some(WorkunitMetadata { desc: Some("Scheduling: Running the `adhoc_tool` at //:test"), message: None, stdout: None, stderr: None, local_command: None, local_action: None, remote_command: None, remote_action: None, artifacts: [], user_metadata: [] }) }

12:43:22.69 [INFO] Waiting for shutdown of: ["pants_run_2026_12_27_12_43_22_347_bdda16852cf947be90183905be997558", "streaming_workunit_handler_session"]
```

### Two Pants processes in one checkout, before and after the change

The fixture is a real one-test Rust crate in `crate-a/` with `Cargo.lock` generated by
`cargo generate-lockfile --offline` and `pants.toml` with `watch_filesystem = false` and one shared local store.
Process B runs `pants --no-pantsd --no-local-cache export-codegen //:writer`;
the `writer.sh` task atomically replaces `crate-a/shared.txt` with a new 500,000 byte line in a loop
(under Pants's 512 KiB small-file store threshold).
Process A is `outcomeOfCrate` from `package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-one-crate.ts`
with `runTest: runCrateTest`,
which runs `pants --no-pantsd export-codegen //crate-a:test`.
The fixture `crate-a` test target runs `cargo nextest run --locked --offline`.
The writer is stopped when the workaround prints its restart line,
and 0.5 s later process A starts the task
once more.

Before the change,
at commit `957750dbb44`:

```text
# two-Pants-process harness on 957750dbb44, five attempts
SUMMARY={"attempts":5,"red":4,"passed":1,"restarted":0,"printedRestart":0}
ATTEMPT={"attempt":1,"verdict":"failed","reason":"its test task ended with exit status 1","failing":["13:16:28.16 [ERROR] 1 Exception encountered:","IntrinsicError: Could not identify a process to backtrack to for: Missing digest: An error occurred when attempting to materialize a working directory at \"/tmp/pants-sandbox-iVo5Pp\": Was not present in the local store: Digest { hash: Fingerprint<c337d5f33e852f9ed3b205a7a8f466fb9db4a3bcc53de138940d0d"],"restarted":false,"printedRestart":false,"writerExit":0}
```

After the change,
at code commit `5882f963de56ddb31193c3c7d2f4777fff8948ec`:

```text
# two-Pants-process harness after the change, five attempts
ATTEMPT={"attempt":1,"verdict":"passed","reason":"","failing":[],"restarted":false,"printedRestart":false,"writerExit":0}
ATTEMPT={"attempt":2,"verdict":"passed","reason":"","failing":[],"restarted":false,"printedRestart":false,"writerExit":0}
ATTEMPT={"attempt":3,"verdict":"passed","reason":"","failing":[],"restarted":true,"printedRestart":true,"writerExit":0}
ATTEMPT={"attempt":4,"verdict":"passed","reason":"","failing":[],"restarted":true,"printedRestart":true,"writerExit":0}
ATTEMPT={"attempt":5,"verdict":"passed","reason":"","failing":[],"restarted":true,"printedRestart":true,"writerExit":0}
SUMMARY={"attempts":5,"red":0,"passed":5,"restarted":3,"printedRestart":3}
```

The printed line in each restarted attempt is:

```text
# core-exec crate group output on the restarted attempt
Pants lost a digest before the crate's program began; starting this crate's test task once more (workaround for Pants 2.34.0)
```

## Verified workarounds

### Restart a crate's test task once, only for the exact answer and only before its program starts

The change in `package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-one-crate.ts` and
`package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-task.ts` makes `outcomeOfCrate` run its test
task once more when all of these hold:

- the run is red,
- its output contains `Could not identify a process to backtrack to for: Missing digest:` and
  `Was not present in the local store`,
- no line of its output is outside Pants's own log and exception lines,
  which is how the helper knows the
  crate's own program had not printed anything yet.

It prints this line into the crate's output group and runs the task one more time:

```text
# core-exec crate group output on the restarted attempt
Pants lost a digest before the crate's program began; starting this crate's test task once more (workaround for Pants 2.34.0)
```

It does not restart a task when the crate's program already printed anything,
when another answer appears,
or when a green crate is judged.
The unit test file `src/ci-push-checks-rust-tests-run.unit.test.ts` passed 24 tests on the rented machine.
The workaround goes when the locked Pants release stops returning a digest whose bytes it did not store and a
file rewritten during a task no longer answers with this lost-digest answer.
Its tradeoff:
a task that loses the same digest twice still ends red after one additional start,
and a Pants output line the helper does not recognize as Pants's own makes it treat the program as begun and
skip the restart.

### For a snapshot race in a controlled test environment, turn the filesystem watcher off

Running the harness with `--no-watch-filesystem` makes the lost digest reproducible (7 of 9 tries).
Tradeoff:
Pants does not retry a rule when a watched file changes,
so a test suite that expects edits during a run
cannot use this setting.
The production push-checks command keeps the watcher on,
and the two-Pants-process harness kept the decision
to restart at our boundary for the final answer.

## What does not work

- Letting a loop keep rewriting the file without stopping:
  with the watcher on,
  Pants kept printing `Filesystem changed during run: retrying` on every node and the
  run was killed at the script deadline without reaching the missing-digest answer.
- Expecting Pants to backtrack for a source file digest:
  `maybe_backtrack` only searches `NodeKey::ExecuteProcess` results,
  and a `DigestFile` result is not one.
- Using `--no-watch-filesystem` as the production answer:
  it removes the retries that heal ordinary editor and build changes during a run,
  and does not fix the
  discarded store error in `ByteStore::store`.
- Waiting for a release that has the `let _ = dbs.store(...)` fixed:
  the locked release is 2.34.0 and no setting avoids the answer;
  the workaround above stays until such a release is locked and checked by the reproduction.

## Upstream filing decision

Nothing was filed and nothing was posted.
`gh search issues --repo pantsbuild/pants --include-prs 'missing digest backtrack'`,
`'Filesystem changed during run'` and `'Could not identify a process to backtrack to'`
on 2026-12-27 found open issue [19748](https://github.com/pantsbuild/pants/issues/19748)
(`pants run` and `pants package` failing with backtrack due to missing digest)
and open issue [21497](https://github.com/pantsbuild/pants/issues/21497)
(sporadic `native_engine.IntrinsicError` on macOS with the same answer).
Neither thread names the discarded `ByteStore::store` error as the cause in the parts read.
The brief for this task also says to file nothing and comment nowhere.

`.out-of-scope/` was read on 2026-12-27 and holds files for other tools,
none for Pants.

The six constraints:

1. Upstream's fault:
   yes.
   `ByteStore::store` discards the `Err` returned by `ShardedLmdb::store` and returns the digest it hashed.
2. Upstream can fix it:
   yes.
   Propagating the store error,
   or retrying the file read in `ByteStore::store`,
   removes the absent digest.
3. Are they supporting this use case:
   workspace `adhoc_tool` tasks and a shared local store are documented uses of Pants.
4. Would the repo welcome our contribution:
   no for an agent-composed issue or comment.
   `docs/docs/contributions/index.mdx` line 48 at the tested commit says all community interactions must be
   composed by a human,
   and this brief forbids filing or commenting.
5. Will they likely fix it:
   unknown;
   issue 19748 is open,
   and no won't-fix or fix commit was found in the checked release.
6. Prototyped minimal fix:
   not done,
   because constraint 4 fails for an agent-composed filing;
   no upstream clone was edited.

Decision:
do not file or post anything.
A human who reports this needs to compose the issue and mention the source trace,
the single-process
reproduction and the consumer-side workaround above.

[digest-file]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/engine/src/nodes/digest_file.rs#L22-L31
[store-file]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/fs/store/src/local.rs#L883-L928
[sharded-store]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/sharded_lmdb/src/lib.rs#L747-L828
[sync-verified-copy]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/hashing/src/lib.rs#L365-L382
[workspace-run]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/process_execution/src/workspace.rs#L96-L108
[materialize]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/process_execution/src/local.rs#L720-L758
[context]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/engine/src/context.rs#L907-L952
[graph-retry]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/graph/src/lib.rs#L531-L545
