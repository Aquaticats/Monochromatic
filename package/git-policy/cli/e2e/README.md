# Concurrent-commit container suite

End-to-end workload replay for monochromatic-git-policy-cli concurrent commits.
It is the "Container end-to-end verification" part of
[`doc/decision/cli-git-concurrent-commits.md`](../../../../doc/decision/cli-git-concurrent-commits.md) and slice 8 of
[`doc/concurrent-commits-implementation-plan.md`](../doc/concurrent-commits-implementation-plan.md).
Fresh dummy repositories replay realistic concurrent-agent workloads through the native `git` wrapper (`src/`),
and an invariant checker judges every run.

## How to run

The [fixed replay inputs](../../cli.e2e/fixtures/concurrent-commit-suite/current-service/README.md)
cover the unsigned seed boundaries and the original example.

```sh
# package/git-policy/cli: run from the repository root
pants --no-pantsd run //package/git-policy/cli:test.e2e.concurrent.native
pants --no-pantsd run //package/git-policy/cli:test.e2e.concurrent.native -- --seed 1
pants --no-pantsd run //package/git-policy/cli:test.e2e.concurrent.native -- --seed 1 --scenario shared-file-overlapping-hunks
```

- `test:e2e:concurrent:native` depends on `test:e2e:concurrent:native:image`,
  which compiles the release executable from the checkout and builds the base image when it does not exist.
  Every run therefore tests the current source.
- Every run prints the selected wrapper and the executable it verified,
  its seed and a replay command,
  then one line per scenario and Git version,
  then a summary.
  The task exits non-zero when any scenario fails or errors.
- `--scenario` takes comma-separated scenario names;
  `--git` takes comma-separated Git releases,
  and the image provides its installed Git's release only (the report lines name it).
- The native executable is tested with the image's current Git and prints a warning on an older one without refusing
  it (owner decision,
  2026-11-04:
  "Raise minimum,
  drop the test,
  merely print a warning on older git and not refuse."),
  so the image no longer builds a second,
  oldest Git.
  On 2026-10-14 with seed 1,
  36 scenarios passed and 2 skipped.

The TypeScript wrapper that this suite first verified is retired;
its last commit is `f4fc1fa213ece65672e4314983a75266837892f9`,
and the sections that describe measurements say so where they cite it.

- `E2E_WRAPPER` (empty or `native`,
   the only wrapper) names the directory whose `git` shadows the real Git
  (the consumer checks the executable at startup).
  The first line reports the executable path and the ELF check.
- `test:e2e:concurrent:native:image` compiles the release `monochromatic-git-policy-cli` in the gate's base image
  (CachyOS with Rust,
  `native-test-base.Containerfile`)
  and links it as `/opt/native/bin/git` in a copy of the `cli-git-concurrent-e2e` base image,
  which starts from the same CachyOS image.
  The image also carries the Rust catalog,
  Git hook,
  editors and trace in `/fixture/e2e`.
  The offline run uses an init process to reap orphans.
  It needs no mounted checkout or Node runtime.
  `GIT_POLICY_NATIVE_IMAGE_TAG` names the native image's tag,
  so give independent experimental builds different tags.
- `test:e2e:concurrent:image` builds the base image alone (CachyOS,
  Git and `ssh-keygen`).
  It pulls the CachyOS `latest` tag and names the image after that pull and the Containerfile,
   so a new CachyOS image builds a new base and a trial build never replaces the image other runs use.

Regenerate the committed trace with real Git on the host.
It mines this checkout by default;
`--repository <path>` selects another checkout of the same history,
and `--limit` and `--revision` adjust the window.
Use `--output <file>` to inspect a new trace without replacing the committed one.

```sh
# package/git-policy/cli: bypasses the wrapper through /usr/bin/git
pants --no-pantsd run //package/git-policy/cli:e2e.concurrent.trace
```

## Commit service

Every commit the scenarios make lands through the resident commit service,
the wrapper's own `/opt/native/monochromatic-git-policy-cli`
started with the words `monochromatic-git-policy-cli service run` (`SERVICE_MODE_WORDS` in
`package/git-policy/cli.e2e/src/concurrent_service_model.rs`).
Each scenario starts its own service (`start_scenario_service` in `package/git-policy/cli.e2e/src/concurrent_service.rs`)
with its own runtime directory (`XDG_RUNTIME_DIR`) and a journal under `<scenario root>/service/journal`,
and stops it when the scenario ends,
so a scenario can freeze,
kill and restart its service without touching another scenario.
The container has no service manager,
so `restart` and `restartAfterExit` play the manager:
they remove the stale socket file (the service does not replace one) and start a clean process on the same journal.
The scenario's wrapper environment names the runtime directory.

A commit the service landed returns before its push.
The wrapper writes a `push-<oid>-<branch digest>` and a `maintenance-<oid>` record
under `<worktree git dir>/monochromatic-git-policy-cli/work/pending`.
The push suffix contains the first 16 lowercase hex characters of SHA-256 over the full branch reference,
so a push to another branch cannot fulfill this branch's claim.
The service runs both records on its own thread and moves them to `done` or `failed`.
`settleServiceWork` waits until no record is pending,
claimed or recovering
before the observation compares the remote with the local branch,
and the checker control waits before it tampers with the landed commit.
An unfinished record after the wait violates `after-commit-work-settles`.
A temporary file the writer has yet to publish is not a submitted job.
For a kill at a claim the suite waits for the service even after its caller has exited.
A terminal work record cannot stand in for a live claim.

For a killed client's scratch directory the control sets the test directory's age past the service's grace period,
then checks the real sweep.
A directory that survives the sweep still fails the test.

### Instruments

The wrapper runs no external hook program and no program a configuration names
(`doc/planning/cli-git-no-self-invocation-dispatcher.md`),
so hooks are no longer the suite's instrument for pausing,
killing or observing a commit.
The instruments that replace them add nothing to the release executables:

- The message editor (`commit_helper_editor_that_marks_two_points` in
  `package/git-policy/cli.e2e/src/commit_helper_editor_that_marks_two_points.rs`,
  installed under the file name `SCRIPTED_EDITOR_FILE_NAME` from
  `package/git-policy/cli.container-tests/src/concurrent_image_programs.rs`,
  selected with `-e` and `GIT_EDITOR`).
  The wrapper runs real Git in a scratch repository while it prepares a commit that asks for an editor,
  before anything is sent to the service,
  so the editor marks and holds two points of preparation,
  `editor-open` and `editor-written`,
  and can append a trailer to the message.
  A commit built with an editor is never sent for another tip:
  when the branch moved while the editor was open,
  the commit fails with the saved-message notice,
  so no scenario races a landing against a held editor.
- A frozen service (`SIGSTOP`,
  `stall` and `resume` in `package/git-policy/cli.e2e/src/concurrent_service.rs`,
  with queued starts in `package/git-policy/cli.e2e/src/concurrent_catalog_scenario_queue.rs`).
  A client prepares before it connects,
  so an open socket in the wrapper process (`holds_socket` and `wait_for_connection` in
  `package/git-policy/cli.e2e/src/concurrent_leftovers_connection.rs`)
  proves that its preparation ended and its commit waits at the service.
  Starting two agents under a freeze pins "both prepared before either landed";
  resuming lets them land in the order they connected.
  A freeze must stay under the client's ten-second start wait.
- A preparation-phase pause (`start_prepared_attempt` and `release_prepared_attempt` in
  `package/git-policy/cli.e2e/src/scenario_arrival_barrier_prepared_commit.rs`).
  `CLI_GIT_TEST_ONLY_PHASE_SIGNAL=service-prepared:pause:<directory>` holds a wrapper after it captured its changes
  and before the service receives its request.
  The shared-file scenarios hold both agents there,
  release the first and await its landing,
  then release the second to replay onto the branch.
- The branch moving (`kill_when_landed` in `package/git-policy/cli.e2e/src/scenario_arrival_barrier_landing_kill.rs`).
  The harness reads the loose reference file of the branch and freezes the service the moment it changes,
  so the agent is still alive in its exchange with the service when it is killed.
- The work records (`package/git-policy/cli.e2e/src/concurrent_report_work_record.rs` and
  `package/git-policy/cli.e2e/src/concurrent_report_work_record_wait.rs`).
  The `push-<oid>-<branch digest>` record is the durable trace of the after-commit work that the `post-commit` hook once observed:
  one settled record per landed commit stands for "post-commit ran once".
- External `SIGKILL` of the client's process group,
  or of the service,
  at a seeded offset or at an observable instant.
- The fault points of the release service (`CLI_GIT_TEST_ONLY_SERVICE_FAULT`,
  `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/how_a_control_ends_or_holds_the_background_commit_helper/service_fault.rs`):
  `after-objects`,
  `after-intent`,
  `after-ref`,
  `after-index` and `before-ack`.
  The variable is armed only by the harness,
  and only on the process a scenario starts for it.

A declared `postCommit` action in `monochromatic-git-policy-cli.config.jsonc` is not an instrument:
that facility was built and deleted on the owner's instruction,
and the key is a configuration error
(`src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/turning_settings_text_into_typed_settings.rs`,
`SPEC.md` "External hooks").

### Scenarios whose instrument no longer runs

`baseline-lint-staged` and `lint-staged-stash-concurrent` were written to drive lint-staged's backup-stash and
hide-unstaged sequence from a `pre-commit` config hook.
The wrapper runs no external hook,
so that sequence never runs and the two scenarios now check a partially staged index commit in a linked worktree
(`baseline-lint-staged`) and four concurrent commits beside one such index commit (`lint-staged-stash-concurrent`),
nothing about a stash.
They are kept because those commit shapes are live behavior,
and renaming them would break the seeds that name them;
a stash sequence run directly beside a commit is not covered by this suite.
`gc-prune-during-commits` had the same fault and was ported:
its commits now wait prepared at a frozen service while `git gc --prune=now` runs.

### Retired scenarios

- `reservation-after-lost-races` is retired:
  it asserted the landing reservation and the `race-lost` marker of the transaction route,
  which the service replaces.
  The property it guarded,
  that a commit which keeps losing races is not starved,
  holds by the queue's arrival order and the
  bound on prepared-again answers (`doc/planning/cli-git-resident-service.md`,
  "Service-side fixes of 0.5.6").
- `sigkill-prepare-commit-msg` is retired:
  between the `pre-commit` and `commit-msg` hooks it marked a point that the editor alone marks now,
  and `sigkill-editor-open` already kills there.
- The five `sigkill-phase-*` scenarios named transaction phases that the service path never reaches
  (the capture lock,
  the landing lock,
  the kept pack,
  the transaction journal).
  Their properties (no lost commit,
  no stray state,
  a consistent index,
  a pushed remote) are held by the `sigkill-service-*` scenarios and by `sigkill-queued`.

## Container

`concurrent-commits.Containerfile` builds `cli-git-concurrent-e2e`:

- Node,
  from the distribution's `nodejs` package (owner decision,
  2026-11-04:
  "We don't need to pin Node too.");
- Git,
  from the distribution's `git` package at `/usr/bin/git` (owner decision,
  2026-11-04:
  "We don't need to pin git
  because my current system is already using git latest."),
  whatever release that is;
  the suite reads it at run time;
- `ssh-keygen`,
  from `openssh`.

The wrapper's directory comes before `/usr/bin` on each scenario's `PATH`,
so the wrapper finds the packaged Git behind itself.
Pacman checks package signatures (`SigLevel = Required DatabaseOptional`).

The native image adds `/opt/native/bin/git`,
a link to the release executable,
on top of this image.

The native executable prints a warning on a Git older than the oldest release it draws no warning for and runs as usual
(`SPEC.md` "Compatibility and degradation"),
so the image carries one Git,
the distribution's current one.
The rest of this section records why the image once also carried 2.39.5 and 2.40.0:
the retired TypeScript wrapper degraded on them.
The `replayPlumbing` skips and the `replay-unavailable-*` scenarios below stay in the catalog for that history,
and no supported run exercises the `absent` ones.

For the retired wrapper,
Git 2.40.0 was the oldest release with every feature it used,
because it is the first whose `git merge-tree` accepts `--merge-base`:
`Documentation/RelNotes/2.40.0.adoc` says "`merge-tree` learns a new `--merge-base` option",
and `--write-tree` itself arrived in 2.38.0.
Git 2.39.5,
Debian bookworm's Git,
proved that the retired wrapper degraded without that option
(`SPEC.md` "Compatibility and degradation"):
a commit that loses a landing race fails fast with `concurrent-commit/head-moved` instead of replaying.
Git 2.55.0 is the current release;
it builds with its default Rust support enabled.
Config-based hooks (`hook.<name>.command`) arrived in Git 2.54.0,
so the config-hook scenarios skip on 2.39.5 and 2.40.0.

Each scenario declares how it depends on replay plumbing
(`ReplayPlumbingDependency` in `package/git-policy/cli.e2e/src/concurrent_catalog_git_version.rs`,
carried in each scenario row of `package/git-policy/cli.e2e/src/concurrent_catalog_scenario_catalog.rs`):

- `required`,
  the default,
  skips it on 2.39.5,
  where its commits that lose a landing race would fail fast by design;
- `unused` runs it on every Git that meets its `minimumGit`,
  because none of its commits can lose a landing race:
  the baselines,
  `branch-switch-during-commit`,
  the `sigkill-*` scenarios,
  and the `sigkill-service-*` scenarios;
- `absent` runs it only on 2.39.5,
  to prove the degradation:
  the `replay-unavailable-*` scenarios.

The run uses `podman run --memory=2g --cpus=2 --rm --network=none`.
`e2e/` is mounted read-only at `/fixture/e2e`,
and `package/caught-value/core` is mounted read-only at `/fixture/caught-value`
for `@monochromatic-dev/caught-value-core/ts`,
which the image resolves through a `/node_modules` symlink.
No host repository is mounted writable,
and no credentials enter the container.
Every scenario creates its own repository and local bare remote under `/work/<git-version>/<scenario>/`.

Measured image build times on this host:
255 s for a build that compiles both Git versions
(base images already pulled),
measured while the suite still packed the TypeScript wrapper into the image
(the rebuild after a new pack replaced only the tarball layer;
that layer no longer exists).

## Workloads

### Commit-shape trace

`mine_commit_shapes` runs `/usr/bin/git log --raw --numstat -M` over the newest 4000 non-merge commits
and writes `commit-shape-trace.json`.
The trace keeps shapes only:
files per commit,
path overlap through stable numeric path IDs,
blob sizes,
added and deleted line counts,
add,
modify,
delete,
and rename kinds,
file modes,
and binary flags.
It holds no file contents,
paths,
object IDs,
messages,
or author data.

Replay picks a seeded window of consecutive commits with 1 to 16 plain-file changes
and synthesizes content for each shape
(text sizes capped at 32 KiB,
binary sizes at 8 KiB).
Paths that must pre-exist are committed by real Git before the window.
Text always ends with exactly one LF,
so the default `final-newline` normalization never changes captured bytes.
A worker that touches a path another in-flight worker selected waits until that worker's wrapper holds a socket to the service
(`wait_for_connection` in `package/git-policy/cli.e2e/src/concurrent_leftovers_connection.rs`;
preparation,
which captures the bytes,
is over by then),
so every attempt commits exactly the bytes the harness wrote for it.
When the service sends a commit back because a path it names changed on the branch,
the wrapper merges the captured bytes onto the branch with the preparation base as merge base
and never reads the worktree again,
so a later worker's bytes cannot land under an earlier worker's message.
Such an attempt exits `0`,
exits `1` with the `concurrent-commit/replay-conflict` finding naming its path,
exits `1` with the `concurrent-commit/already-committed` finding when commits that landed meanwhile already hold
everything it changes,
or exits `1` with the plain "changed N times while this commit was being prepared" message when the service's bounded
retries ran out and nothing landed (`landed_or_conflicted` in
`package/git-policy/cli.e2e/src/concurrent_catalog_scenario_outcome.rs`).
A worker that deletes or renames away a path an in-flight worker creates
(or a path created by an in-flight worker before that one) waits until that worker's wrapper exited instead,
because until that commit lands the path is in neither the deleting commit's preparation base nor its worktree,
and native `git commit -- <path>` fails with "pathspec did not match" the same way.
The workload then stays a valid sequential-per-path history.
The staging commands (`git add`) of in-flight operations run one after another,
because native Git takes the shared index's `index.lock` for each add and refuses a second add with exit 128,
as `interleaved-index-writers` documents;
an add still runs while another operation's targeted commit is in flight,
including while the service holds the index for a landing.

### Scenario catalog

Baselines prove the harness sound and must pass on today's build:

- `baseline-explicit-commit`:
  modify,
  add,
  and delete one path each through sequential explicit-path commits.
- `baseline-index-commit`:
  `git add` two paths,
  keep an unrelated unstaged edit,
  `commit --no-only`.
- `baseline-trace-sequential`:
  12 trace commits one at a time.
- `baseline-amend`:
  amend a token-free setup commit.
- `baseline-lint-staged`:
  lint-staged's backup stash and hide-unstaged sequence on a partially staged index commit,
  in a linked worktree.
- `baseline-hooks-config`:
  two sequential commits in a repository that configures all four commit hooks.
  The commits land,
  each warns `external-hooks-unsupported`,
  the hook program never runs,
  and the service settles one push record per landed commit.
- `baseline-editor-trailer`:
  two sequential commits whose message editor appends a trailer;
  the landed messages carry it and each settles one push record.
- `baseline-ssh-signing`:
  sequential SSH-signed commits.
- `baseline-sigkill-after-landing`:
  `SIGKILL` once the commit landed and its push record exists,
  timed as well as polling allows,
  then `git status` and a follow-up commit.
- `baseline-checker-positive-control`:
  one commit lands,
  then real Git amends it with other bytes,
  stages the replaced blob,
  and plants `refs/heads/stale.lock`.
  It passes only when the checker reports exactly `index-no-revert`,
  `landed-bytes`,
  `no-leftovers`,
  `remote-contains`,
  and `worktree-preserved`.

Design scenarios exercise the accepted concurrent-commit design:

- `concurrent-disjoint-paths`:
  4 to 8 agents commit disjoint files with seeded start jitter.
- `concurrent-trace-replay`:
  16 trace commits with 4 in flight.
- `shared-file-non-overlapping-hunks` and `shared-file-overlapping-hunks`:
  each agent prepares its own hunk against the base while held at the preparation phase;
  the second agent's captured bytes do not hold the first agent's edit.
  `agents-prepared-before-either-landed` fails when either agent settled before its marker.
  The first lands first,
  the service restarts so its capture-order memory starts empty,
  and the second replays onto the branch.
  Far-apart hunks must both land and the tip must hold both edits;
  overlapping hunks must leave the first landing in place and fail the second with exit `1`
  and the `concurrent-commit/replay-conflict` `core-finding` event that names the path.
- `shared-file-adjacent-edits`:
  each agent prepares against the base while held at the preparation phase;
  the second agent edits the line after the first agent's line,
  the line before it,
  or inserts a line right after it (seeded),
  so its captured bytes hold both edits.
  The first lands first and the second replays onto it.
  Both must land and the tip must hold the bytes the second captured.
- `interleaved-index-writers`:
  4 commits and 4 `git add` runs of new files in a seeded interleaving;
  the adds run one after another,
  because two adds that overlap meet each other's `index.lock` and native Git refuses
  the second with exit 128 (the wrapper no longer serializes them:
  a forwarded index writer competes only on Git's own `index.lock`,
  `doc/planning/cli-git-resident-service.md`,
  "Step 4d" deletions);
  every add must succeed,
  including while the service holds the index for a landing,
  and its staged entry must survive.
- `hooks-config-concurrent`:
  4 agents commit at once in a repository that configures all four commit hooks;
  none runs,
  each commit warns,
  and each settles one push record.
- `ssh-signing-concurrent`:
  4 agents sign their commits at once.
- `lint-staged-stash-concurrent`:
  the lint-staged hook while 3 explicit-path agents and 1 partially staged index commit run,
  in a linked worktree.
- `amend-during-commits`:
  an amend races 3 commits.
  It either replaces the commit it named or,
  when the branch moved first,
  lands as a new commit whose parent is the branch as it is now,
  changing only its selected path with the amendment's own bytes
  (`SPEC.md` "The amend a moved branch makes");
  the others replay onto the amended history,
  which auto-push merges into the remote branch when the two histories do not conflict
  (see `push-rejection-surfaced` for the conflicting case).
- `branch-switch-during-commit`:
  a commit is held in its message editor while the wrapper refuses a switch (tracked files are modified)
  and real Git then switches to another branch.
  The commit must not land on the branch switched to,
  and the checker judges the index and the remote after the held commit finishes.
- `foreign-index-lock-holder`:
  real Git by absolute path with `-c core.lockfilePid=true` runs `commit --all`
  with an editor that holds `index.lock` for 1.5 s while 3 agents commit;
  the PID file proves the owner alive,
  so every agent must wait and succeed.
  It skips Git older than 2.54.0,
  which has no `core.lockfilePid`.
- `foreign-index-lock-unproven`:
  the same holder without `core.lockfilePid`,
  so no evidence proves it alive;
  each agent either lands after the holder finishes
  or fails with exit `2` and only `index-lock-unproven-owner`,
  and the holder's own commit succeeds.
- `gc-prune-during-commits`:
  `git gc --prune=now` while one commit and 3 others are prepared and queued at a frozen service,
  then the service resumes.
  Each commit lands or ends with exit `1` and the plain message that its content was removed by the prune
  (`landed-or-reported-pruned`;
  `SPEC.md` "Private preparation" records the refusal after a second loss);
  a commit that landed without its content fails `fsck-clean` or `landed-bytes`.
  Every seed run so far ended with all four commits refused,
  so the landing branch of the expectation has not fired.
- `sigkill-editor-open` and `sigkill-editor-written`:
  `SIGKILL` to one agent's process group while its editor is open,
  or after it wrote the final message,
  while a bystander commits,
  then `git status` and a follow-up commit.
  Nothing was sent to the service,
  so the victim's commit must not appear.
- `sigkill-queued`:
  the victim's prepared commit and the bystander's wait at a frozen service,
  the victim is killed,
  and the service resumes.
  The victim's commit must not appear and the bystander's must land.
- `sigkill-after-landing`:
  the service is frozen the moment the branch moves,
  so the agent is still in its exchange with it,
  and the agent is killed there.
  The commit landed and must appear exactly once.
- `sigkill-offset`:
  the same with the kill at a seeded 20 to 600 ms offset;
  a kill that comes after the agent exited kills nothing.
- `sigkill-service-after-objects`,
  `sigkill-service-after-intent`,
  `sigkill-service-after-ref`,
  `sigkill-service-after-index`
  and `sigkill-service-before-ack`:
  the service ends itself at that point of the first batch while two agents commit;
  the harness restarts it and the clients retry with their request identity.
  Both commits must land exactly once,
  the index and worktree must agree with the branch,
  and `service-fault-fired` fails when the service never reached the point.
  The references the kill leaves are checked too:
  `no-scratch-reference-left` fails when a batch's scratch reference
  (`refs/worktree/cli-git-service/<batch>`) survives the recovery
  (a kill between the import and the intent leaves one that no intent names,
  and the record the landing writes beside its batch is what the restart keeps its commit with and then removes it by),
  `the-unlanded-commit-is-kept` requires exactly one readable,
  numbered `refs/cli-git/kept/<batch>` at the two points before the branch move:
  the reference and commit come from the service's own keep line in its standard error,
  independent of the end-of-run state,
  and the final kept reference still standing when the follow-up ends,
  or the pruning record in `monochromatic-git-policy-cli-kept-references.jsonl`,
  must name that same reference and commit;
  a pruning record is accepted for `reached-a-branch` only when a local branch,
  remote-tracking reference or tag actually reaches the commit in Git,
  so a replaced final reference,
  a pruning record no reference reaches,
  absence,
  a wrong token,
  a token from another attempt,
  a malformed name and a dangling reference all fail,
  while a correct recovery after ordinary pruning stays accepted,
  `the-branch-took-the-commit` requires no kept reference at either point after the branch move,
  and `the-kept-commit-carries-an-agents-token` reads the commit the kept reference holds.
  A kept reference is not a leftover:
  the line the person is told names it,
  so `findLeftovers` reports every other `refs/cli-git/` reference and leaves the kept ones to these expectations.
- `sigkill-service-offset`:
  six agents are queued at a frozen service,
  the service resumes,
  and the harness kills it 0 to 5 ms later,
  inside the batch,
  then restarts it.
  `service-killed-with-agents-waiting` fails when every agent had its answer before the kill.
- `sigkill-service-during-work`:
  the service is killed once it claimed the landed commit's push record,
  then restarted,
  and a follow-up commit is made.
  The dead service's claims stay out of reach until their lease (`CLAIM_LEASE`,
  120 s,
  declared in the crate's Rust sources) runs out,
  because a service that is still running renews its claims
  and a claim's holder is never told by process ID.
  The restarted service looks at the repository again when the lease is over (`work_loop`,
  `src/what_happens_when_you_type_a_command/running_the_background_commit_service_and_the_work_after_each_commit/service_server.rs`),
  requeues the claims and runs them.
  The scenario therefore waits the lease plus a margin (`CLAIM_RECOVERY_BUDGET_MS`,
  counted from the kill) for the records to settle,
  and `killed-service-claims-recovered-within-lease` fails when they are not settled by then,
  however late the wait observes it.
  The generic 30 s settle wait of the observation is shorter than the lease and would report the claims as unfinished.
  `claim_lease_equals_the_library_claim_lease` in
  `package/git-policy/cli.e2e/tests/service_contract_controls.rs` reads the wrapper's own claim lease
  and fails when the scenario's value drifts.
  The scenario runs just over the lease,
  121 s on 2026-11-04 (seed 1).
  Execution evidence,
  not remote state:
  `service-killed-holding-the-push-claim` requires the push record of the landed commit to be in `claimed`
  right after the kill (the upkeep record may still be pending,
  because the service claims its items one after another),
  and `claimed-work-settled-once-by-the-successor` requires each item to be a single file in `done`,
  and for each item that was claimed at the kill a `tries` of one or more.
  The service writes `tries` into an item each time it takes the item back from a holder that did not renew it,
  so the count shows that the dead service's claim was recovered and run by the successor.
  Neither the empty work directories nor a remote that holds the commit show that,
  because the push of a later commit carries its ancestors.
  What no record can show is a second run of the same side effect:
  a holder killed after it pushed and before it settled is run again by design,
  and a push that was made twice leaves the same remote state.
- `sigkill-service-then-idle`:
  the same kill and restart with nobody committing afterwards:
  no wrapper command runs and no wake reaches the restarted service,
  so the claims can be run only by the service's own look at the repositories it was woken for
  (`src/pushing_after_a_commit_and_pushing_by_hand/keeping_the_git_directories_the_service_was_woken_for/service_claim_watch.rs`).
  It answers the objection that the recovery of `sigkill-service-during-work` might depend on the follow-up commit's wake,
  and it fails with the claims left in `claimed` on a service without that look (2026-11-04).
  It runs just over the lease,
  like the scenario above,
  and both stay under the 180 s limit of a scenario's workload.
  That limit bounds the workload (`run`) only:
  the observation that follows it,
  with its own 30 s settle wait,
  is outside it,
  so a failing run of these scenarios takes the budget plus that wait,
  about 180 s (measured 180585 ms on 2026-11-04).
- `replay-unavailable-fails-fast`,
  on 2.39.5 only:
  a commit held in its editor while another lands must exit `1`
  with exactly one `concurrent-commit/head-moved` core finding
  and land nothing.
- `replay-unavailable-disjoint-burst`,
  on 2.39.5 only:
  4 to 8 agents commit disjoint files;
  each lands or fails fast exactly that way,
  and at least one lands.

Hooks and editors are Rust helper programs,
built from `package/git-policy/cli.e2e/src/commit_helper_hook_that_records_and_can_hold.rs`,
`package/git-policy/cli.e2e/src/commit_helper_editor_that_marks_two_points.rs` and
`package/git-policy/cli.e2e/src/commit_helper_editor_that_holds_until_released.rs`,
not shell scripts.
Each hook appends one JSON line per run to `hooks.jsonl`,
writes a `<token>.<event>` marker,
and blocks while a `<token>.<event>.hold` file exists,
which is how scenarios pin interleavings and inject kills.

### Hook kinds

Only `baseline-hooks-config`,
`hooks-config-concurrent`,
`baseline-lint-staged` and `lint-staged-stash-concurrent` register a config hook
(`RepositoryOptions.hooks` set to `RepositoryHooks::Config` in
`package/git-policy/cli.e2e/src/concurrent_repository_model.rs`),
which `package/git-policy/cli.e2e/src/concurrent_repository_setup.rs` writes through
`config_hook_arguments` in `package/git-policy/cli.e2e/src/commit_helper_hook_program.rs`
with `git config hook.e2e-<event>.command "<hook program> <event>"` and
`git config --add hook.e2e-<event>.event <event>`.
The wrapper runs no external hook,
so the hook program is a canary:
the first two scenarios assert that it never ran (`hooks_ignored` in
`package/git-policy/cli.e2e/src/commit_helper_hooks_ignored.rs`).
The canary has no positive control inside the suite,
because no wrapper run can make a hook fill its log.
The lint-staged pair still drives its instrument (a lint-staged sequence) through a hook that no longer runs,
so what they check is not what they were written for ("Scenarios whose instrument no longer runs").
Every other scenario installs no hook and uses the instruments of "Commit service".

Traditional hooks (executable files in `.git/hooks` or a `core.hooksPath` directory) are unsupported by the wrapper,
and any use is undefined behavior,
so the suite installs none and `RepositoryOptions` cannot express them.

Fixture setup commits made with real Git (`seed_trace_paths` in
`package/git-policy/cli.e2e/src/scenario_preparation_trace_seeding.rs` and `commit_amend_base` in
`package/git-policy/cli.e2e/src/scenario_preparation_amend_base.rs`)
pass `-c hook.e2e-<event>.enabled=false` for every event through `hook_disable_arguments`
in `package/git-policy/cli.e2e/src/commit_helper_hook_program.rs`,
so the repository's config hooks do not run for them.
The earlier `-c core.hooksPath=/dev/null` was removed:
it silences only traditional hooks and leaves config hooks running
(`doc/troubleshooting/git-hook-disable-switches.md`).

### Phase markers

The shared-file scenarios arm `service-prepared:pause:<directory>` through
`CLI_GIT_TEST_ONLY_PHASE_SIGNAL` (`src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/phase_markers_for_crash_tests.rs`)
to hold both agents between preparation and the service.
The binary tests of the crate use that signal for the phases of an isolated merge and of a commit headed for the service;
the phases of the retired landing are gone.
The service's fault point (`CLI_GIT_TEST_ONLY_SERVICE_FAULT`,
see "Commit service") is the suite's other instrument.

## Invariants

`check_invariants` in `package/git-policy/cli.e2e/src/commit_invariants_checker.rs` checks every run:

- `landed-once`:
  an attempt that exited `0` appears exactly once in local-branch history;
  a failed one never appears unless its `commit-landed` event names the commit;
  a killed one appears at most once.
- `landed-bytes`:
  each selected path holds the bytes captured at invocation,
  a clean three-way merge of them onto the landed parent from a candidate preparation base,
  or,
  for an explicit-path attempt,
  the landed parent's bytes when an attempt started later captured exactly those bytes for the same path
  and its commit lies between `HEAD` before invocation and the parent
  (capture order kept the later capture's landed bytes,
  `SPEC.md` "Capture order").
- `landed-scope` and `landed-branch`:
  a landed commit changes only its selected paths
  and is reachable from the branch `HEAD` named at invocation.
- `worktree-preserved`:
  every path the harness wrote still holds the harness's last bytes.
- `index-no-revert` and `index-matches-head`:
  the real index differs from `HEAD` only where the harness staged on purpose,
  and never stages content a landed commit replaced.
- `remote-contains`:
  the remote branch reaches every commit whose wrapper exited `0` with auto-push applying
  (not amends,
  not the foreign real-Git commit,
  and not commits landed on top of an amend of an already-published commit whose merge conflicted,
  which `push-rejection-surfaced` covers).
- `push-rejection-surfaced`:
  a commit that exited `0` on top of a landed amend of a commit the remote already had
  and that the remote does not contain must have surfaced Git's `non-fast-forward` push rejection and either monochromatic-git-policy-cli's
  `auto-push to origin failed` note or its `monochromatic-git-policy-cli: auto-push: not published:` line,
  on its own stderr or,
  because the service pushes after the commit returns,
  on the stderr of a later wrapped command in the same repository
  (the observation runs one `git status --short` when the service left a notice,
  so the notice reaches a stderr) (owner decision,
  `doc/decision/cli-git-concurrent-commits.md` "Amending published history",
  narrowed on 2026-10-19 to merges that conflict).
- `no-leftovers`:
  no `refs/cli-git/` ref,
  lock file or lock directory
  (the capture lock included),
  client scratch directory `monochromatic-git-policy-cli-service-<id>`,
  transaction directory under `cli-git-transactions/`,
  legacy `cli-git-transaction` directory,
  shadow repository under `monochromatic-git-policy-cli/shadow/`,
  landed-capture record under `cli-git-captures/landed/`,
  or other capture-store entry remains;
  the persistent `cli-git-transactions/` root
  and the capture store's `worktree-id`,
  `sequence`,
  and `landed/` directory are allowed
  (`SPEC.md` "Capture order").
- `fsck-clean`:
  `git fsck --strict --no-dangling` exits `0` with no output.
- `exit-events`:
  wrapper stderr JSONL decodes,
  sequences start at `0`,
  and exit codes agree with the events (`SPEC.md` "Stream and exit contract").
- `editor-trailer`,
  `after-commit-work-once`,
  and `signature-valid`:
  in the scenarios that ask for them,
  the landed message carries the trailer the message editor appended,
  the service settled exactly one `push-<oid>-<branch digest>` record for every commit whose wrapper exited `0`,
  and `git verify-commit` accepts the commit.
- `after-commit-work-settles`:
  no `push` or `maintenance` record is still pending or claimed when the wait for the service ends.
- Scenario expectations such as `all-commits-succeed`,
  `command-succeeds`,
  `staged-entries-kept`,
  `conflict-reported`,
  `amend-safe`,
  and `switch-invalidates-commit` encode the accepted design's outcome for that scenario.

## Seeds and replay

All workload decisions
(worker counts,
start offsets,
interleavings,
trace windows,
synthesized content,
kill offsets) come from a generator derived from the run seed and the scenario name plus Git version,
so filtering never shifts another scenario's decisions.
Each result line prints a workload digest over labels,
selections,
and captured bytes.
Two consecutive runs of seed 1 printed identical digests for all 54 non-skipped runs,
and the two seed-1 runs of 2026-09-26 against `09b0eb07b` and `9b5f66c40`
printed identical digests for `concurrent-trace-replay`.
Editor holds and frozen-service queues make the pinned interleavings identical on replay;
free-running starts and the `sigkill-offset` kill still depend on process scheduling,
so a replay reproduces the workload exactly but can land a free-running race differently.

## Results of the TypeScript wrapper build, 2026-09-26

These counts are historical:
they predate the switch from traditional hooks to config hooks,
which removed two scenarios and gave the other hooked scenarios a `minimumGit` of 2.54.0.
The first native run after the switch (seed 1369728287,
Git 2.55.0) passed 34 scenarios
and skipped the two `replay-unavailable-*` scenarios,
which run on Git 2.39.5 only.

Seeds 1,
2,
and 3,
2026-09-26,
packed from `feat/cli-git-concurrent-commits` at `b2b20ac74`
(after merging the worktree-copy stall fix and automatic maintenance after landing,
waiting for live trust provenance transactions,
failing fast without replay plumbing,
and lowering the `landing.reserveAfterLostRaces` default to 1),
114 scenario runs per seed:
38 scenarios on each of Git 2.39.5,
2.40.0,
and 2.55.0.
Every seed passed with no failure and no harness error.

### Passing

- Git 2.55.0:
  36 passes per seed,
  every scenario except the two `replay-unavailable-*` ones.
- Git 2.40.0:
  33 passes per seed.
  It skips the config-hook scenarios and `foreign-index-lock-holder`,
  which need Git 2.54.0,
  and the `replay-unavailable-*` scenarios.
- Git 2.39.5:
  21 passes per seed:
  the baselines except `baseline-hooks-config`,
  `branch-switch-during-commit`,
  the hook-phase `sigkill-*` and all `sigkill-phase-*` scenarios,
  and both `replay-unavailable-*` scenarios.
  It skips the 17 scenarios that need replay plumbing or Git 2.54.0.

Before replay degradation existed,
seed 1 on Git 2.39.5 failed 12 of 36 runs:
every commit that lost a landing race exited `2` with `transaction-failed` carrying `git merge-tree` usage text.
No invariant was violated then either:
nothing landed,
and nothing was lost.
With the probe disabled,
both `replay-unavailable-*` scenarios fail again
(`held-fails-fast-with-head-moved` and `landed-or-failed-fast`),
so they detect the regression.

### Fixed on the way

- The replay conflicts `concurrent-trace-replay` reported under subsumption alone
  (a commit's own edit rewrote lines another in-flight commit had just added,
  for example `trace/p1538` on seed 1 with 2.55.0 and `trace/p627` on seed 2 with 2.40.0) are decided by capture order:
  the later capture's bytes land
  (`SPEC.md` "Capture order").
- Seed 2 on 2.55.0 failed `t7` with `fatal: pathspec 'trace/p5500' did not match any files`,
  because `t7` deleted a path another in-flight commit was adding.
  The harness now waits for the landing of an in-flight commit that creates a path before another commit removes it
  (see "Commit-shape trace").
- A first seed-3 run failed `concurrent-trace-replay` on 2.40.0 with `landed-bytes [t9 d9059a229200 trace/p1015]`:
  `t9` kept the landed bytes of a path a later capture had landed first,
  which capture order prescribes and the checker did not accept yet.
  `landed-bytes` now accepts exactly that case
  (see "Invariants").
  The rerun's free-running interleaving did not reach it again.
- The same first seed-3 run failed `sigkill-phase-landing-locked` on 2.55.0:
  the bystander exited `2` with `transaction-failed` `ESRCH: no such process, read`,
  because reading `/proc/<pid>/stat` of the victim while it exited failed with `ESRCH`
  and the owner-liveness check treated only `ENOENT` as exited.
  It now treats `ESRCH` as exited too.

## Open problems

- A frozen service has to be resumed within the client's ten-second start wait,
  so a scenario that freezes it must reach its resume without long waits in between.
- `sigkill-offset` kills at a seeded time,
  and a kill that comes after the agent exited kills nothing;
  `sigkill-after-landing` and `sigkill-queued` are the exact kills.
- A claim that a killed service held delays its backup push by up to the lease,
  120 s after the kill,
  because the lease is the only proof that a holder died;
  commits themselves never wait for it.
  A shorter lease would need a harness-only lease control,
  and the release executable has none.
- The container gate (`native:test:container`) runs nextest and clippy,
  not this suite,
  so these scenarios are run on their own with `test:e2e:concurrent:native --scenario <name>`.
- A kill while the service pushes is pinned only by `sigkill-service-during-work`,
  which waits for the claim;
  the push to the local remote is too short to hold,
  so that kill can land after the push finished.
- The lint-staged scenarios run in a linked worktree,
  because the `linked-worktree-only` core policy rejects the hook's `git stash` in a main worktree.
  lint-staged in a main worktree is therefore blocked by monochromatic-git-policy-cli today,
  independent of concurrency.
- The container consumer writes its report with `console`:
  the tagged logger is a workspace package with its own dependencies and is not installed in the container.
- `remote-contains` is checked only after the run,
  not at each wrapper exit.
- The trace has few binary changes (12 of 12,984) and renames (42),
  so windows often contain none;
  the synthetic scenarios do not add binary or rename cases of their own.

## Retain a guest for inspection

The `all` steps of `package/git-policy/cli.e2e/src/bin/check_guest_forced_act.rs`,
`package/git-policy/cli.e2e/src/bin/check_guest_deferred_origin.rs` and
`package/git-policy/cli.e2e/src/bin/check_guest_doctor.rs` release the guest they created even if a later step fails.
If deletion also fails,
look for the guest name alongside the original failure.
`--keep-guest` retains a created guest after either success or failure.
Charges can continue until you run the driver's `destroy` step with the same backend and name.
Omit `--keep-guest` when destroying it.

## The backend a guest driver drives

Every Rust guest driver takes the machine its guest lives on from one place,
`resolve_guest_backend` and `guest_backend_word_of` in
`package/git-policy/cli.container-tests/src/guest_options_backend_resolution.rs`,
with the backend table in `package/git-policy/cli.container-tests/src/guest_options_backend.rs`;
the TypeScript step-19 driver still takes it from `bin/mvm-guest-backend.ts`.
A run that names no backend is refused there,
before any step reaches a guest.
The owner decided on 2026-11-28 that a guest starts only when its backend is named,
after a round whose own script had not set the variable made a guest on the project's machine
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The guest recipe refuses to start when no backend is named"),
so neither a local guest nor a rented machine can start by omission.

A run names its backend in one of two ways,
read in `mvm`'s own order:

- `--backend <libvirt|beam|ovh|gcloud|local-beam-gcloud>` after the driver's step word,
  which wins over everything else;
- the `MVM_BACKEND` environment variable.

A run that names neither stops at once,
saying so and naming both ways and every backend a driver can drive:
`no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those`.

No task of this package names a backend:
every guest task's command is its driver alone,
so the run's own word decides and nothing decides for it.
`pants --no-pantsd run` hands the run's own environment to that command,
so the variable a run exports reaches the driver,
and the driver's own command line wins over it.
Both runs below therefore drive one rented machine,
which is where this project's guests run since the owner's answer of 2026-11-28:

```sh
# package/git-policy/cli: the word in the environment, reaching the driver through the task's own command
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.forced-act -- create --name forced-act-ovh
# package/git-policy/cli: the same word on the driver's own command line
pants --no-pantsd run //package/git-policy/cli:e2e.forced-act -- create --backend ovh --name forced-act-ovh
```

A driver started by hand names it the same way,
and the secret launcher in front of the program is what hands the command the provider names
(`OVH_APPLICATION_KEY` and the rest):
those reach a program of this repository through `env-local-json exec --keys` and not through a shell's,
so a Cargo command run without the launcher refuses at once with `OVH_APPLICATION_KEY is required for the ovh backend`.

```sh
# package/git-policy/cli: a rented machine, named in the environment
MVM_BACKEND=ovh env-local-json exec --keys OVH_ENDPOINT,OVH_APPLICATION_KEY,OVH_APPLICATION_SECRET,OVH_CONSUMER_KEY,MVM_OVH_PROJECT_ID -- cargo run --locked --offline --quiet --manifest-path ../cli.e2e/Cargo.toml --bin check_guest_forced_act -- create --name forced-act-ovh
# package/git-policy/cli: the same machine, named on the driver's own command line
env-local-json exec --keys OVH_ENDPOINT,OVH_APPLICATION_KEY,OVH_APPLICATION_SECRET,OVH_CONSUMER_KEY,MVM_OVH_PROJECT_ID -- cargo run --locked --offline --quiet --manifest-path ../cli.e2e/Cargo.toml --bin check_guest_forced_act -- create --backend ovh --name forced-act-ovh
```

A run that names both drives the backend its command line names,
because that word is `mvm`'s own precedence and the driver reads it the same way:
`MVM_BACKEND=libvirt env-local-json exec --keys OVH_ENDPOINT,OVH_APPLICATION_KEY,OVH_APPLICATION_SECRET,OVH_CONSUMER_KEY,MVM_OVH_PROJECT_ID -- cargo run --locked --offline --quiet --manifest-path ../cli.e2e/Cargo.toml --bin check_guest_forced_act -- create --backend ovh --name forced-act-ovh`
drives `ovh`,
and `MVM_BACKEND=ovh env-local-json exec --keys OVH_ENDPOINT,OVH_APPLICATION_KEY,OVH_APPLICATION_SECRET,OVH_CONSUMER_KEY,MVM_OVH_PROJECT_ID -- cargo run --locked --offline --quiet --manifest-path ../cli.e2e/Cargo.toml --bin check_guest_forced_act -- create --backend libvirt --name forced-act`
drives the local guest.

The one definition of the variable is `package/mvm/cli/src/backend/registry.ts`
(`BACKEND_ENV_VAR`),
and `mvm` itself refuses a command that names no backend
(`resolveBackendKind`),
so neither the command nor a driver nor a recipe of this repository makes a machine by omission.
The guest recipe's own module reads the same two inputs the same way
(`package/zfs/request-to-openzfs-kernel-device/e2e/guest-backend.ts`,
which the recipe's own `e2e/guest-backend.check.ts` holds against `mvm`'s source).

What that place answers is more than a word on a command line,
because the backends differ in four ways a guest step meets on every command:

- the guest's hostname:
  a libvirt guest answers the name the run gave it,
  and an OVHcloud,
  Beam or Google Cloud instance answers `mvm-<name>`,
  which is the name `mvm` created and the name the crate's guest arms compare `gethostname()` with.
  The virtual provider `local-beam-gcloud` reads the concrete provider from the record `mvm` wrote for the machine,
  so a libvirt machine answers the name the run gave it and a cloud machine answers `mvm-<name>`;
- how a command runs as root:
  a libvirt guest's command runs through the QEMU guest agent,
  which is root,
  and an OVHcloud,
  Google Cloud or virtual-provider command runs over SSH or through the provider as its image's account,
  so a step that must be root is started through `sudo --non-interactive --` there;
- where a pushed file is readable:
  libvirt's `mvm push` puts the file in the guest's `/mnt/shared` share under its own name,
  and `ovh`,
  `gcloud` and the virtual provider write the absolute path they are given over `scp` or the provider's route;
- where an arm's script,
  its log and its status line live:
  the same `/mnt/shared`,
  which the backends that mount no share keep inside the guest and libvirt mounts,
  so the folder is made once per guest where the backend does not mount it
  (`ensure_the_guest_shared_folder` in
  `package/git-policy/cli.container-tests/src/guest_script_shared_folder.rs`) and no arm script changed.

The virtual provider `local-beam-gcloud` tries this machine first,
then Beam,
then Google Cloud for the virtual-machine guest a driver's `--needs-vm kernel-modules` declares,
and records the concrete provider it chose;
its guest steps reach the machine through that record on every follow-up call,
and its listing names each machine's provider after the state.

A backend this package does not drive is refused where the run names it,
with the word and the kinds a driver can drive,
and not at the first step that reaches a guest.

### What a driver's guest gets, and what does not run on `ovh` yet

A driver's `create` hands the recipe no image word,
so the recipe names the one its backend should get:
`libvirt` takes `mvm`'s own Ubuntu 24.04 template,
`ovh` takes the catalogue's `Ubuntu 24.04`,
and `gcloud` and `local-beam-gcloud` take the Ubuntu 24.04 image its provider defaults to
(Google Cloud's `ubuntu-2404-lts-amd64` family for the cloud step),
the release this package's arms and the recipe's packages are written for.
That is the record's `defaultGuestImage`,
and a run that wants another release names it with `--guest-image <name>` on the recipe's command line.
A driver whose image must differ therefore needs an option of its own;
none does today.

Nothing an arm does is refused on `ovh` any more.
Every arm script this package runs reads and writes `/mnt/shared`,
and a backend
that mounts no share there has the folder made once,
as root,
owned by the account every `scp` and `ssh` runs as
(`MAKES_SHARED_FOLDER` in `package/git-policy/cli.container-tests/src/guest_options_backend.rs`:
`install --directory`,
one command,
once per guest).
Pushes go into that folder and pulls come out of it,
so an arm's script,
its log and its `DONE=` status line reach and leave the guest the same way on either backend.

Two things a run should know:

- the recipe's steps whose subject is a reboot or a power cut refuse on `ovh`,
  `gcloud` and `local-beam-gcloud`,
  and for a reason of `mvm`'s own:
  it never stops,
  pauses,
  shelves or resumes a rented machine on those providers
  (`package/mvm/cli/README.md`,
  "OVHcloud Public Cloud backend",
  "The Google Cloud backend" and "The virtual provider"),
  so a guest that did not come back could be neither reset nor inspected
  (`package/zfs/request-to-openzfs-kernel-device/e2e/guest-backend.ts`);
- `measure_guest_zfs_step_22` in `package/git-policy/cli.e2e/src/bin/measure_guest_zfs_step_22.rs`
  reads a detached script's log the way its backend allows:
  `readers_of_one_run` in `package/git-policy/cli.e2e/src/measure_guest_zfs_step_22_detached_step.rs`
  decides which handlers the run gets.
  A backend that mounts the share gets the three of
  `package/git-policy/cli.e2e/src/measure_guest_zfs_step_22_host_shared_log.rs`
  (`last_line_with_text`,
  `pull_shared_log` and `discard_shared_log`),
  which is what the round that measured step 22 needed,
  because a guest whose agent is busy still hands its log over.
  A backend that makes the folder inside the guest gets the three of
  `package/git-policy/cli.container-tests/src/guest_script_detached_log_files.rs`:
  `last_line_from_the_guest`,
  `pull_guest_log` and `discard_guest_log`,
  so those readers ask `mvm` for the log where it is.
  The decision is `GuestBackend.makes_the_shared_folder` in
  `package/git-policy/cli.container-tests/src/guest_options_backend.rs`,
  and `captured_reader_cases_match` and `arm_readers_select_the_host_share_or_the_guest_by_backend`
  in `package/git-policy/cli.e2e/tests/measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_readers_reference_tests.rs`
  hold which reader each backend gets.
  What a guest-asking look costs is measured and not assumed:
  on a `c3-16-flex` machine of the round of 2026-12-07 each look took 3,371 to 7,794 ms,
  and its host-side control 0.091 to 19.754 ms,
  interleaved over 15 pairs,
  and the figures with their method are in `doc/the-step-22-drivers-log-reader-on-each-backend-2026-12-07.md`.

### The home a check gives the children it starts

A check of this folder that starts a guest driver hands it a home of its own,
where a local `mvm create` keeps its machines:
`DATA_DIR` is `homedir()/.local/share/mvm` and `VMS_DIR` is its `vms` folder
(`package/mvm/cli/src/config.ts`),
`mvm create` makes a machine's folder and then the folder its share is mounted from
(`package/mvm/cli/src/create.ts:170`,
`mkdir(vmDir)`,
and `:257`,
`mkdir(sharedDir)`),
and `mvm push` makes that share folder too (`file-transfer.ts`,
`mkdir(sharedDir)`).
A driver handed the account's home therefore makes the account's store,
which is what issue 6716 records:
six `stand-in-…` folders under `~/.local/share/mvm/vms`,
each holding one empty `shared` folder.

`package/git-policy/cli.e2e/src/guest_check_home.rs` is the one place the Rust guest drivers answer it.
`resolve_guest_home` adopts the folder a run names in `CHECK_HOME`,
the variable the ZFS recipe's own checks read
(`package/zfs/request-to-openzfs-kernel-device/e2e/fixture.the-home-a-check-writes-under.ts`),
makes the seven folders below it through `ensure_check_home`,
and returns its `home`.
`guest_child_environment_from_pairs` answers the record a child is given:
`CHECK_HOME`,
`HOME`,
`TMPDIR`,
`TMP`,
the four `XDG_` folders and `XDG_RUNTIME_DIR` inside that folder,
and no `DBUS_SESSION_BUS_ADDRESS`,
because a fixture's own home and runtime folder do not keep a program off this machine's session bus.

The home travels as a value and never through a test's own environment:
`doc/how-to-write-this-packages-code-and-tests.md` says a test changes neither the environment
nor anything else process-wide,
so a check builds the record and hands it to the child where that child is started.
Every child a Rust guest driver starts is given the same home the same way,
through `supervisor_runner_from_process_check_home`,
`supervisor_runner_from_environment` or `supervisor_runner_from_inherited_environment`
in `package/git-policy/cli.e2e/src/guest_check_home.rs`,
so a driver a check starts hands its own `mvm` the check's home rather than the account's.
A run that names no folder is a real run:
a person's driver reads the account's own home through `resolve_guest_home`,
and its children are given the environment the driver was started with.

The host's side of a guest's shared folder is computed from that home rather than from `homedir()`:
`shared_file` in `package/git-policy/cli.e2e/src/measure_guest_zfs_step_22_host_shared_log.rs` takes it as a value,
and the driver's own entry reads it once through `resolve_guest_home` in `guest_check_home.rs`,
and hands it to the arms that read and remove a guest's log.

`package/git-policy/cli.e2e/tests/guest_check_home.rs` holds it for the Rust guest drivers.
Its generator runs three controls against each real driver binary:
a named check home is handed to every child with the session places removed,
the absence of a named check home leaves the started environment standing,
and an unmakeable check home is refused before any child starts.
Its store controls run a store-writing create under a named check home and with no named check home,
and hold that the recipe store lands inside the check home in the first case
and under the started home in the second.
`cli_create_with_check_home_gives_children_check_home_and_keeps_account_home_empty`
in `package/git-policy/cli.e2e/tests/check_guest_doctor_cli_tests.rs`
holds the same for the doctor driver through its captured corpus.

The six `stand-in-…` folders issue 6716 records were not there when this section was written.
`~/.local/share/mvm/vms` held no folder at all on 2026-12-06T14:07:30-05:00,
and its own last change was 2026-11-30T10:13:45-05:00,
four days before this round started.
This round removed and wrote nothing under that store.

This section is unapproved and non-final.

### The home a run starts every check with

The Rust controls that hold the child-home rule are in `package/git-policy/cli.e2e/tests/guest_check_home.rs` and
`package/git-policy/cli.e2e/src/guest_check_home.rs`.
`guest_check_home.rs` starts every Rust guest driver binary through `check_each_driver`
with an inert stand-in linked under `mvm`,
`node` and `tar` from `package/git-policy/cli.e2e/src/bin/guest_check_home_stand_in.rs`.
For each driver it reads what its children are given:
a named `CHECK_HOME` gives them the seven folders and removes the session places,
and no named `CHECK_HOME` leaves the inherited environment standing.
It also refuses an unmakeable `CHECK_HOME` before any child starts.
Its store controls make the two folders a local `mvm create` makes under the check home when one is named,
and under the started home when none is named,
and read the machine store under the home the control was started with for any path.
That store is `~/.local/share/mvm/vms` under the home
(`DATA_DIR` and `VMS_DIR` in `package/mvm/cli/src/config.ts`).

What these controls do not hold:
a check whose subjects write no machine at all can lose its own hand-over of the run's folder,
and a reading of the store stays green because nothing of its own writes there.
No folder of the home beyond the machine store is read,
the images `mvm` keeps under `$XDG_CACHE_HOME/mvm` included
(`CACHE_DIR` in `package/mvm/cli/src/config.ts`).

The historical TypeScript controls of 2026-12-06 that first found the store write,
recorded the six `stand-in-…` folders,
and then found one defect in their own no-check-home arm are in
`../doc/the-ten-unit-cases-the-rented-machine-failed-2026-12-06.md`.

This section is unapproved and non-final.

### What a round must do so that no machine is left behind

A rented machine bills by the second until it is deleted,
and a round that uses the virtual provider may have made it on local libvirt,
Beam or Google Cloud,
so the round itself is what leaves none behind:

- keep no count of the project's machines before a create:
  the provider's quota in each region is the bound,
  a create goes to whichever provider and region has room,
  and when every provider is full the round waits or gets `mvm`'s refusal naming each
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "The provider's quotas bound the rented machines alive at once",
  which replaced the bound of six machines this list carried until 2026-11-30T13:13:37-05:00);
- make one machine at a time;
- destroy your own machine by its name (`mvm --backend ovh destroy <name>`,
  or the gate's `destroy` call through the backend the round resolved,
  which the recipe's `destroy` step runs) and never `destroy --all`,
  which deletes every `mvm-*` machine in the project,
  including another round's;
- through `--backend local-beam-gcloud`,
  listing the round's prefix and destroying a name sweep every provider of the chain:
  the destroy ends every match on its own provider,
  confirms each gone,
  and reads every provider's listing again;
- destroy it when its step is done and whenever a step fails,
  because a failed step leaves the machine billing;
- end with a listing through the round's backend that shows none of yours,
  and through `local-beam-gcloud` that listing names the provider after each row's state;
- the gate's `destroy <machine>` and the branch check's two cleanup slots resolve the backend the run names and pass it
  to every listing,
  destroy step and log name,
  so a round whose backend is `local-beam-gcloud` cleans every provider and whose backend is `gcloud` cleans Google
  Cloud rather than assuming Beam.

A driver's `all` step destroys the guest it made,
even when the arms refused (`run_whole_guest_run` in
`package/git-policy/cli.container-tests/src/guest_execution_whole_run.rs`),
and `--keep-guest` is the one exception a person asks for.
A guest survives an interrupted driver,
because taking it away is a step of the run's own,
so the interruption names the guest and the backend's own destroy command is the next thing a person runs.

## The recipe's first OVHcloud run

On 2026-11-28 the guest recipe made one machine on OVHcloud and ran one arm in it,
to show the backend coming from one place rather than from a literal at each call site:
that branch named it 47 times in 14 files,
by ``rg -c "'libvirt'" package/git-policy/cli package/zfs/request-to-openzfs-kernel-device``,
and the release code of both packages named it then in `bin/mvm-guest-backend.ts` and `e2e/guest-backend.ts` alone
(the Rust guest drivers that replaced the TypeScript ones name it in
`package/git-policy/cli.container-tests/src/guest_options_backend.rs`)
(the controls that refuse a backend word at a call site spell it,
which is how they say what they forbid).
The run named `--backend ovh`,
`--guest-image 'Ubuntu 24.04'`,
`MVM_OVH_FLAVOR=b3-16`,
the size `mvm`'s own README and `flavors.ts` doc name as
an example of a larger flavour (the guest's own processor count and memory were not read before it was destroyed,
so the size rests on that documentation and on the create log's `flavor b3-16` line),
region `BHS5` (the project's one Canadian region,
from `mvm --backend ovh update`),
and the machine destroyed by its name at the end.
The steps were the recipe's `create`,
`prepare` (which installs the packages and builds OpenZFS 2.4.4 in the guest)
and `zfs-attach-arm` (plan step 4's descriptor attach against a real clone),
and each passed:
the suite reported 6 passed and the teardown left no pool,
dataset or mount.

The wall times,
from `date --iso-8601=seconds` at each step's own start and end,
beside the same steps on a local guest of the round of 2026-11-20
(`~/temp/agent/integration-pass-zfs-step-4-guest-arms-after-their-findings-round-2026-11-20/keep/`,
whose `mvm-create.log` and log files' own times are all it records):

- `create`:
  68 s on `ovh`,
  and 9.9 s on the local guest
  (`mvm-create.log`'s first and last line);
- `prepare`:
  6 m 48 s on `ovh`,
  and at most 5 m 40 s on the local guest (the local run's logs name no step start,
  so that figure is the gap between its create's last line and its toolchain log);
- `destroy`:
  21 s of `mvm destroy` on `ovh` (its own log's first and last line),
  39 s for the step as a whole,
  and 2.1 s on the local guest.

A wrapper driver ran there too,
the one now `check_guest_doctor` in `package/git-policy/cli.e2e/src/bin/check_guest_doctor.rs`,
with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-16` and no other change to how it is called
(the tasks named `libvirt` for one round of this branch and name none now,
so the run names its own backend:
`MVM_BACKEND=ovh` in the environment the task's command inherits,
or `--backend ovh` after the driver's step word):
`create` (75 s),
`prepare` (7 m 05 s,
kernel `6.8.0-136-generic` read from the guest),
`build` (9 m 40 s,
the archive pushed into the guest's made `/mnt/shared`),
`arm` (2 m 03 s) and `destroy` (35 s).
Its `guest-arm.log` came back through `mvm pull` and holds two of the driver's
three guest tests at `test result: ok. 1 passed` each,
with every `DOCTOR-GUEST-REMOVAL` and `CLONE-FACTS-GUEST` line they print.
The third test,
`zfs_doctor_route_guest_three_groups_and_each_finding`,
fails at `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_doctor_route_guest_tests.rs:1583` on a product answer:
with the step-19 and step-20 facts unread,
it expects the `cancel-command` check to be `unknown` and the product answers `pass`.
No line of this branch touches the doctor or the cancel command,
and no libvirt control was run for it;
it is reported here rather than fixed.

Codex rechecked the doctor command at 2026-12-11T17:39:40-05:00.
The [live checks](../doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
include all messages required by the current recipe.
The native test uses Cargo's path to the wrapper.
Its driver creates a fresh home and a private store inside a new mount namespace.
It must see only its own pool on the expected file before teardown can act on that pool.
A second pool stays imported and mounted.
The removal tests for cancellation and for resuming a forced removal ran on the same kernel.

The recipe's arm's first run failed after 15 m 37 s,
in the crate's own name check:
the recipe handed the arms `${options.name}` where they compare against `gethostname()`,
which is right on libvirt and wrong on a cloud guest.
The recipe now hands them `options.backend.hostnameOf(name)`,
and `guest-backend.check.ts` refuses a recipe that names the run's name instead.
The second run,
with the crate's build already in the guest,
passed in 64 s.
Every command of that run went through a Pants target of this worktree
(`pants --no-pantsd run //package/git-policy/cli:e2e.doctor-zfs-route` or
`pants --no-pantsd run //package/zfs/request-to-openzfs-kernel-device:e2e`),
which is what puts the five OVHcloud names in the environment;
the recipe's own `spawnSync('mvm')` inherits them,
and `mvm` itself is the one the environment launcher puts first on `PATH`
(`<repository>/node_modules/.bin/mvm`,
from the main checkout,
whose source is `main`'s;
this branch changes no line of `mvm`).
No `node` was started by hand,
and no key,
address or identifier was written outside this round's scratch folder.

The whole run is unapproved and non-final:
the owner declares completion,
and what was checked is these steps and no driver's arms.

## The ZFS adoption arm

`check_guest_adoption` in `package/git-policy/cli.e2e/src/bin/check_guest_adoption.rs`
runs the root modes' `adopt-worktree-parent` end to end,
which is the mode plan step 5 wires
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
step 5).
The Rust driver keeps the shared guest-step operations in
`package/git-policy/cli.container-tests/src/` (`guest_execution_*.rs`,
`guest_options_*.rs` and `guest_script_*.rs`);
the TypeScript step-19 driver still uses the `bin/mvm-guest-*.ts` helpers.
Its arms are the Rust modules beside the driver,
one module per arm or script family:
`check_guest_adoption_adoption_arm.rs` and `check_guest_adoption_store_dataset.rs` for the adoption and store controls,
including the store's dataset and its publication-fsync probe,
`check_guest_adoption_sweep_arm.rs` for the sweep,
`check_guest_adoption_holder_scan_arm.rs` for the holder scan,
`check_guest_adoption_unmount_arm.rs` for the unmount mechanics,
`check_guest_adoption_delegation_arm.rs` for the delegation attempts,
`check_guest_adoption_snapdir_arm.rs` for the `snapdir` matrix,
and `check_guest_adoption_scripts.rs` for the holder-scan and `snapdir` scripts.
The modes are modes of the one wrapper executable now,
so every arm starts the built wrapper under the installed ZED history event's name
or through the words `monochromatic-git-policy-cli zfs-root <mode>`,
and the link's name and the words come from the library's own constants
(`doc/planning/cli-git-zfs-root-modes-in-the-one-wrapper-executable-design.md`,
choice 1).
The arms write the store folder `/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities`
and open a checkout as root,
so they run only in a throwaway guest:
the driver borrows the ZFS binding's recipe
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`) for the guest's creation,
its OpenZFS 2.4.4 preparation and its destruction,
builds this crate's `native_binary` test target inside it from the same repository-shaped snapshot the container gate
builds from,
and runs the controls the guest's variable enables:
the adoption and each of its refusals,
the store folder publishing a record as root on the dataset it lives on and reading it back,
which is the guest's own `git-policy-cli-store/store` dataset and not the host's `zpcachyos/ROOT/cos/root`,
and a writer killed between its bytes and its link,
whose staging entry the adoption removes;
the killed process is the arm's own child re-running the publication's primitives and killing itself,
not the shipped publisher stopped at a window hook,
which is a state a kill leaves rather than a code path.
The same guest runs the store's publication-fsync probe from `doc/slot-identity-store-write-cost/`
in the guest's own `git-policy-cli-store/probe` dataset,
which lies on the same pool as the store and is a dataset beside it,
and pulls its log as `store-fsync.log`.

```sh
# package/git-policy/cli
pants --no-pantsd run //package/git-policy/cli:e2e.mount-git-worktree-clone-datasets -- all --backend ovh
```

The run passes only when the pulled `adoption-arm.log` carries every `ADOPTION` and `STORE` line the driver expects,
when `store-fsync.log` carries both `PROBE` lines,
and when neither log holds a `SKIPPED` line,
so an arm that returned without running fails the run.
`--keep-guest` keeps a failed run's guest to inspect.
`run` may be repeated in one guest.
The holder-scan arm takes down the mounts a previous run left at its checkout
before it removes that folder (`holder_scan_script` in
`package/git-policy/cli.e2e/src/check_guest_adoption_scripts.rs`),
so a guest that already ran the step runs it again,
and a run killed part-way leaves the same mounts for the next run's first lines.

## The ZFS sweep arms

The same driver runs plan step 8's arms in the same guest,
under `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_sweep_guest_tests.rs` and the `sweep-arm.log` it pulls back
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
step 8,
"Acceptance tests" and "VM measurements").
The arms build the shipped handler inside the guest and drive it,
not a module,
because the sweep's order and its receipts are what an operator reads.

The guest gets what a boot has and a person's machine must not:
a passing start-probe record for the guest's own boot identifier and its live
kernel and module fingerprint in the probe record's directory,
a root-owned handler configuration naming only the checkout,
and the store folder the setup run would have published.
The pool is the guest's own file-backed pool,
and the fixture is the design's layout:
a checkout dataset mounted at the configured path with its own mount made private,
a sibling container,
and a clone of the checkout's `git-worktree-clone-origin-` snapshot.
The first configuration names no dataset,
so the run reads the two dataset names through the design's fallback
(`doc/decision/cli-git-zfs-step-8-sweep-choices.md`,
"The datasets the sweep acts on"),
and the shapes that name no checkout at all read them from the guest's own mount table
(`doc/decision/cli-git-zfs-step-8-sweep-choices.md`,
"With no configuration file").

The arms:

- item 1 repeated through the handler,
  with the design's own origin:
  a registered slot holding this checkout's Git pointer,
  a clone of the checkout dataset's fresh snapshot carrying a mount request,
  and one sweep run that records the slot's first observation,
  attaches the clone,
  records this boot's first attach,
  and files a receipt;
  the arm reads the mount at the slot from `mountinfo` with `nosuid,nodev`,
  the store's record,
  the receipt's nonce and mount identity,
  and the `first-attach` file's outcome;
- the same clone swept again with its mount left standing:
  the second run answers `attached`,
  leaves the mount where it was,
  and keeps the same `done` receipt rather than replacing it with a refusal;
- item 5 repeated through the handler,
  on an encrypted checkout dataset of its own:
  the same fixture with the checkout's key unloaded,
  and nothing mounted at its path,
  where plan step 19's private-propagation step refuses the run,
  before it reads any clone,
  and says it changed nothing under the checkout,
  then the key load and the mount after which the same sweep attaches,
  and the log carries both arms so a run that skipped the unloaded half fails;
  a clone always takes its origin's encryption root,
  and ZFS refuses `zfs change-key` on a clone,
  so the key step itself stays the crate's own control's,
  which the file's comment records;
  the measurement is `doc/zfs-sweep-item-5-encrypted-clone-lineage-2026-12-11.md`;
- the handler's own refusals:
  a malformed intent,
  an inherited intent,
  a clone of the container's own snapshot and a clone of another checkout
  dataset's snapshot are each refused with nothing attached,
  which is item 2's shape through the product's own code,
  and a clone of the container's snapshot carries an origin outside the checkout dataset,
  which the origin check refuses;
- the descriptor unmount a rollback makes:
  a clone attached through a held descriptor after the walk's parent was renamed lands at the moved path,
  a holder inside it makes the descriptor unmount answer `EBUSY` with the mount still standing,
  and the same call succeeds after the holder leaves;
- three changes made while a sweep runs over 1,024 mounted clones,
  each 400 ms into its own sweep and each on the clone the run listed last:
  its `nosuid` and `nodev` cleared in place,
  its mount replaced by a `tmpfs` that must take the old mount's number,
  and its dataset renamed away while another clone is renamed into its name
  (the swap of the OpenZFS manual's own Example 1,
  which raises no mount event);
  each sweep must refuse that clone,
  and the arm fails where the replacement did not take the old number,
  because another number is no mount an earlier read described;
- the child bound the listing takes:
  one sweep over one more child than the bound visits stops at the bound,
  says so,
  and prints the milliseconds it took beside the constant in
  `src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_dataset_reader.rs`;
- the four shapes that name no checkout,
  each on its own sweep run:
  no file at all,
  an empty object,
  a file holding only the start probe's object,
  and a file naming both datasets and no checkout,
  each of which has to attach the designed clone,
  with the mount taken down and the slot's record cleared between them;
- the `several` a second pool makes:
  a second file-backed pool holding a dataset named `monochromatic-git-checkout` is a second instance of the leaf name,
  and the sweep refuses with a status of 2,
  lists both instances and the leaf name it looked for,
  and mounts nothing.

The arm's no-configuration lines are its `SWEEP no-configuration` markers,
one per shape and one for the second pool.

The arms print `MEASUREMENT sweep-attach-ms=` and `MEASUREMENT child-bound-listing-ms=` lines beside their assertions,
and the driver fails a run whose pulled log lacks a line or a marker.

### The delegation arm

`delegation` answers the owner's question of 2026-11-22 by a run rather than by reading:
under the design's own grants
(`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
"Scoped delegation"),
as the guest's `ubuntu`,
it tries to create a dataset of the checkout's leaf name under the container,
to create one with a mountpoint of its own,
to snapshot and clone the checkout,
to rename onto that leaf name,
to mount the clone into the host's namespace,
to set its `mountpoint` and `canmount`,
to make a pool and to import one,
and then it runs root's `zfs mount -a`,
which is what a boot's `zfs-mount.service` does,
and reads the mount table afterwards.
Every attempt prints one `DELEGATION` line with its rows,
and the driver fails a run whose pulled log lacks one.

### The `snapdir` step

`snapdir` shows what each value of the property does,
which the project's third answer of 2026-11-22 asked for before the setup sets it.
For each of the property's three values it reads the value back,
lists the checkout's `.zfs` directory as the guest's account under the design's grants,
enters a snapshot's directory by name,
and counts the kernel's snapshot rows before and after,
each from a fresh mount because a control directory the kernel already resolved
stays reachable until the dataset is mounted again.
It then shows that the account cannot set the property back,
and that this guest's OpenZFS accepts `disabled`.
Its lines are the `SNAPDIR` markers,
and the sweep guest arm reads a locally set value,
an inherited one and the default through the route's own dataset-stats request
(`SNAPDIR-REPLY`).

The arm's assertion about the listing is one line of `grep`:
`^\.zfs$`,
which the script writes as a raw string so the backslash reaches the guest's `grep`
(`snapdir_script` in `package/git-policy/cli.e2e/src/check_guest_adoption_scripts.rs`).
Before 2026-11-27 the guest ran `^.zfs$`,
whose dot matches any character,
so a listing that held `xzfs` and no `.zfs` passed the `visible` row;
the escaped dot asserts the directory itself.

The arm does not test the distro's mount generator:
the integration pass ran that question with its own positive control,
found a unit for the checkout dataset and none for a clone-container child,
and this arm's attempt at the same reading was dropped rather than kept without one.

What the run of 2026-11-22 showed:
the account may clone the checkout to a dataset named `monochromatic-git-checkout` inside the container,
and may do none of the rest.
The clone inherits `mountpoint=legacy`,
which the distro's `zfs-mount-generator` and `zfs mount -a` both skip,
so root mounts that name into the host's namespace only through the route's own descriptor attach at a slot.
A row inside the container is therefore a managed clone and never the checkout,
and the sweep ignores it
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
step 8,
"Where the checkout and the datasets are found").

## The checkout-propagation step's arm and the trigger measurement

`check_guest_propagation` in `package/git-policy/cli.e2e/src/bin/check_guest_propagation.rs`
runs plan step 19's private-propagation step
(`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/`,
and `SPEC.md`'s passage of the same name) in a guest of the adoption driver's recipe:
one file-backed pool,
a checkout dataset mounted at `/root/propagation-checkout`,
and one phase per state the kernel can hand the step.

The step's kernel half is what no control on a person's machine may run,
because it changes a mount and reads the kernel's own answer about it,
and no root mode reaches the step in this release:
its call at the head of `boot-reconcile` and of the default sweep is plan step 19's wiring,
which is not built.
So the arm calls the step itself,
as root,
through `run_the_step(places, resolution, TheKernelsCalls)`.

The phases:

- `shared`:
  the dataset mounted under the guest's shared `/root`,
  which comes up shared;
  the step sets it private and the record says `applied`.
- `shared+slave`:
  `/root` made a slave first,
  so the mount receives that master,
  and then made shared again,
  which is the set a machine inside a container has;
  the step sets it private,
  records the master it detached,
  and the line says the checkout stops receiving that master's mounts.
- `private`:
  reported as `already-private`,
  and the setter is never called.
- `slave` and `unbindable`:
  reported as `left`,
  which is the state the project decided to leave and report.
- `refused=source`:
  another dataset mounted at the checkout path refuses at the source check,
  changes nothing,
  and files no receipt.

Every phase runs in a mount namespace of its own,
which is what makes a mount die with its phase,
and each one compares the record's set with `findmnt`'s answer and the mount's unique number before and after,
so a set that changed another instance fails the arm.

The same arm carries the accepted design's measurement of the provisional systemd trigger
(`doc/planning/cli-git-zfs-private-propagation-after-replacement-mount-design.md`,
"The trigger the route adds,
and what it must show").
It writes the gate and the propagation pair the release code builds,
with a stand-in gate whose `ExecStart` does nothing and whose `ExecReload` appends one line,
because this release's gate does not call the step;
then it replaces the checkout mount at a person's pace
(the count is fixed in the arm before the run),
reads whether the mount unit's activation started the propagation service once
and the gate once inside the reading window,
waits a quiet interval for a loop,
and finally bursts replacements to read where the three limits sit.
The two rules turn those readings into "the trigger stays" or "is dropped";
the numbers are in `doc/planning/cli-git-zfs-private-propagation-guest-measurements.md`.

Its build and its arm both run detached through `detached_step` in
`package/git-policy/cli.e2e/src/check_guest_adoption_detached.rs`,
so the driver holds no plain long command at all and is not in the list below.
No Pants task wraps this driver today,
so a run starts its Rust binary through Cargo:

```sh
# package/git-policy/cli: one throwaway guest for the whole arm and its measurement
MVM_BACKEND=ovh env-local-json exec --keys OVH_ENDPOINT,OVH_APPLICATION_KEY,OVH_APPLICATION_SECRET,OVH_CONSUMER_KEY,MVM_OVH_PROJECT_ID -- cargo run --locked --offline --quiet --manifest-path ../cli.e2e/Cargo.toml --bin check_guest_propagation -- all --name zfs-r6-propagation --log-dir ~/temp/agent/zfs-private-propagation-step-built-ahead-unwired-scratch/keep/propagation-guest
```

## The ZFS shutdown pass's arm

`check_guest_shutdown_unmount` in `package/git-policy/cli.e2e/src/bin/check_guest_shutdown_unmount.rs`
runs plan step 19's shutdown pass end to end,
which is the work the gate unit's `ExecStopPost` does now that `zfs-root shutdown-unmount` runs the pass.
The arm calls the pass itself as root,
so what it proves is the pass and not the mode above it.
The pass is `src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/`,
the arm is `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_shutdown_unmount_guest_tests.rs` under the `native_binary` target,
and the two scripts it runs are in `package/git-policy/cli.e2e/src/check_guest_shutdown_unmount_scripts.rs`:
the build unpacks this worktree and compiles the crate's test targets,
and the arm runs one `nextest` filterset.
Both are started detached through `start_detached_guest_script` in
`package/git-policy/cli.container-tests/src/guest_script_detached_start.rs`
and awaited through `complete_detached_with_runner` in
`package/git-policy/cli.container-tests/src/guest_execution_guest_cli_completion.rs`,
because either can pass five minutes,
and the driver reads the status each script wrote into its own log.

The arm builds the design's layout on the guest's own file-backed pool:
a checkout dataset mounted at the configured path with its private propagation,
the sibling clone container,
two clones of the checkout dataset's snapshot with a mount intent each,
and both mounted at their slots with `mount -t zfs`,
which is the row a legacy clone's mount leaves in the table.
It then publishes this boot's readiness record,
holds a file open inside the second clone so the kernel answers `EBUSY`,
and calls `run_the_pass` itself as root with the live seams:
the release mount table,
the release slot walk,
the release staging calls,
the release fresh capture,
the store opened under root control,
one clone's GUID through the pool reader,
and the all-namespace holder scan over this machine's `/proc`.

Its claims,
one `SHUTDOWN-UNMOUNT` marker each:

- the idle clone's mount is unmounted,
  and the row the pool reports for it is gone;
- the busy clone's mount is still there,
  and the pass's own line names it and what holds it,
  with nothing forced and nothing detached;
- this boot's readiness record is withdrawn,
  so the wrapper's own add preflight finds no report standing for this boot
  and admits no attach
  (`src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_preflight.rs`,
  `admit_the_handler`);
- both clones' `org.mochromatic:git-worktree-clone-mount-desired-state` property is exactly what it was;
- a second pass,
  run on the same machine after the withdrawal,
  answers one line saying this boot published no readiness record,
  reaches no mount and unmounts nothing.

The driver fails a run whose pulled `shutdown-unmount-arm.log` lacks a marker
or holds a `SKIPPED` line,
so an arm that returned without running fails the run.

```sh
# package/git-policy/cli: one guest for the whole arm
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.shutdown-unmount -- all --name <guest> --log-dir <dir>
```

## The ZFS start-probe arms

`check_guest_start_probe` in `package/git-policy/cli.e2e/src/bin/check_guest_start_probe.rs`
runs the root probe's own arms in a guest of the same recipe:
its arm scripts live in the `check_guest_start_probe_scripts_*.rs` modules,
their shared shell header is in `check_guest_start_probe_scripts_base.rs`,
their names and bounds are in `check_guest_start_probe_fixture.rs`,
and `check_guest_start_probe_arms.rs` sends each script.
the compatibility gate,
the private namespace and the scratch tmpfs,
the exclusive attach of the probe dataset's `ready` snapshot,
the holder in a second namespace,
the move and the unmount from a second process,
and the record under `/run`
(`doc/planning/cli-git-zfs-start-probe-design.md`,
"The arms").
Every arm starts the built wrapper through the words `monochromatic-git-policy-cli zfs-root start-probe`,
and the one arm whose point is a step that finishes after the shipped bound
runs the same build made with `--features start-probe-raised-deadline`,
because the release compiles the deadline variable out
(`doc/decision/cli-git-zfs-root-modes-the-eleven-choices-of-the-one-program-design.md`,
choice 11).
Its `probe-dataset` step makes the fixture a probe needs:
the file-backed pool,
the `nosnap` container,
the probe dataset with its empty `ready` snapshot and its user property,
an encrypted dataset beside it for the unloaded-key control,
a checkout that is a mounted dataset of the design's leaf name,
and the root-owned configuration naming both names.

The no-configuration arm is the project's answer of 2026-11-22 for the probe
(`doc/decision/cli-git-zfs-start-probe.md`,
"Answer of 2026-11-22:
the probe needs no configuration file"):

- with no file the record's verdict passes,
  and its source is `nosnap/git-worktree-probe` in the pool that holds the checkout,
  which is the design's own name;
- the dataset is then renamed away,
  and the same run leaves the `ENOENT` record,
  not exercised with `missing-source`,
  whose mode line names the `zfs create` and `zfs snapshot` commands plan step 19's setup runs.

Its lines are the `NO-CONFIGURATION` markers,
and the driver fails a run whose pulled log lacks one.
Two of the driver's controls wait on a record rather than on a fixed sleep,
because a sleep races the probe's own start-up:
the killed-worker control of `green` waits for the started record,
and `m7-scan`'s late-mount control waits for the probe's own mount to appear in a
namespace before it mounts the source a second time.
The start-probe measurements of steps 6 and 10 run from the same driver's other steps;
this section covers only what the no-configuration answer added.

```sh
# package/git-policy/cli: one guest of the sweep driver, then the probe's arms
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.mount-git-worktree-clone-datasets -- create --name <guest> --log-dir <dir>
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.mount-git-worktree-clone-datasets -- prepare --name <guest> --log-dir <dir>
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.start-probe -- probe-dataset --name <guest> --log-dir <dir>
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.start-probe -- no-configuration --name <guest> --log-dir <dir>
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.mount-git-worktree-clone-datasets -- destroy --name <guest> --log-dir <dir>
```

The driver's build is the two release builds of the handler,
and it runs as a detached script since issue 6639
(`package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_build.rs`,
started through `build_in_guest` in `package/git-policy/cli.e2e/src/check_guest_start_probe_build.rs`):
the guest's own two `cargo build` lines,
their order,
their options and the log each writes are what the step always sent,
and only how the command is started and how its end is read changed.
The guest's name check is in the launcher,
so a command that reached another machine's guest refuses before the step file starts,
and that refusal is this host's at once:
the launcher's own status is read,
and a status other than zero is reported with the launcher's command,
its status and the guest's name
(`start_detached_guest_script` in `package/git-policy/cli.container-tests/src/guest_script_detached_start.rs`).
A check inside the step file refuses itself too,
and writes the status line the host waits for before it exits,
so a wrong guest is reported at the host's next look instead of at the end of the script's bound;
that is the shape the step 22 driver sends
(`guest_command_line` and `GuestNameCheck` in
`package/git-policy/cli.container-tests/src/guest_script_script_text.rs`).
The removal-lineage,
settling-command and cancel-and-settle drivers
(`check_guest_removal_lineage_run.rs`,
`check_guest_settling_run.rs` and `check_guest_cancel_and_settle_run.rs`) carry no name check in their scripts at all,
because the host names the guest in `mvm exec`,
and their launcher's status is read the same way,
so a guest `mvm` cannot ask is refused for them as well.
A build that ends nonzero is reported with its own status and the tail of its own log.
In issue 6639's own guest,
the two builds finished in 3m 16s and 3m 08s,
the whole `green` step took 7m 11s
(`2026-11-27T20:20:58-05:00` to `2026-11-27T20:28:09-05:00`),
and the step's result was the `DONE=0` line of the log the wait pulled:
the `mvm exec` that started the launcher returns before the build starts,
and what it answers is only whether the launcher was accepted.

## The forced act's guest arms

`check_guest_forced_act` in `package/git-policy/cli.e2e/src/bin/check_guest_forced_act.rs`
runs the forced removal's act in a throwaway guest,
because every call it makes is a mount,
an unmount,
a move,
a handle open,
a `setns` or a pinned signal,
and none of those may run on a person's machine
(`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
"Measurements owed").
It borrows the ZFS binding's guest recipe for the parts that are not the wrapper's
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`).
The driver's `prepare` uses the shared recipe's `prepare-zfs`.
It sets up OpenZFS 2.4.4 and skips the Rust toolchain.
`build` compiles the library's tests in a host container and packs them.
`run` pushes the pack,
starts the test and retrieves `forced-act-arm.log`.
`all` starts the build before requesting the guest.
It waits for the build after guest preparation,
measures the stop and runs the pushed binary.
A failed build or guest step still releases a successfully created guest by default.

Nothing compiles this crate in the guest.
An arm started with `cargo nextest run` compiles whatever the round pushed before it runs it,
so it can never be the binary the round built outside the guest (issue 6733).
What each arm starts is the push `build` made,
through `package/git-policy/cli.e2e/src/check_guest_forced_act_libtest_binary.rs`,
which is the helper the round of 2026-11-29 named as what its outside route would have to keep.
What one round measured with it,
and the assertion both this route and `main`'s arm stop at,
are in `doc/the-forced-acts-guest-arms-start-a-pushed-binary-2026-12-07.md`.
That assertion is mended,
and the switches this helper's `cargo` line passes are named,
in `doc/the-forced-acts-stop-words-and-the-switches-its-report-phase-reads-2026-12-07T19-28-07-05-00.md`.

The arm's phases are one `FORCEDACT` line each,
and the run passes only when the pulled log holds every line and no `SKIPPED` line:

- a path holder in a session of its own,
  asked out and then killed,
  with the host's unmount and the head destroy after each;
- way 8,
  in place by the add's handle,
  in the shape systemd leaves a unit's parent;
- the peer shape,
  where the closure names the host and the act falls to way 7;
- way 7 in both shapes,
  with the directory made and removed;
- a locked holder made by hand,
  refused with `holder-locked` before any signal;
- a locked holder that is a service unit of the guest account's own user manager,
  whose stop the manager makes:
  the two ways answer `holder-locked` before it,
  the unit,
  its control group and its namespace go with it,
  and the host's unmount and the head destroy follow;
- the destroy the act asks again after the last holder has left,
  one `release-*` phase per shape and signal:
  a holder of each kind the act ends (a working directory in the clone,
  a file of the clone open,
  and a mount namespace of its own),
  ended by each of the two signals,
  with the pool's destroy asked while the holder still holds as the positive control,
  and the count of asks and the time from the `waitpid` that reported the exit to the first destroy the pool took,
  which is the reading `T_release` is sized from.
- the stop's fallback for such a unit,
  where the stop did not end it:
  a unit whose own stop ends it takes no fallback and is never signalled,
  and a unit the manager refused to stop,
  a unit whose task stayed past the stop,
  and a unit the manager brought back each have their tasks ended through the signal stage,
  with the pool read after them;
- a task of another account,
  which the pin and the signals reach through the handler's own privilege,
  ended after the ask,
  with the host's unmount and the head destroy after it;
- a task of a transient unit of the guest's system manager,
  asked in the mount namespace the units see,
  whose control unmount is refused `EBUSY` while that task works in the copy,
  and whose unit is gone after the ask,
  with the host's unmount and the head destroy after it.

`package/git-policy/cli.e2e/tests/check_guest_forced_act_marker_lines_tests.rs` holds that list to the arm's own
`phase_line` calls in both directions,
so a phase the arm adds and a marker nothing prints are a failing unit test instead of a guest round.

### The release the destroy's re-ask waits for, measured

The six `release-*` phases are a step of their own,
`release`,
because the arm's own test stops at its first failing phase,
and the reading the fourth wait is sized from must not stand behind another round's.
It pulls `forced-act-release.log` back,
and it ran three times in one guest:

- the guest read `FORCEDACT guest=<its own name> kernel=6.8.0-136-generic zfs=zfs-2.4.4-1`,
  it was an OVHcloud `b3-8-flex` instance of two vCPUs and 8000 MiB and 50 GB on Ubuntu 24.04,
  and the crate inside it was built from `9996755876`
  (2026-11-29T21:54:23-05:00);
- each phase asks the destroy while its holder still holds,
  which is the positive control:
  the pool answered `refused-errno-16` every time,
  so the probe can see a refusal;
- and every ask the pool took was its first,
  `tries=1` in all eighteen readings,
  so the deferred release the kernel's own one-tick work and RCU grace period can delay
  never outlasted this driver's first ask.

One run's six lines,
whole:

```text
FORCEDACT phase=release-cwd-term while-held=refused-errno-16 our-unmount-while-held=errno-16 slot-mount-while-held=present our-unmount-after=accepted slot-mount-after=absent answer=gone tries=1 to-accepted-ms=15.705 wait-ms=1000 pool-answers-the-clone=no ms=96
FORCEDACT phase=release-cwd-kill while-held=refused-errno-16 our-unmount-while-held=errno-16 slot-mount-while-held=present our-unmount-after=accepted slot-mount-after=absent answer=gone tries=1 to-accepted-ms=14.768 wait-ms=1000 pool-answers-the-clone=no ms=94
FORCEDACT phase=release-open-file-term while-held=refused-errno-16 our-unmount-while-held=errno-16 slot-mount-while-held=present our-unmount-after=accepted slot-mount-after=absent answer=gone tries=1 to-accepted-ms=13.805 wait-ms=1000 pool-answers-the-clone=no ms=76
FORCEDACT phase=release-open-file-kill while-held=refused-errno-16 our-unmount-while-held=errno-16 slot-mount-while-held=present our-unmount-after=accepted slot-mount-after=absent answer=gone tries=1 to-accepted-ms=13.266 wait-ms=1000 pool-answers-the-clone=no ms=72
FORCEDACT phase=release-own-namespace-term while-held=refused-errno-16 our-unmount-while-held=accepted slot-mount-while-held=absent our-unmount-after=errno-22 slot-mount-after=absent answer=gone tries=1 to-accepted-ms=7.051 wait-ms=1000 pool-answers-the-clone=no ms=95
FORCEDACT phase=release-own-namespace-kill while-held=refused-errno-16 our-unmount-while-held=accepted slot-mount-while-held=absent our-unmount-after=errno-22 slot-mount-after=absent answer=gone tries=1 to-accepted-ms=6.721 wait-ms=1000 pool-answers-the-clone=no ms=97
```

The same six phases in the two runs after it,
`to-accepted-ms` each:

- `release-cwd-term`:
  15.293 and 14.617;
- `release-cwd-kill`:
  13.097 and 16.054;
- `release-open-file-term`:
  12.912 and 14.593;
- `release-open-file-kill`:
  13.019 and 13.242;
- `release-own-namespace-term`:
  7.797 and 6.693;
- `release-own-namespace-kill`:
  7.484 and 7.515.

The shape that ends a task in a namespace of its own answers `our-unmount-after=errno-22`,
because the namespace's mount goes with the task
and the slot holds nothing to unmount by then;
the other two shapes leave a mount of ours at the slot that the host unmounts,
`our-unmount-after=accepted slot-mount-after=absent`.

### The measurement that step the arms owed

`user-manager` is the measurement the decision record asked for
(`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`,
"A holder whose copy is locked (V10)"):
it quotes the guest's own manual on lingering,
gives the account a user manager with `loginctl enable-linger`,
and reads the kernel's own answers around a stop of a unit that holds a copy of a slot mount.
It makes that state twice,
once with `PrivateMounts=yes` alone and once with `PrivateUsers=yes` as well,
and the arm makes it a third time,
because a guest's systemd may give the first shape a mount namespace the initial user namespace still owns.
It prints one `MEASURE` line per fact and pulls `forced-act-measurement.log` back,
and a run fails when the log lacks one of its markers.

The stop is a system call answer and not a program's phrasing of one:
`umount` prints `not mounted` for the `EINVAL` a locked mount gives,
so the step calls `umount2` and `mount(MS_MOVE)` through `ctypes` and prints the errno each one answered.

`arm` runs the arm alone behind a build that already ran in the same guest,
which is what a second look at one phase costs instead of a whole build.

```sh
# package/git-policy/cli: one guest, the measurement, then the arm
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.forced-act -- all --name <guest> --log-dir <dir>
# the arm alone, after a `run` that built it
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.forced-act -- arm --name <guest> --log-dir <dir>
```

## The forced act's stop fallback, 2026-11-30T00:29:29-05:00

Round 6's phase for the stop's fallback ran against a real manager and a real pool,
and the arm's log holds its line with the design's three states in it.
It is one guest of the recipe,
built from the tree at `53cc942a18`,
and this round changed nothing outside this package and its records.
Only the owner declares the round complete:
what follows is unapproved and non-final.

The arm's `run` ended 1.
Eight phases printed before this round's,
and each answered what its own assertion list asks for;
this round's phase printed every field it promises,
with the stop refused
(`refused-why=the-stop-was-refused`),
a task still in the unit's control group when the wait ended
(`kept-why=the-unit-stayed`),
and a unit the manager reported running again
(`returning-why=the-unit-came-back` at `returning-ms=3009`);
and the arm then stopped at round 10's `system-unit-task-ended` phase,
whose own last two fields it does not get (`unmount=errno 2 destroy=refused`).
`SPEC.md` gives that phase to round 10,
so a whole arm that ends zero waits on round 10's work and not on this round's.

The guest was a `b3-8-flex` OVHcloud instance.
Its create's line read
`flavor b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), image Ubuntu 24.04`;
the guest answered kernel `6.8.0-136-generic`,
and its preparation built and loaded OpenZFS `2.4.4-1`,
which `zfs version` answered as `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`.
The record names no region and no machine identifier:
the guest's own name stands in angle brackets below and in the lines quoted.

The steps' own wall times,
each from the run's log folder and the clock of the machine that drove it:

- the recipe's `create` ran from 2026-11-29T23:08:44-05:00 to 2026-11-29T23:10:16-05:00 (92 s);
- the recipe's `prepare` ran from 2026-11-29T23:10:16-05:00 to 2026-11-29T23:22:03-05:00 (11 m 47 s);
- the recorded `run` ran from 2026-11-30T00:13:28-05:00 to 2026-11-30T00:35:11-05:00 (21 m 43 s),
  of which the crate's test build took 2026-11-30T00:13:49-05:00 to 2026-11-30T00:29:21-05:00 (15 m 32 s)
  and the arm 2026-11-30T00:29:29-05:00 to 2026-11-30T00:35:11-05:00 (5 m 42 s);
  the test itself finished in 69.20 s;
- the recipe's `destroy` ran from 2026-11-30T00:37:00-05:00 to 2026-11-30T00:37:27-05:00 (27 s),
  and the project's listing named none of it afterwards.

Three runs of the same phase came before this one,
and each named what it lacked:
one ended at the manager's own start of its timer,
one reported `the-unit-stayed` for a unit its journal shows running again one second after the stop,
and the third carried the manager's own sentence for it.
The design's round 6 paragraph holds what each changed.

The lines `guest-forced-act-shell.log` holds,
in the order the arm printed them:

```text
FORCEDACT guest=<the guest's name> kernel=6.8.0-136-generic zfs=zfs-2.4.4-1
FORCEDACT phase=path-holder-asked control=refused end=exited-after-the-ask unmount=accepted destroy=gone caller-job=alive ms=10092
FORCEDACT phase=path-holder-killed control=refused end=killed unmount=accepted destroy=gone caller-job=alive ms=20098
FORCEDACT phase=namespace-way8-systemd-shape parent=shared way-eight=true mount=402 holders-copy=gone hosts-copy=stays holder=alive unmount=accepted destroy=gone caller-job=alive ms=93
FORCEDACT phase=namespace-way8-peer-sent-to-way7 way-eight=false outside=the-host route=slave-move-and-unmount parent-after=slave holders-copy=gone hosts-copy=stays directory=removed unmount=accepted destroy=gone caller-job=alive ms=274
FORCEDACT phase=namespace-way7-repaired parent-before=private way-eight=false route=slave-move-and-unmount parent-after=private holders-copy=gone hosts-copy=stays directory=removed mount=402 unmount=accepted destroy=gone caller-job=alive ms=94
FORCEDACT phase=namespace-way7-shared parent-before=slave way-eight=false route=slave-move-and-unmount parent-after=slave holders-copy=gone hosts-copy=stays directory=removed mount=402 unmount=accepted destroy=gone caller-job=alive ms=94
FORCEDACT phase=locked-holder-refused owner=another way8=holder-locked way7=holder-locked holders-copy=stays hosts-copy=stays unmount-after=accepted destroy-after=gone caller-job=alive ms=315
FORCEDACT phase=taskless-namespace-unlistable listns=ENOSYS refusal=holder-unendable ending=enter-and-take-the-copy-out caller-job=alive ms=60
FORCEDACT phase=locked-holder-stopped-through-its-unit manager=running owner=another unit=forced-act-holder.service way8=holder-locked way8-said=umount2: the copy at the handle's dentry way7=holder-structural way7-said=mkdirat: way 7's directory in the checkout holders-copy=stays stop-wait=a-value stopped=forced-act-holder.service stopped-namespace=mnt:[4026532365] namespace-after=gone tasks-after=gone hosts-copy=stays unmount-after=accepted destroy-after=gone checkout-after=unmounted caller-job=alive ms=164
FORCEDACT phase=locked-unit-fallback manager=running stop-wait=a-value stops-task=gone returning-ms=3009 timer-state=inactive returning-state=inactive stops-stop=accepted:forced-act-fallback-stops.service stops-why=no-fallback stops-ended=none stops-tasks=0 stops-after=none stops-said=none refused-stop=refused:holder-locked refused-why=the-stop-was-refused refused-ended=158440:exited-after-the-ask refused-tasks=1 refused-after=the-manager-holds-no-unit:the manager holds no unit of that name refused-said=the manager answered org.freedesktop.systemd1.OnlyByDependency: Operation refused, unit forced-act-fallback-refused.service may be requested by dependency only (it is configured to refuse manual start/stop). kept-stop=refused:holder-locked kept-why=the-unit-stayed kept-ended=158445:exited-after-the-ask kept-tasks=1 kept-after=the-manager-holds-no-unit:the manager holds no unit of that name kept-said=a task is still in the unit's control group when the wait ends returning-stop=refused:holder-locked returning-why=the-unit-came-back returning-ended=158464:gone,158453:exited-after-the-ask,158463:exited-after-the-ask returning-tasks=3 returning-after=the-unit-is-active-again:active returning-said=the manager reports the unit active again hosts-copy=stays unmount-after=accepted destroy-after=gone checkout-after=unmounted caller-job=alive ms=17604
FORCEDACT phase=other-account-task-ended account=another control=refused end=exited-after-the-ask unmount=accepted destroy=gone caller-job=alive ms=10118
FORCEDACT phase=system-unit-task-ended manager=system unit=forced-act-system-holder control=refused end=exited-after-the-ask unit-after=gone unmount=errno 2 destroy=refused caller-job=alive ms=10103
```

## The forced removal's guest arms

`check_guest_removal_force` in `package/git-policy/cli.e2e/src/bin/check_guest_removal_force.rs`
runs the force gradation the owner answered on 2026-11-28
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"What force does on a ZFS removal,
two refusals without it,
and the foundation pick") against a real pool in a guest of the same recipe,
where every one of these steps is a mount,
a destroy or a `/dev/zfs` request
(arms in `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_removal_force_guest_*`,
fixture in `binary_zfs_removal_force_guest_fixture.rs`).
Each arm makes its own pool from a file,
its own checkout with one real registration,
one real clone that wants its mount,
and the binding and origin-side records an add writes,
so a refusal is visible in the pool's own lists and in the records that stand beside it.
The arms:

- `1`,
a clone an interrupted removal left mounted on its staging folder:
the pool refuses to destroy it there,
one force unmounts it there and then destroys it,
and the handler's own receipt is the answer the forced run verified;
- `2`,
the forced run's live proof and its snapshot batch:
the names the pool lists are the names the report records as destroyed,
in the pool's order,
and the head goes after them;
- `3`,
a clone the wrapper cannot prove,
because the name the add's record holds answers another GUID:
no force and one force refuse it,
two forces destroy it,
and the report names the record's GUID and the pool's,
destroys the snapshot the live clone's own `origin` property named,
and leaves the checkout's own snapshot the add recorded standing;
- `3b`,
the same clone whose origin snapshot a second clone of the arm is still made from:
two forces destroy the clone and leave that snapshot standing,
and the report names it and the count that pins it;
both arms read the pool's own lists after the command,
which is where the snapshot's fate is,
and the arm's lines are the ones this file reads:
`REMOVAL-FORCE arm=3 origin-of-the-live-clone=destroyed record-origin=standing`.
`REMOVAL-FORCE arm=12 origin-of-the-live-clone=standing another-clone-holds-it=yes report-names-it=yes`.
- `4a`,
  `4b`,
  `4c`,
a destruction plan whose file cannot be read:
the settling command beside the removal with no force,
  with one force and with two,
each read against the plan's bytes and the pool's lists;
- `4d`,
the state the building round chose to refuse,
where the plan cannot be read and the clone is gone:
one force and two alike refuse,
and the settling command refuses the same plan,
so a person has no route through this release;
- `5`,
a person's lock,
which the arm lets Git write so the file,
  the words and the mode `0644` are Git's own:
no force and one force refuse it naming `git worktree unlock` and two forces,
and two forces delete the lock and remove the worktree;
- `6a`,
  `6b`,
  `6c`,
a worktree at the bound slot holding a modified file,
  an untracked file and a staged change,
which is the building round's own reading of Git's cleanliness rule with the owner's veto open:
refused without force as Git's own removal refuses it and removed with one.
Git's own removal runs `git status --porcelain --ignore-submodules=none` at the worktree and nothing else
(`check_clean_worktree`,
  `builtin/worktree.c:1390` at Git `v2.56.1`),
so all three changes refuse it at exit `128`,
and arm `6c` reads stock Git's own answer on a plain worktree of the same checkout beside the
wrapper's answer on the slot
(measured 2026-11-28 with Git 2.56.1 on this host,
  and the same reading holds from `v2.35.0`).

Two facts about the fixture's checkout,
which a checkout outside this repository meets first:

- the slot chain (`.claude/worktrees/`) lives inside the checkout dataset,
  and the clone at a slot carries it,
  so a checkout that does not ignore it meets "`.claude/` is untracked and not ignored" on every unforced removal;
  the fixture's own `.gitignore` holds `.claude/`,
  and the add's trash needs nothing there
  because the wrapper writes `/.claude/cli-git-trash/` into the repository's `info/exclude`
  (`src/extra_working_folders_for_one_project/the_trash_a_worktree_removal_sets_aside/worktree_trash_exclude_line.rs`);
- the cleanliness refusal is said before the removal's proof,
  so a person at a clone the wrapper cannot prove whose slot holds a change reads only about the change
  (`src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_removal_of_a_bound_clone.rs`,
  where the proof's reading returns before the removal's own report is built).

```sh
# package/git-policy/cli: one guest for every arm, or one arm against a guest whose build stands
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.removal-force -- all --name <guest> --log-dir <dir>
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.removal-force -- arm --name <guest> --log-dir <dir> --arms 4a
```

`--fresh` throws the guest's built tree away before building,
which a first build needs and a rebuild of a planted change does not,
so a run that plants one file costs a rebuild of the crate and not of every dependency.

Every arm has run on `b3-8-flex`,
on 2026-11-29,
which is the size this package's guest rounds name:
all twelve passed in one run there,
and the guest's 48 GiB root still held 44 GiB when the build began.
The wall times of that run are context and not a measurement:
the create took 60 s,
the prepare built OpenZFS 2.4.4 in 10 min,
the crate's `native_binary` test build took 16 min,
the twelve arms took 40 s together,
and the whole run,
its destroy included,
took 29 min.
`--arms` selects arms by the names above,
and the driver fails a run whose pulled `removal-force-arm.log` lacks the line a selected
arm promises or holds a `SKIPPED` line,
so an arm that returned without running fails the run instead of reporting a green suite.

## The ZFS removal's guest arms on the merged tree, 2026-11-28

Seven changes to the ZFS route's removal merged into `main` between 18:30 and 20:45 on 2026-11-28,
and several of them changed a guest arm's assertions with no guest to run them in,
saying that the arm's run belongs to the arms' run on the merged tree
(`git log --first-parent --since='2026-11-28 18:30' origin/main -- package/git-policy/cli`).
This is that run.
It is one guest,
prepared by the recipe and built from a fresh build of the tree at `3bff1c7ddeb05e5c21458409ab302925d7bd900a`.
It changes no source file of the package,
and only the owner declares it complete:
what follows is unapproved and non-final.

The guest was a `b3-8-flex` OVHcloud instance,
and its create's own line printed the size it took.
That line is abridged here:
the machine's own name and the project's region stand in angle brackets,
because a committed record names no machine identifier:

```text
[info] [2026-11-29T01:50:38.399Z] [mvm] [ovhCreate] creating <the machine's name> (flavor b3-8-flex with 2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk, image Ubuntu 24.04) in <the project's region>
```

It answered kernel `6.8.0-136-generic` before its preparation,
and the preparation built and loaded OpenZFS `2.4.4-1` in it:
`prepare: the guest now runs the module this recipe built (zfs 2.4.4-1, spl 2.4.4-1, ...)`,
where `zfs version` answered `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`.

The steps' own wall times,
each from `date --iso-8601=seconds` at that step's start and end:

- the recipe's `create` ran from 2026-11-28T20:50:28-05:00 to 2026-11-28T20:52:23-05:00;
- the recipe's `prepare` ran from 2026-11-28T20:53:00-05:00 to 2026-11-28T21:05:02-05:00;
- `e2e:removal-force`'s `build --fresh` ran from 2026-11-28T21:08:06-05:00 to 2026-11-28T21:24:26-05:00;
- `e2e:removal-force`'s `arm` ran from 2026-11-28T21:27:21-05:00 to 2026-11-28T21:28:14-05:00;
- `e2e:removal-lineage-proof`'s `run` ran from 2026-11-28T21:31:02-05:00 to 2026-11-28T22:01:34-05:00;
- `e2e:zfs-slot-state`'s `run` ran from 2026-11-28T22:09:33-05:00 to 2026-11-28T22:19:48-05:00;
- `e2e:zfs-step-21-arms`'s `tools` ran from 2026-11-28T22:22:57-05:00 to 2026-11-28T22:24:22-05:00;
- `e2e:zfs-step-21-arms`'s `build` ran from 2026-11-28T22:25:36-05:00 to 2026-11-28T22:56:01-05:00;
- `e2e:zfs-step-21-arms`'s `run` ran in two attempts between 2026-11-28T23:00:04-05:00 and 2026-11-28T23:02:30-05:00;
the first attempt ended at 2026-11-28T23:00:16-05:00 without reaching the arms.

### The forced removal's arms

All eleven arms of `e2e:removal-force` ran once and printed every line its driver promises,
and the step ended zero.
The lines `removal-force-arm.log` holds,
in the order the arms printed them:

```text
REMOVAL-FORCE arm=3 refused=none-and-one destroyed=two recorded-guid=7516834036818637097 pool-guid=4500559792514865393 destroyed-snapshots=["arm-own-a"]
REMOVAL-FORCE arm=2 live-proof=pool-list snapshots-before=["arm-own-a", "arm-own-b"] destroyed=["arm-own-a", "arm-own-b"] head=gone
REMOVAL-FORCE arm=1 one-force=unmounted-there-then-destroyed receipt=done staging=gone
REMOVAL-FORCE arm=6a modified=refused-without-force removed-with-one
REMOVAL-FORCE arm=5 two-forces=lock-deleted-and-worktree-removed
REMOVAL-FORCE arm=6c staged=refused-without-force-as-git-does removed-with-one
REMOVAL-FORCE arm=6b untracked=refused-without-force removed-with-one
REMOVAL-FORCE arm=4a no-force=refused settling=refused plan=kept
REMOVAL-FORCE arm=4b one-force=destroyed snapshots-before=["arm-own-a"]
REMOVAL-FORCE arm=4c two-forces=destroyed
REMOVAL-FORCE arm=4d left-with=no-route plan=kept clone=gone settling=refused
```

The merge of issue 6689 changed two of these arms' assertions,
and each printed the sentence it now asserts:

```text
REMOVAL-FORCE arm=6b untracked said=`git worktree remove` is refused: the worktree at the slot `fix-flaky-test` holds an untracked file that no ignore rule covers (untracked.txt is untracked and not ignored), and this removal destroys the clone and every file in it. Nothing was removed and Git did not run. Ways forward: delete that file, add it to `.gitignore`, or commit it, and run the removal again, or run `git worktree remove --force fix-flaky-test`, which deletes the worktree with whatever this refusal named: one force passes this refusal.
REMOVAL-FORCE arm=6c staged-no-force said=`git worktree remove` is refused: the worktree at the slot `fix-flaky-test` holds a staged change the worktree's commit does not (a.txt is staged with a change), and this removal destroys the clone and every file in it. Nothing was removed and Git did not run. Ways forward: commit it or take it out of the index with `git -C fix-flaky-test reset` and run the removal again, or run `git worktree remove --force fix-flaky-test`, which deletes the worktree with whatever this refusal named: one force passes this refusal.
```

### The removal lineage proof's arms and the removal's refusal arm

`e2e:removal-lineage-proof`'s `run` ended 1.
Three library arms passed and printed their markers,
the destruction arm failed at its fifth scene,
and the refusal arm in the `native_binary` target ran after them and failed at its second scene.
The library nextest run stopped at that failure,
so `the_removal_lineage_guest_arms`,
the arm whose markers the bookmark merge added,
did not run at all:
its filterset carried no `--no-fail-fast` then,
and since `561d416a54` on 2026-11-29T06:09:28-05:00 the arm's command line carries it.
The Rust command line that holds it today is `arm_command_line` in
`package/git-policy/cli.e2e/src/check_guest_removal_lineage_arm_table.rs`,
used by `arm_script` in `package/git-policy/cli.e2e/src/check_guest_removal_lineage_arm_scripts.rs`;
the forced removal's `arm_script` in
`package/git-policy/cli.e2e/src/check_guest_removal_force_arm_scripts.rs` carries one too.

The lines the three passing arms printed:

```text
CANCEL destroyed=zfsstep17cancel/clones/fix-flaky-test@sanoid-hourly-2026-11-22_03 plan=kept mounted=at-its-slot
CANCEL already-cancelled=reported plan=removed requests=0
CANCEL done
FINISH left=head-gone registration=standing binding=standing
FINISH settled=registration records=removed plan=removed claim=released lines=2
FINISH done
COMPLETION mounted=refused sent=0 snapshot=kept
COMPLETION healthy=destroyed snapshots=2 head=gone origin=gone registration=gone
COMPLETION blocked=origin registration=settled plan=removed record=blocked
COMPLETION resume=finished requests=0 registration=settled
COMPLETION done marks=0
```

The destruction arm's fifth scene stopped with a stop its assertion does not expect,
and the arm is red for that:

```text
DESTRUCTION step=arm-5-enter
thread 'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction_guest_arm_tests::the_removal_destruction_guest_arms' (161148) panicked at src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_destruction_guest_arm_tests.rs:588:18:
the entry's proof refuses a replacement clone, and this run stopped with TheCloneCannotBeProved { slot: "fix-flaky-test", cause: "the pool answers `11561997717967571473` for `zfsstep15destruction/clones/fix-flaky-test`'s `cloneGuid`, where the add recorded `7891697508498603711`", recorded_guid: "7891697508498603711", answered_guid: Some("11561997717967571473") }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 11511 filtered out; finished in 1.45s
     Summary [   3.906s] 4/5 tests run: 3 passed, 1 failed, 11507 skipped
```

The line it names is the arm's `panic!` at
`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_destruction_guest_arm_tests.rs:659:18`
since `fcbb41f64f` on 2026-11-29T06:45:06-05:00,
where it says the same sentence with `as one the wrapper cannot prove` inserted.

Its cause in one sentence:
the arm asserts the proof's own `IdentityDiffers` for a replacement clone,
and the removal answers a clone it cannot prove with `TheCloneCannotBeProved`
since `7c4962988d` (2026-11-28T08:00:39-05:00) gave every stop the force count reads that answer,
so the arm's expectation is what the records contradict and the code is what they state.
The open issue for it is 6679.

The refusal arm's second scene met the cleanliness refusal of a clone unmounted from its slot,
which `b5fda7dced` says before the removal's proof,
merged at `75f2a0e009` on 2026-11-28T19:18:49-05:00:

```text
thread 'zfs_removal_refusal_guest::zfs_removal_refusal_guest' (161516) panicked at src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_removal_refusal_guest_tests.rs:620:5:
`git worktree remove` is refused: the clone bound to the slot `fix-flaky-test` is unmounted from its slot, so nothing reads whether its worktree holds modified or untracked files, and this removal destroys the clone and every file in it. Nothing was removed and Git did not run. Ways forward: mount the clone at its slot and run the removal again, which then reads the worktree Git's own removal reads, or run `git worktree remove --force fix-flaky-test`, which destroys the clone with whatever its dataset holds: one force passes this refusal.
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1396 filtered out; finished in 0.48s
```

The line it names is the arm's unmounted-clone assertion at
`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_removal_refusal_guest_tests.rs:675:5`
since `e02a5842f8` on 2026-11-29T06:03:22-05:00,
which reads the refusal's own sentence rather than the whole refusal.

Its cause in one sentence:
the arm reads the promotion and bookmark refusals through an unforced removal of a clone that is not mounted at its slot,
and the recorded answer of 2026-11-28 refuses that removal before any proof
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"An unforced removal of an unmounted clone refuses,
where no run of the removal read it while it was mounted"),
so the arm's own scene is what the records contradict.
No open issue names it.

### The slot-state arm

The arm passed and printed every line its own assertions make,
in `slot-state-arm.log`:

```text
SLOT-STATE mounted class=mounted managed clone dataset=git-policy-cli-slot-state/step8/monochromatic-git-worktree-clone-datasets/one
SLOT-STATE record-behind-mount class=cannot be proved
MOVE-REFUSAL mounted cause=bound
MOVE-REFUSAL mounted git=refused-busy
MOVE-REFUSAL wrapper-mounted cause=bound status=refused
SLOT-STATE unmounted class=known unmounted clone intent=mount-requested
MOVE-REFUSAL unmounted cause=bound
MOVE-REFUSAL wrapper-unmounted cause=bound status=refused
MOVE-REFUSAL unmounted git=succeeded
PRUNE-POINTER intact registration=kept
PRUNE-POINTER restored registration=kept
REPAIR damaged registration=stands
SLOT-STATE pending-add class=pending add
SLOT-STATE pending-removal class=pending removal
REPAIR pruned registration=gone
SLOT-STATE scene slot=removal class=known unmounted clone intent=unmount-requested
REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands
REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone
SLOT-STATE scene slot=aliased-removal class=known unmounted clone intent=unmount-requested
REMOVAL wrapper-through-a-shell-alias class=known-unmounted-clone status=removed clone=gone records=gone
SLOT-STATE done
```

The arm's removal assertion is what `b5fda7dced` changed:
it now reads an unforced removal refusing at the unmounted clone and a forced one removing it,
and the line above shows both halves ran.
The step still ended 1 then,
because one line its driver expected was no longer printed:
the driver looked for `REMOVAL wrapper class=known-unmounted-clone status=removed clone=gone records=gone`,
and the arm printed the same line with `force=one` before `status=removed`.
The Rust marker list `EXPECTED_MARKERS` in `package/git-policy/cli.e2e/src/check_guest_slot_move_markers.rs`
holds the line with `force=one`,
as set on 2026-11-29T06:11:35-05:00.

### The step 21 arms

The first `run` ended 1 before it reached the arms,
at the helper that makes the guest's `/mnt/shared` folder:
`mvm --backend ovh exec <guest> -- sudo --non-interactive -- install --directory --owner ubuntu --group ubuntu --mode 0755 /mnt/shared exited 1`.
The same step,
unchanged,
passed on its second attempt,
and the arm printed every line its driver expects.
These are those lines,
one per marker,
in the order the guest printed them:

```text
STEP21 fixture checkout=zfsstep21/step21/monochromatic-git-checkout container=zfsstep21/step21/monochromatic-git-worktree-clone-datasets rounds=3
STEP21 pnpm control round=0 ms=57
STEP21 pnpm arm round=0 ms=0 resolves=/root/step21-checkout/.claude/worktrees/pnpm-0/node_modules/.pnpm/is-odd-local@file+vendor+is-odd-local-1.0.0.tgz/node_modules/is-odd-local/index.js
STEP21 pnpm ratio per-round=[0.0, 0.0, 0.0] median=0.000 range=0.000..0.000 control-median=55 arm-median=0
STEP21 service listening socket-bytes=74 listen-ms=20
STEP21 queued drained-ms=222 states=pending=0[] claimed=0[] done=3[relink-52cb1e3262c6577d5618f9ae9a31e1826e374057,trash-4eb4ad6027ae4432855b83cfedb2a7cba2325471,prewarm-03500ac308241b8abfce685487a13d2ae71a46ce] failed=0[]
STEP21 queued round=0 add-ms=475 target-published=true staging-gone=true lock-restored=true displaced-folders=1
STEP21 inline round=0 add-ms=457 pnpm-ms=0 staging-left=true
STEP21 cargo lock-probe metadata-locked-bytes=1940 lock-bytes=175
STEP21 cargo control round=0 ms=20
STEP21 cargo arm round=0 ms=0 displaced-folders=4 worktree-device=50 git-device=49 exchange-possible=false
STEP21 cargo ratio per-round=[0.0, 0.0, 0.0] median=0.000 range=0.000..0.000 control-median=19 arm-median=0
STEP21 launcher control round=0 ms=1
STEP21 launcher arm round=0 ms=0 start=install --frozen-lockfile|/root/step21-checkout/.claude/worktrees/launcher-0|/root/step21-checkout/.claude/worktrees/launcher-0 record-names-the-clone=true
STEP21 launcher ratio per-round=[0.0, 0.0, 0.0] median=0.000 range=0.000..0.000 control-median=1 arm-median=0
STEP21 watch before-mount=StillTheSameTree before-line=false after-mount=Blind
STEP21 watch covered-watch-saw=false fresh-watch-saw=true
STEP21 watch names=slot,editor,fsmonitor
STEP21 queued-vs-inline control-ms=[457, 472, 467] arm-ms=[475, 466, 427] control-spread=457..472 arm-spread=427..475
STEP21 queued-vs-inline ratio per-round=[1.039387308533917, 0.9872881355932204, 0.9143468950749465] median=0.998 range=0.914..1.039 control-median=467 arm-median=466
STEP21 done
```

Each of the three arms printed `ms=0` in every round
while its control took 55 ms,
19 ms and 1 ms,
so those three arms measured no repair in this guest and their ratios prove nothing;
the arm's own log is what says so,
and nothing of this round's brief covers it.

### The step 21 arms on the tree of 2871abe2b2, and the decline issue 6680 asked about, 2026-11-30T13:02:36-05:00

One guest of the recipe was created,
prepared,
and given its Node tooling in a run whose every first push met a refused `scp`,
which answered `ssh: connect to host <address> port 22: Connection timed out`,
and the address is written `<address>` here,
because no committed file may hold one;
that push passed on the attempt after it.
The same run built a push of this branch at merge commit `2871abe2b2`,
whose `package/git-policy/cli/src` matched this branch's tree byte for byte,
which `diff -r` over that folder proved by answering nothing.
Then it laid the pool and ran the arms.
The run step ended 0 on its first attempt and the arm's own result line is:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1406 filtered out; finished in 13.12s
```

It printed every marker the driver expects,
and one line per arm is these:

```text
STEP21 fixture checkout=zfsstep21/step21/monochromatic-git-checkout container=zfsstep21/step21/monochromatic-git-worktree-clone-datasets rounds=3
STEP21 pnpm control round=0 ms=64
STEP21 pnpm arm round=0 ms=0 resolves=/root/step21-checkout/.claude/worktrees/pnpm-0/node_modules/.pnpm/is-odd-local@file+vendor+is-odd-local-1.0.0.tgz/node_modules/is-odd-local/index.js
STEP21 pnpm ratio per-round=[0.0, 0.0, 0.0] median=0.000 range=0.000..0.000 control-median=53 arm-median=0
STEP21 service listening socket-bytes=74 listen-ms=20
STEP21 queued drained-ms=222 states=pending=0[] claimed=0[] done=3[prewarm-177104db85af052cc1050c48abfb43c354d0e725,trash-85f2b7bdbac7459d954838b2de01e8493194f6b0,relink-5eebaa7a7e26d02ac1936ff5c95ddf9656fec6ce] failed=0[]
STEP21 queued round=0 add-ms=502 target-published=true staging-gone=true lock-restored=true displaced-folders=1
STEP21 inline round=0 add-ms=666 pnpm-ms=100 staging-left=true
STEP21 cargo lock-probe metadata-locked-bytes=1940 lock-bytes=175
STEP21 cargo control round=0 ms=21
STEP21 cargo arm round=0 ms=0 displaced-folders=4 worktree-device=46 git-device=45 exchange-possible=false
STEP21 cargo ratio per-round=[0.0, 0.0, 0.0] median=0.000 range=0.000..0.000 control-median=20 arm-median=0
STEP21 launcher control round=0 ms=1
STEP21 launcher arm round=0 ms=0 start=install --frozen-lockfile|/root/step21-checkout/.claude/worktrees/launcher-0|/root/step21-checkout/.claude/worktrees/launcher-0
STEP21 launcher ratio per-round=[0.0, 0.0, 0.0] median=0.000 range=0.000..0.000 control-median=1 arm-median=0
STEP21 watch before-mount=StillTheSameTree before-line=false after-mount=Blind
STEP21 watch covered-watch-saw=false fresh-watch-saw=true
STEP21 watch names=slot,editor,fsmonitor
STEP21 queued-vs-inline ratio per-round=[0.7537537537537538, 0.914, 0.9458333333333333] median=0.914 range=0.754..0.946 control-median=500 arm-median=457
STEP21 done
```

As in the part above,
the pnpm,
Cargo and launcher arms printed `ms=0` while their controls took tens of milliseconds,
so those three ratios measure nothing here;
nothing of this round's brief covers it.

The same guest then answered what issue 6680 asked,
in a probe of this round's own run after the arms,
with the arms' fixture left standing
(`zfsstep21/step21/monochromatic-git-checkout` mounted at `/root/step21-checkout`,
the clone container beside it,
the readiness report,
the probe record and the wrapper's link):
it made a checkout hold an untracked Git repository of its own and ran one `git worktree add` into the worktrees folder.
The route declined the add and printed the line issue 6680 asked for:

```text
managed add declined: the source the fill's own restore cannot prove: nested-probe/ holds a Git repository of its own, which `git clean --force -d` keeps, and no ignore rule covers the directory, so the restored worktree would still name it as untracked; this slot takes the reflink or ordinary Git route.
```

And the add then left exactly the scene the issue reports:
Git's own checkout,
with no lock on the registration,
no clone dataset,
and the slot on the checkout's own dataset:

```text
PROBE decline-lock=/root/step21-checkout/.claude/worktrees/probe-decline  31f4af6 [probe-decline]
PROBE decline-clone=cannot open 'zfsstep21/step21/monochromatic-git-worktree-clone-datasets/probe-decline': dataset does not exist
PROBE decline-device=45 checkout-device=45
```

The same probe's second add unset the runtime folder the companion keeps its scratch in,
so the companion refused that add's managed attach,
and it printed its own line with nothing of this round's decline line beside it:

```text
managed add refused: the account companion's scratch failed: XDG_RUNTIME_DIR is not set, so the account companion has no runtime directory to keep its scratch in. Ways forward: log in again, or set XDG_RUNTIME_DIR to this account's runtime directory, then run the add again; this slot takes the reflink or ordinary Git route.
```

With the fixture's own runtime folder set,
no companion line appeared at all,
which is a pass,
so the add that declined above went past a companion that let it go ahead.

### The removal-lineage arms with every arm running, 2026-11-29T06:56:22-05:00

One guest of the recipe,
built from a snapshot byte-identical to `8c8d0fcb0c` (5,037 files compared).
All five library arms ran in one `cargo nextest run` carrying `--no-fail-fast`,
and the refusal arm ran in its own `native_binary` run after them.
The step ended 1 and named both red arms and the lines each did not print,
which is what its driver's own reading says now.
The guest was a `b3-8-flex` OVHcloud instance,
and its own name stands in angle brackets below and in the lines quoted,
because a committed record names no machine identifier,
as the record above does.
Its create's line read
`flavor b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), image Ubuntu 24.04`;
the guest answered `Ubuntu 24.04.4 LTS` and kernel `6.8.0-136-generic`,
and its preparation built and loaded OpenZFS `2.4.4-1`,
which `zfs version` answered as `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`.

The steps' own wall times,
each from `date --iso-8601=seconds` at that step's start and end:

- the recipe's `create` ran from 2026-11-29T06:10:31-05:00 to 2026-11-29T06:11:58-05:00 (87 s);
- the recipe's `prepare` ran from 2026-11-29T06:13:13-05:00 to 2026-11-29T06:23:49-05:00 (10 m 36 s);
- `e2e:removal-lineage-proof`'s `run` ran from 2026-11-29T06:56:22-05:00 to 2026-11-29T07:24:14-05:00 (27 m 52 s);
- its `destroy` ran from 2026-11-29T07:29:36-05:00 to 2026-11-29T07:30:15-05:00 (39 s)
  and ended 1 on a 500 from the project's listing while the machine was already `DELETING`;
  the next listing named none of it.

The lines `removal-lineage-arm.log` holds,
in the order the arms printed them:

```text
CANCEL destroyed=zfsstep17cancel/clones/fix-flaky-test@sanoid-hourly-2026-11-22_03 plan=kept mounted=at-its-slot
CANCEL already-cancelled=reported plan=removed requests=0
CANCEL done
FINISH guest=<the guest's name> pool=zfsstep16finish
FINISH step=arm-1-build
FINISH step=arm-1-enter
FINISH left=head-gone registration=standing binding=standing
FINISH step=arm-2-enter
FINISH settled=registration records=removed plan=removed claim=released lines=2
FINISH done
COMPLETION guest=<the guest's name> pool=zfsstep16completion
COMPLETION step=arm-1-build
COMPLETION step=arm-1-enter
COMPLETION mounted=refused sent=0 snapshot=kept
COMPLETION step=arm-2-build
COMPLETION step=arm-2-enter
COMPLETION healthy=destroyed snapshots=2 head=gone origin=gone registration=gone
COMPLETION step=arm-3-build
COMPLETION step=arm-3-enter
COMPLETION blocked=origin registration=settled plan=removed record=blocked
COMPLETION step=arm-4-build
COMPLETION step=arm-4-first-enter
COMPLETION step=arm-4-second-enter
COMPLETION resume=finished requests=0 registration=settled
COMPLETION done marks=0
DESTRUCTION guest=<the guest's name> pool=zfsstep15destruction
DESTRUCTION step=fixture-open
DESTRUCTION step=arm-1-build
DESTRUCTION step=arm-1-enter
DESTRUCTION healthy=destroyed snapshots=2 remaining=0 head=present
DESTRUCTION step=arm-2-build
DESTRUCTION step=arm-2-enter
DESTRUCTION look=refused cause=origin-marked-before-the-unmount pending=none plan=none
DESTRUCTION step=arm-3-build
DESTRUCTION step=arm-3-enter
DESTRUCTION first-check=refused cause=origin-marked-for-deferred-destroy sent=0 lost=nothing
DESTRUCTION step=arm-4-build
DESTRUCTION step=arm-4-enter
DESTRUCTION head-check=refused cause=origin-marked-for-deferred-destroy plan=kept registration=kept
DESTRUCTION step=arm-5-build
DESTRUCTION step=arm-5-enter
REMOVAL guest=<the guest's name> pool=zfsstep14
REMOVAL healthy=entered snapshots=1 bookmarks=0
REMOVAL promoted=refused cause="origin-is-not-the-recorded-one" protected=survived
REMOVAL reverse-promotion=proved origin=zfsstep14/checkout@origin
REMOVAL bookmark-live=passed
REMOVAL bookmark-stale=refused name=zfsstep14/clones/fix-flaky-test#from-gone
REMOVAL-ARMS promoted=refused cause=origin-is-not-the-recorded-one protected=survived
REMOVAL-ARMS inherited-tuple=measured guid=1955221249009686952 group=747 refused=before-any-write
REMOVAL-ARMS reverse-promotion=restored-lineage
REMOVAL-ARMS bookmark-stale=refused name=removal-refusal/step8/monochromatic-git-worktree-clone-datasets/fix-flaky-test#from-gone
REMOVAL-ARMS whole-removal=done clone=gone snapshots=gone records=gone unmount=the-handler
REMOVAL-ARMS done
```

The status lines that say which arms those markers came from,
in the order nextest printed them:

```text
        PASS [   0.577s] (1/5) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_cancel_command_guest_arm_tests::the_cancel_command_guest_arms
        PASS [   0.391s] (2/5) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_guest_arm_tests::the_removal_finish_pass_guest_arms
        PASS [   1.233s] (3/5) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_guest_arm_tests::the_removal_completion_guest_arms
        FAIL [   1.443s] (4/5) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction_guest_arm_tests::the_removal_destruction_guest_arms
        FAIL [   0.541s] (5/5) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_guest_arm_tests::the_removal_lineage_guest_arms
     Summary [   4.197s] 5 tests run: 3 passed, 2 failed, 11579 skipped
        PASS [   2.420s] (1/1) monochromatic-git-policy-cli::native_binary zfs_removal_refusal_guest::zfs_removal_refusal_guest
     Summary [   2.421s] 1 test run: 1 passed, 1397 skipped
```

### The destruction arm's replacement-clone scene, 2026-11-29T05:57:16-05:00

Issue 6679 is the destruction arm's fifth scene.
It expected the lineage proof's own `IdentityDiffers` for a clone replaced under the slot's name.
Since `7c4962988d` gave every stop the force count reads,
the entry answers `TheCloneCannotBeProved`,
so the arm's expectation is what the records contradict,
and the code is what they state.
This part is one `b3-8-flex` guest,
the recipe's `create` and `prepare`,
and two fresh builds of `fix/git-policy-cli-zfs-step-15-destruction-guest-arm-is-green-in-a-guest-with-the-clone-guid-refusal-explained`.
The first build is `a9f60e62d7`,
and its run is the red one.
The second build is `fcbb41f64f`,
and its run is the green one.
The arm's own file and a host control are the whole of the change,
no release source of the package is touched,
and only the owner declares it complete:
what follows is unapproved and non-final.

The guest was made with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex`,
and the create's own lines printed the size and the image it took.
They are abridged here,
because a committed record names no machine identifier:
the machine's name and the project's region stand in angle brackets.

```text
[info] [2026-11-29T10:57:36.989Z] [mvm] [ovhCreate] the size named outright, made as typed, is b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
[info] [2026-11-29T10:57:36.989Z] [mvm] [ovhCreate] creating <the machine's name> (flavor b3-8-flex, image Ubuntu 24.04) in <the project's region>
```

It booted kernel `6.8.0-136-generic`,
and the preparation built and loaded OpenZFS `2.4.4-1` in it:

```text
prepare: the guest now runs the module this recipe built (zfs 2.4.4-1, spl 2.4.4-1, from /lib/modules/6.8.0-136-generic/extra/zfs.ko and /lib/modules/6.8.0-136-generic/extra/spl.ko)
```

`zfs version` answered `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1` beside it.

The steps' own wall times,
each from `date --iso-8601=seconds` at that step's start and end:

- the recipe's `create` ran from 2026-11-29T05:57:16-05:00 to 2026-11-29T05:58:39-05:00;
- the recipe's `prepare` ran from 2026-11-29T05:59:01-05:00 to 2026-11-29T06:09:54-05:00;
- the first `run` ran from 2026-11-29T06:10:21-05:00 to 2026-11-29T06:38:12-05:00,
and the guest's `cargo build --release --tests` inside it was 26 m 07 s;
- the second `run` ran from 2026-11-29T06:45:12-05:00 to 2026-11-29T07:13:08-05:00,
and the build inside it was 26 m 08 s;
- the recipe's `destroy` ran from 2026-11-29T07:15:28-05:00 to 2026-11-29T07:16:11-05:00.

The red run stopped at the fifth scene and sent no request.
Its line is the panic the driver's own nextest run printed:

```text
DESTRUCTION step=arm-5-enter
thread 'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction_guest_arm_tests::the_removal_destruction_guest_arms' (150929) panicked at src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_destruction_guest_arm_tests.rs:588:18:
the entry's proof refuses a replacement clone, and this run stopped with TheCloneCannotBeProved { slot: "fix-flaky-test", cause: "the pool answers `16044311636830445294` for `zfsstep15destruction/clones/fix-flaky-test`'s `cloneGuid`, where the add recorded `18103453430312760743`", recorded_guid: "18103453430312760743", answered_guid: Some("16044311636830445294") }
```

The green run's destruction arm passed,
and it printed the line each of its five scenes makes,
in the order it made them:

```text
DESTRUCTION healthy=destroyed snapshots=2 remaining=0 head=present
DESTRUCTION look=refused stop=origin-check-refused cause=origin-marked-before-the-unmount pending=none plan=none
DESTRUCTION first-check=refused stop=origin-check-refused cause=origin-marked-for-deferred-destroy sent=0 lost=nothing
DESTRUCTION head-check=refused stop=origin-check-refused cause=origin-marked-for-deferred-destroy plan=kept registration=kept
DESTRUCTION replacement=refused stop=the-clone-cannot-be-proved field=cloneGuid recorded=15096168031852009954 answered=16034008650642207384 origin-marked=1 sent=0 plan=none
DESTRUCTION done marks=0/1
```

Its own nextest run printed `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11584 filtered out`.
The cancel,
finish-pass and completion arms printed their markers unchanged,
which are the lines the part above records.
The refusal arm in the `native_binary` target passed too,
with its five `REMOVAL-ARMS` lines and `test result: ok. 1 passed`.

The step ended 1 on the step-14 lineage arm.
This run was the first to reach that arm.
`--no-fail-fast` is what let every arm run,
and the scene it stops at was added on 2026-11-28 by `42656b1848`:

```text
thread 'removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_guest_arm_tests::the_removal_lineage_guest_arms' (162473) panicked at src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_guest_arm_tests.rs:325:18:
one force refuses at the bookmark rule, not APlanStands { slot: "fix-flaky-test", path: "~/repo/.git/monochromatic-git-policy-cli/clone-destruction-plans/6990944645625972490" }
```

The scene this names was rewritten by `10855b1e34` on 2026-11-29T13:26:43-05:00:
`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_guest_arm_tests.rs:325`
now holds a blank line between two arms,
and `one force refuses at the bookmark rule` stands at
`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_guest_arm_tests.rs:347`.

That arm's first scene enters the removal and writes a destruction plan.
The scene that expects one force to refuse at a bookmark nothing explains then enters the same fixture with one force,
and the entry refuses the plan that stands before it reads a bookmark.
No round of this batch owns that arm,
so this part records it and leaves it as it is.

### The refusal arm's scenes, each at the refusal it names, 2026-11-29T06:25:20-05:00

Issue 6709:
the arm `zfs_removal_refusal_guest` was red in the guest above at its second scene,
because `b5fda7dced` made an unforced removal of a clone unmounted from its slot refuse before the removal's proof,
and every scene that meant to reach a proof's refusal asked for one.
This is one guest,
prepared by the recipe,
and a fresh build of `71bd37cadedc2bdaf22d4b7cd496baf958dbfb99`.
The round's own report holds the three planted builds that showed each changed scene red.
Only the owner declares it complete:
what follows is unapproved and non-final.

The guest was a `b3-8-flex` OVHcloud instance.
Its create's own line printed the flavor word and the image name and nothing of the counts:

```text
[info] [2026-11-29T11:04:15.360Z] [mvm] [ovhCreate] creating <the machine's name> (flavor b3-8-flex, image Ubuntu 24.04) in <the project's region>
```

What the guest answered when this round read it before the preparation:
`PRETTY_NAME="Ubuntu 24.04.4 LTS"`,
kernel `6.8.0-136-generic`,
`nproc` 2,
7,937,932 kB of memory and 48G of disk on `/`.
The preparation built OpenZFS `2.4.4-1` in it and the module loaded:
`zfs version` answered `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`,
and `/sys/module/zfs/version` answered `2.4.4-1`.

The steps' own wall times,
each from `date --iso-8601=seconds` at that step's start and end:

- the recipe's `create` ran from 2026-11-29T06:04:14-05:00 to 2026-11-29T06:05:31-05:00;
- the recipe's `prepare` ran from 2026-11-29T06:06:27-05:00 to 2026-11-29T06:19:05-05:00;
- `e2e:removal-lineage-proof`'s `run` ran from 2026-11-29T06:25:20-05:00 to 2026-11-29T06:57:55-05:00,
  and the guest's own build line inside it read ``Finished `release` profile [optimized] target(s) in 30m 46s``.

The arm passed and printed one marker per scene,
each naming the refusal that scene met,
in the order the scenes ran:

```text
REMOVAL-ARMS unmounted-clone=refused force=none clone=stands plan=nothing
REMOVAL-ARMS promoted=refused force=one refusal=the-clone-cannot-be-proved inherited-tuple=measured guid=17279270717260175007 group=393
REMOVAL-ARMS reverse-promotion=restored-lineage
REMOVAL-ARMS bookmark-stale=refused force=one refusal=bookmarks-refused name=removal-refusal/step8/monochromatic-git-worktree-clone-datasets/fix-flaky-test#from-gone
REMOVAL-ARMS whole-removal=done clone=gone snapshots=gone records=gone unmount=the-handler
REMOVAL-ARMS done
```

Its own result line was
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1397 filtered out; finished in 1.39s`,
where 1397 is how many tests the `native_binary` target holds and not a count of arms.
The `run` step itself ended 1:
the library arm `the_removal_destruction_guest_arms` failed at its fifth scene in the same run
(`the entry's proof refuses a replacement clone, and this run stopped with TheCloneCannotBeProved`),
which is issue 6679's and not this arm's,
so neither the arm script's marker greps nor the driver's own marker check ran.

### The slot-state driver's marker list and its step, 2026-11-29T07:17:59-05:00

This is issue 6711:
the slot-state arm's two removal answers,
the marker list the driver greps out of that arm's log,
and the control that now holds the two together on the host.
It is one guest,
made and destroyed by the round,
prepared by the recipe,
and built from a fresh build of `4c6d3d1c85ce6b378f5b3e04f1fd024c617561bb`,
whose branch was merged with `origin/main` at `7935651326fe4457757841505b1da4798caa8ef7` after the run.
Nothing here is approved or final:
the owner declares completion,
and what was checked is the step named below.

The create's own line named the size it took,
and the line is abridged here because a committed record names no machine identifier:

```text
[info] [2026-11-29T11:12:23.680Z] [mvm] [ovhCreate] creating <the machine's name> (flavor b3-8-flex, image Ubuntu 24.04) in <the project's region>
```

The guest booted kernel `6.8.0-136-generic`.
Its preparation built and loaded the module in it,
and `guest-build.log` records both answers as `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`.

The steps' own wall times,
each from `date --iso-8601=seconds` at that step's start and end:

- the recipe's `create` ran from 2026-11-29T06:12:09-05:00 to 2026-11-29T06:13:34-05:00;
- the recipe's `prepare` ran from 2026-11-29T06:13:45-05:00 to 2026-11-29T06:24:45-05:00;
- `e2e:zfs-slot-state`'s `run` ran from 2026-11-29T07:17:59-05:00 to 2026-11-29T07:27:01-05:00;
- the recipe's `destroy` ran from 2026-11-29T07:30:27-05:00 to 2026-11-29T07:30:58-05:00.

The arm's own result line was `test result: ok. 1 passed`,
with no `SKIPPED` line in its log,
and the step ended zero.
These are the marker lines `slot-state-arm.log` holds,
in the order the arm printed them:

```text
SLOT-STATE mounted class=mounted managed clone dataset=git-policy-cli-slot-state/step8/monochromatic-git-worktree-clone-datasets/one
SLOT-STATE record-behind-mount class=cannot be proved
MOVE-REFUSAL mounted cause=bound
MOVE-REFUSAL mounted git=refused-busy
MOVE-REFUSAL wrapper-mounted cause=bound status=refused
SLOT-STATE unmounted class=known unmounted clone intent=mount-requested
MOVE-REFUSAL unmounted cause=bound
MOVE-REFUSAL wrapper-unmounted cause=bound status=refused
MOVE-REFUSAL unmounted git=succeeded
PRUNE-POINTER intact registration=kept
PRUNE-POINTER restored registration=kept
REPAIR damaged registration=stands
SLOT-STATE pending-add class=pending add
SLOT-STATE pending-removal class=pending removal
REPAIR pruned registration=gone
SLOT-STATE scene slot=removal class=known unmounted clone intent=unmount-requested
REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands
REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone
SLOT-STATE scene slot=aliased-removal class=known unmounted clone intent=unmount-requested
REMOVAL wrapper-through-a-shell-alias class=known-unmounted-clone status=removed clone=gone records=gone
SLOT-STATE done
```

Both answers of the unmounted clone's removal are above,
which is what the list had lost before the round:
the unforced refusal and the removal one force makes.

Two plants showed the step red for the two ways an arm and its list can disagree,
and neither was committed.

- The arm made to fail:
  one assertion in the guest's build of the arm read the unforced removal's exit as `0` where the wrapper refuses with `1`.
  The step ended 1 at the arm,
  and its log holds the arm's own line:
  ``assertion `left == right` failed: an unforced removal of an unmounted clone is refused: `git worktree remove` is refused: the clone bound to the slot `removal` is unmounted from its slot, ... one force passes this refusal.``
  with `left: Some(1)` and `right: Some(0)`,
  and `test result: FAILED. 0 passed; 1 failed`.
- A marker taken out of the arm:
  the guest's build no longer printed `PRUNE-POINTER intact registration=kept`,
  so the arm passed with `test result: ok. 1 passed` and the step failed at its marker check.
  The step's own message for that run was one line and no more,
  `mvm exec exited 1; see guest-slot-state.log`,
  because the check was a bare `grep --quiet` whose failure ended the guest's script.
  The check now says the line it did not find,
  and the same plant run again with that change ended 1 with
  `the slot-state arm printed no line holding: PRUNE-POINTER intact registration=kept`.

### The removal lineage arm's bookmark-count scenes, 2026-11-29T15:17:25-05:00

Issue 6722:
the arm `the_removal_lineage_guest_arms` stopped at `APlanStands` in the scene that counts the forces,
because its own first scene had left the clone's destruction plan standing,
so neither `REMOVAL bookmark-count=one-refused` nor `REMOVAL bookmark-count=two-passed` had been printed by a guest.
The arm takes that first scene's plan away before the force scenes enter,
and a host control holds the entry's answers with the package's scripted pool;
no release source of the package changes.
This part is one `b3-8-flex` guest,
the recipe's `create` and `prepare`,
four runs of `e2e:removal-lineage-proof`,
and a fresh build of `4c319d8d44710be34c2c149f0c5204cf3eb5c13e` at the first run
and of `ca91f40948bed7ee300af6b1aa2bd34bd444e657` at the three after it.
Only the owner declares it complete:
what follows is unapproved and non-final.

The guest was made with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex`,
and its create's own line printed the size it took.
That line is abridged here,
because a committed record names no machine identifier and no region:

```text
[info] [2026-11-29T18:22:48.344Z] [mvm] [ovhCreate] the size named outright, made as typed, is b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax; the first region whose quota holds it is <the project's region>
[info] [2026-11-29T18:22:48.344Z] [mvm] [ovhCreate] creating <the machine's name> (flavor b3-8-flex, image Ubuntu 24.04) in <the project's region>
```

It answered `Ubuntu 24.04.4 LTS` and kernel `6.8.0-136-generic` before its preparation,
and the preparation built and loaded OpenZFS `2.4.4-1` in it:

```text
prepare: the guest now runs the module this recipe built (zfs 2.4.4-1, spl 2.4.4-1, from /lib/modules/6.8.0-136-generic/extra/zfs.ko and /lib/modules/6.8.0-136-generic/extra/spl.ko)
```

`zfs version` answered `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1` beside it.

The steps' own wall times,
each from `date --iso-8601=seconds` at that step's start and end:

- the recipe's `create` ran from 2026-11-29T13:22:31-05:00 to 2026-11-29T13:24:01-05:00;
- the recipe's `prepare` ran from 2026-11-29T13:26:19-05:00 to 2026-11-29T13:37:13-05:00;
- the first `run` ran from 2026-11-29T13:38:42-05:00 to 2026-11-29T14:06:21-05:00;
- the `run` under a plant that lets one force pass a bookmark nothing explains,
  from 2026-11-29T14:09:04-05:00 to 2026-11-29T14:36:49-05:00,
  ended 1 at the arm's one-force scene;
- the `run` under a plant that lets no force pass such a bookmark,
  from 2026-11-29T14:47:35-05:00 to 2026-11-29T15:14:45-05:00,
  ended 1 at the arm's two-force scene;
- the last `run` ran from 2026-11-29T15:17:25-05:00 to 2026-11-29T15:45:09-05:00,
  and the guest's build inside it read ``Finished `release` profile [optimized] target(s) in 25m 36s``;
- the recipe's `destroy` ran from 2026-11-29T15:46:22-05:00 to 2026-11-29T15:46:49-05:00.

The last `run` ended zero,
and these are the lines its `removal-lineage-arm.log` holds,
in the order the arms printed them:

```text
CANCEL destroyed=zfsstep17cancel/clones/fix-flaky-test@sanoid-hourly-2026-11-22_03 plan=kept mounted=at-its-slot
CANCEL already-cancelled=reported plan=removed requests=0
CANCEL done
FINISH guest=<the guest's name> pool=zfsstep16finish
FINISH step=arm-1-build
FINISH step=arm-1-enter
FINISH left=head-gone registration=standing binding=standing
FINISH step=arm-2-enter
FINISH settled=registration records=removed plan=removed claim=released lines=2
FINISH done
COMPLETION guest=<the guest's name> pool=zfsstep16completion
COMPLETION step=arm-1-build
COMPLETION step=arm-1-enter
COMPLETION mounted=refused sent=0 snapshot=kept
COMPLETION step=arm-2-build
COMPLETION step=arm-2-enter
COMPLETION healthy=destroyed snapshots=2 head=gone origin=gone registration=gone
COMPLETION step=arm-3-build
COMPLETION step=arm-3-enter
COMPLETION blocked=origin registration=settled plan=removed record=blocked
COMPLETION step=arm-4-build
COMPLETION step=arm-4-first-enter
COMPLETION step=arm-4-second-enter
COMPLETION resume=finished requests=0 registration=settled
COMPLETION done marks=0
DESTRUCTION guest=<the guest's name> pool=zfsstep15destruction
DESTRUCTION step=fixture-open
DESTRUCTION step=arm-1-build
DESTRUCTION step=arm-1-enter
DESTRUCTION healthy=destroyed snapshots=2 remaining=0 head=present
DESTRUCTION step=arm-2-build
DESTRUCTION step=arm-2-enter
DESTRUCTION look=refused stop=origin-check-refused cause=origin-marked-before-the-unmount pending=none plan=none
DESTRUCTION step=arm-3-build
DESTRUCTION step=arm-3-enter
DESTRUCTION first-check=refused stop=origin-check-refused cause=origin-marked-for-deferred-destroy sent=0 lost=nothing
DESTRUCTION step=arm-4-build
DESTRUCTION step=arm-4-enter
DESTRUCTION head-check=refused stop=origin-check-refused cause=origin-marked-for-deferred-destroy plan=kept registration=kept
DESTRUCTION step=arm-5-build
DESTRUCTION step=arm-5-enter
DESTRUCTION replacement=refused stop=the-clone-cannot-be-proved field=cloneGuid recorded=12589989144448769613 answered=17935575421665285578 origin-marked=1 sent=0 plan=none
DESTRUCTION done marks=0/1
REMOVAL guest=<the guest's name> pool=zfsstep14
REMOVAL healthy=entered snapshots=1 bookmarks=0
REMOVAL promoted=refused cause="origin-is-not-the-recorded-one" protected=survived
REMOVAL reverse-promotion=proved origin=zfsstep14/checkout@origin
REMOVAL bookmark-live=passed
REMOVAL bookmark-stale=refused name=zfsstep14/clones/fix-flaky-test#from-gone
REMOVAL bookmark-count=one-refused name=zfsstep14/clones/fix-flaky-test#from-gone
REMOVAL bookmark-count=two-passed lost=zfsstep14/clones/fix-flaky-test#from-gone
REMOVAL grants=lineage-changing-absent
REMOVAL replacement=refused field=cloneGuid
REMOVAL done
REMOVAL-ARMS unmounted-clone=refused force=none clone=stands plan=nothing
REMOVAL-ARMS promoted=refused force=one refusal=the-clone-cannot-be-proved inherited-tuple=measured guid=6962712953253587039 group=1628
REMOVAL-ARMS reverse-promotion=restored-lineage
REMOVAL-ARMS bookmark-stale=refused force=one refusal=bookmarks-refused name=removal-refusal/step8/monochromatic-git-worktree-clone-datasets/fix-flaky-test#from-gone
REMOVAL-ARMS whole-removal=done clone=gone snapshots=gone records=gone unmount=the-handler
REMOVAL-ARMS done
```

It printed two result lines:
`Summary [   4.107s] 5 tests run: 5 passed, 11632 skipped` and
`Summary [   2.376s] 1 test run: 1 passed, 1397 skipped`.

### The resume's force counts at a plan that stands beside a bookmark nothing explains, 2026-11-29T20:07:49-05:00

Issue 6722's round held the bookmark rule for a fresh removal and named what it left:
no guest arm covered the resume's own force handling:
a destruction plan that stands,
a bookmark nothing explains,
and one force and two.
This part is that scene read once with no force,
once with one and once with two.
It is one `b3-8-flex` guest,
the recipe's `create` and `prepare`,
a fresh build of `96e83fe5b52b09ed9e599e9d7519cf66102c97ab` inside the guest,
and one `e2e:removal-lineage-proof` `run`.
The arm enters the removal once and leaves the plan it writes standing,
bookmarks a snapshot made after that record and destroys the snapshot,
so the bookmark carries a tuple no plan line and no live snapshot explains,
and the `unmount` request the first entry filed stands on the clone,
which is the state a run killed after that write leaves.
No release source of the package changes,
and only the owner declares it complete:
what follows is unapproved and non-final.

The create's own line printed the size and the image it took,
abridged here because a committed record names no machine identifier,
and the guest's own release name was not read this run:

```text
[info] [2026-11-30T00:51:04.371Z] [mvm] [ovhCreate] the size named outright, made as typed, is b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax; the first region whose quota holds it is <the project's region>
[info] [2026-11-30T00:51:04.371Z] [mvm] [ovhCreate] creating <the machine's name> (flavor b3-8-flex, image Ubuntu 24.04) in <the project's region>
```

It booted kernel `6.8.0-136-generic`,
and the preparation built and loaded OpenZFS `2.4.4-1` in it:

```text
prepare: the guest now runs the module this recipe built (zfs 2.4.4-1, spl 2.4.4-1, from /lib/modules/6.8.0-136-generic/extra/zfs.ko and /lib/modules/6.8.0-136-generic/extra/spl.ko)
```

`zfs version` answered `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1` beside it.

The steps' own wall times,
each from `date --iso-8601=seconds` at that step's start and end:

- the recipe's `create` ran from 2026-11-29T19:50:45-05:00 to 2026-11-29T19:52:08-05:00;
- the recipe's `prepare` ran from 2026-11-29T19:52:20-05:00 to 2026-11-29T20:03:29-05:00;
- `e2e:removal-lineage-proof`'s `run` ran from 2026-11-29T20:07:49-05:00 to 2026-11-29T20:37:52-05:00,
  and the guest's build inside it read ``Finished `release` profile [optimized] target(s) in 26m 11s``;
- the recipe's `destroy` ran from 2026-11-29T22:25:14-05:00 to 2026-11-29T22:26:24-05:00.

The `run` ended zero,
and these are the lines `removal-lineage-arm.log` holds,
in the order the arms printed them:

```text
CANCEL destroyed=zfsstep17cancel/clones/fix-flaky-test@sanoid-hourly-2026-11-22_03 plan=kept mounted=at-its-slot
CANCEL already-cancelled=reported plan=removed requests=0
CANCEL done
FINISH guest=<the guest's name> pool=zfsstep16finish
FINISH step=arm-1-build
FINISH step=arm-1-enter
FINISH left=head-gone registration=standing binding=standing
FINISH step=arm-2-enter
FINISH settled=registration records=removed plan=removed claim=released lines=2
FINISH done
COMPLETION guest=<the guest's name> pool=zfsstep16completion
COMPLETION step=arm-1-build
COMPLETION step=arm-1-enter
COMPLETION mounted=refused sent=0 snapshot=kept
COMPLETION step=arm-2-build
COMPLETION step=arm-2-enter
COMPLETION healthy=destroyed snapshots=2 head=gone origin=gone registration=gone
COMPLETION step=arm-3-build
COMPLETION step=arm-3-enter
COMPLETION blocked=origin registration=settled plan=removed record=blocked
COMPLETION step=arm-4-build
COMPLETION step=arm-4-first-enter
COMPLETION step=arm-4-second-enter
COMPLETION resume=finished requests=0 registration=settled
COMPLETION done marks=0
DESTRUCTION guest=<the guest's name> pool=zfsstep15destruction
DESTRUCTION step=fixture-open
DESTRUCTION step=arm-1-build
DESTRUCTION step=arm-1-enter
DESTRUCTION healthy=destroyed snapshots=2 remaining=0 head=present
DESTRUCTION step=arm-2-build
DESTRUCTION step=arm-2-enter
DESTRUCTION look=refused stop=origin-check-refused cause=origin-marked-before-the-unmount pending=none plan=none
DESTRUCTION step=arm-3-build
DESTRUCTION step=arm-3-enter
DESTRUCTION first-check=refused stop=origin-check-refused cause=origin-marked-for-deferred-destroy sent=0 lost=nothing
DESTRUCTION step=arm-4-build
DESTRUCTION step=arm-4-enter
DESTRUCTION head-check=refused stop=origin-check-refused cause=origin-marked-for-deferred-destroy plan=kept registration=kept
DESTRUCTION step=arm-5-build
DESTRUCTION step=arm-5-enter
DESTRUCTION replacement=refused stop=the-clone-cannot-be-proved field=cloneGuid recorded=17537519123391652005 answered=2304445357529704072 origin-marked=1 sent=0 plan=none
DESTRUCTION done marks=0/1
REMOVAL guest=<the guest's name> pool=zfsstep14
REMOVAL healthy=entered snapshots=1 bookmarks=0
REMOVAL promoted=refused cause="origin-is-not-the-recorded-one" protected=survived
REMOVAL reverse-promotion=proved origin=zfsstep14/checkout@origin
REMOVAL bookmark-live=passed
REMOVAL bookmark-stale=refused name=zfsstep14/clones/fix-flaky-test#from-gone
REMOVAL bookmark-count=one-refused name=zfsstep14/clones/fix-flaky-test#from-gone
REMOVAL bookmark-count=two-passed lost=zfsstep14/clones/fix-flaky-test#from-gone
REMOVAL grants=lineage-changing-absent
REMOVAL replacement=refused field=cloneGuid
REMOVAL done
RESUME guest=<the guest's name> pool=zfsstep14resume
RESUME fresh=entered snapshots=1 plan=stands
RESUME bookmark-nothing-explains=zfsstep14resume/clones/fix-flaky-test#from-made-after source-snapshot=gone
RESUME no-force=refused refusal=bookmarks-refused asked=0 plan=kept request=kept
RESUME one-force=refused refusal=bookmarks-refused asked=0 plan=kept request=kept
RESUME two-forces=adopted refusal=none asked=1 lines-kept=1 plan=rewritten bookmark=lost request=this-runs
RESUME done
```

The status lines that say which arms those markers came from:

```text
        PASS [   0.614s] (1/6) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_cancel_command_guest_arm_tests::the_cancel_command_guest_arms
        PASS [   0.403s] (2/6) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_guest_arm_tests::the_removal_finish_pass_guest_arms
        PASS [   1.104s] (3/6) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_guest_arm_tests::the_removal_completion_guest_arms
        PASS [   1.324s] (4/6) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction_guest_arm_tests::the_removal_destruction_guest_arms
        PASS [   0.564s] (5/6) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_guest_arm_tests::the_removal_lineage_guest_arms
        PASS [   0.404s] (6/6) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_resume_guest_arm_tests::the_removal_resume_guest_arms
     Summary [   4.423s] 6 tests run: 6 passed, 11636 skipped
        PASS [   2.378s] (1/1) monochromatic-git-policy-cli::native_binary zfs_removal_refusal_guest::zfs_removal_refusal_guest
     Summary [   2.379s] 1 test run: 1 passed, 1397 skipped
```

## Guest work that runs longer than the agent's safe length

A guest command of a Rust driver's step runs in a process group of its own,
which is what lets the step's bound stop everything the command started
(`package/git-policy/cli.container-tests/src/guest_execution_program_runner.rs`).
The same separation is why the interrupt key does not reach a step:
the kernel sends it to the driver's own group and to nothing else,
so a driver that is interrupted or terminated stops every step it still has running,
says in one line which command in which process group it stopped,
and then ends the way the signal ends a program
(`package/git-policy/cli.container-tests/src/guest_execution_live_steps.rs` and
`package/git-policy/cli.container-tests/src/guest_execution_live_steps_process.rs`).
A guest the interrupted run had made is left as it was,
because taking a guest away is a step of the run's own,
so the guest's name and `mvm destroy` are what a person needs next.

A long command in a guest can lose its result:
the kernel ends a process in the guest agent's unit,
systemd stops the unit,
and the agent that answers the next status request has never heard of the command
(`doc/troubleshooting/mvm-guest-agent-forgets-a-long-commands-result.md`).
The record names mvm's own five minutes for an unanswered request,
and the case it was found on is a seven-minute build;
nothing in it shows a plain guest command losing its result under five minutes.
So the work that runs detached is a guest command bounded above five minutes,
or one measured above them:
a script started with `setsid nohup` that appends its own status line,
whose end this host reads from that line
(`package/git-policy/cli.container-tests/src/guest_script_detached_start.rs` and
`package/git-policy/cli.container-tests/src/guest_script_detached_await.rs`).

The launcher says whether the step file started at all,
which `exit 0` from a shell that only forked cannot say.
The step file's first line writes `/mnt/shared/<log>.started`,
holding its own shell's pid.
The launcher removes an earlier attempt's record,
then starts the step file.
It waits for the new record as long as `STEP_START_RECORD_WAIT_SECONDS` in
`package/git-policy/cli.container-tests/src/guest_script_time_bounds.rs` allows,
and a launcher that finds none exits `3`.
The host reports that status as the state it is,
so a log that will never appear is named at the start,
a minute or so after the start rather than at the end of the step's own bounds.

The adoption driver's detached step
(`check_guest_adoption_detached.rs` in `package/git-policy/cli.e2e/src/`)
runs its build and every arm that takes minutes that way,
the step 22 driver has the same helper
(`package/git-policy/cli.e2e/src/measure_guest_zfs_step_22_detached_step.rs`),
and the removal-lineage and settling drivers start their build and their arm detached in the driver itself.
So the removal-lineage,
settling,
cancel-and-settle,
forced-act and step-22 drivers
(`package/git-policy/cli.e2e/src/check_guest_removal_lineage_run.rs`,
`check_guest_settling_run.rs`,
`check_guest_cancel_and_settle_run.rs`,
`check_guest_forced_act_driver.rs` and `measure_guest_zfs_step_22_arms.rs`) hold no plain guest command at all,
and the three plain commands the adoption driver still holds
are `store_dataset` in `package/git-policy/cli.e2e/src/check_guest_adoption_store_dataset.rs`,
`delegation` in `package/git-policy/cli.e2e/src/check_guest_adoption_delegation_arm.rs` and
`snapdir_matrix` in `package/git-policy/cli.e2e/src/check_guest_adoption_snapdir_arm.rs`,
each bounded at 900 s by `ARM_TIMEOUT_MILLISECONDS` in `check_guest_adoption_fixture.rs`
and none timed on its own.
The rule that a guest command bounded above five minutes runs detached covers those three as written:
each is bounded above the five minutes,
and nothing has timed one,
so a round that keeps them plain owes either a measurement under five minutes
or a detached script.
The forced act's driver started its build and its arm detached on 2026-11-28,
after a plain `mvm exec` lost a build of 34 minutes to one unanswered status
request while five other guests ran on this host.
The slot-state driver holds one plain guest command only,
its arm (`run_step` in `check_guest_slot_move_run.rs`):
its build runs detached through `build_detached` in `check_guest_slot_move_build.rs`,
since it took 6m 07s on 2026-11-27.

Every plain guest command in this package is listed here,
with the bound it carries and the duration recorded for it.
None of them is changed by issue 6639.
The durations are the round of issue 6612's own guest run of 2026-11-27,
where a step's duration is its whole step:

- `run_deferred_origin_arm` in `package/git-policy/cli.e2e/src/check_guest_deferred_origin_run.rs`
  runs the crate's test build,
  with a bound of 2,400 s (`CRATE_BUILD_TIMEOUT_MS` in `check_guest_deferred_origin_script_text.rs`).
  It took 9m 21s at two jobs,
  then 13m 59s at one job.
- The same function runs that driver's arm,
  with a bound of 900 s (`ARM_TIMEOUT_MS` in `check_guest_deferred_origin_script_text.rs`).
  Its whole `run` took 568 s at two jobs and 843 s at one,
  of which the build is 561 s and 839 s.
- `package/git-policy/cli.e2e/src/check_guest_forced_act_driver.rs` was two of these,
  its crate test build and its arm,
  and both started detached on 2026-11-28.
  The build took 8m 30s at two jobs and 14m 35s at one job before that,
  then 34m 55s and 39m 22s on 2026-11-27 and 2026-11-28 while five or more other guests ran on this host.
- `run_pool_step` in `package/git-policy/cli.e2e/src/check_guest_git_lock_steps.rs` is the guest's pool,
  with a bound of 1,800 s.
  It is not timed on its own.
- `run_work_step` in `package/git-policy/cli.e2e/src/check_guest_git_lock_steps.rs` runs the crate's test build,
  with a bound of 2,400 s.
  It took 11m 31s as the narrowed `--test native_binary` build.
- The same function runs the lock arm,
  with a bound of 1,800 s.
  Its whole `run` took 697 s,
  of which the build is 691 s.
- `run_step` in `package/git-policy/cli.e2e/src/check_guest_slot_move_run.rs` is the slot-state arm,
  with a bound of 1,800 s (`ARM_TIMEOUT_MS * 2` from `check_guest_slot_move_markers.rs`);
  its build runs detached through `build_detached` in `check_guest_slot_move_build.rs`,
  since it took 6m 07s on 2026-11-27.
  Its whole `run` took 371 s,
  of which the build is 367 s.
- `package/git-policy/cli.e2e/src/check_guest_doctor_steps.rs` runs the doctor driver's crate build and doctor arm,
  with bounds of 5,400 s (`CRATE_BUILD_TIMEOUT_MS`) and 2,700 s (`ARM_TIMEOUT_MS`) from
  `check_guest_doctor_constants.rs`;
  both are started detached.
  The build took 516 s.
  The arm is not timed on its own;
  it printed its 25 claims and passed.
- The same step runs the gatherer's arm,
  `zfs_doctor_clone_facts_guest` in
  `src/the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/clone_facts_guest_arm_tests.rs`,
  in the same bound and the same guest:
  it builds six managed clones in one repository
  (mounted,
  unmounted,
  staged under the cache,
  one whose removal stopped after its first write,
  one whose origin snapshot carries the deferred-destroy mark,
  and one a task in another mount namespace holds),
  gathers each with `LiveCloneFactsReads`,
  and prints one `CLONE-FACTS-GUEST` claim per state plus one that the gather wrote no record.
  The task `//package/git-policy/cli:e2e.doctor-zfs-route` runs the doctor driver,
  so a round runs it as:

  ```sh
  # package/git-policy/cli: one throwaway guest for both arms
  MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.doctor-zfs-route -- all --name zfs-r4-clone-facts --log-dir <dir>
  ```
- `run_check_guest_snapshot_schedule_prepare_step` in
  `package/git-policy/cli.e2e/src/check_guest_snapshot_schedule_guest_steps.rs` is the Sanoid install,
  with a bound of 600 s (`SANOID_INSTALL_TIMEOUT_MS` in `check_guest_snapshot_schedule_constants.rs`).
  It is part of a whole `all` of 575 s.
- `run_check_guest_snapshot_schedule_build_step` in the same module is the crate's build,
  with a bound of 2,400 s (`CRATE_BUILD_TIMEOUT_MS`).
  It took 4m 01s.
- `run_check_guest_snapshot_schedule_arm_step` in the same module is the Sanoid arm,
  with a bound of 1,200 s (`ARM_TIMEOUT_MS`).
  It is part of the same 575 s.
- `store_dataset` in `package/git-policy/cli.e2e/src/check_guest_adoption_store_dataset.rs` is the store's dataset,
  with a bound of 900 s.
  Its publication-fsync probe runs detached through `publication_fsync` in the same module.
  It is not timed on its own,
  and the driver's whole `run` took 1,758 s with its detached arms.
- `delegation` in `package/git-policy/cli.e2e/src/check_guest_adoption_delegation_arm.rs` is the delegation arm,
  with a bound of 900 s.
  It is not timed on its own.
- `snapdir_matrix` in `package/git-policy/cli.e2e/src/check_guest_adoption_snapdir_arm.rs` is the `snapdir` matrix,
  with a bound of 900 s.
  It is not timed on its own.
- `red` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs `red_script`
  in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_base.rs`,
  with a bound of 900 s.
  It is not timed on its own.
- `probe_dataset_arm` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs
  `probe_dataset_script` in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_base.rs`,
  with a bound of 900 s.
  It is not timed on its own.
- `green` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs `green_script`
  in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_green.rs`,
  with a bound of 900 s.
  It took 34 s.
- `gate_skip` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs `gate_skip_script`
  in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_refusals.rs`,
  with a bound of 900 s.
  It is not timed on its own.
- `m9_busy` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs `m9_busy_script`
  in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_refusals.rs`,
  with a bound of 900 s.
  It is not timed on its own.
- `no_configuration` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs
  `no_configuration_script` in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_no_configuration.rs`,
  with a bound of 900 s.
  It is not timed on its own.
- `m2_controls` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs `m2_controls_script`
  in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_table.rs`,
  with a bound of 900 s.
  It is not timed on its own.
- `m7_scan` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs `m7_scan_script`
  in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_scan.rs`,
  with a bound of 900 s.
  It is not timed on its own.
- `m3_kill` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs `m3_kill_script`
  in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_kill.rs`,
  with a bound of 1,500 s.
  It took 182 s.
- `m1_key` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs `m1_key_script`
  in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_keys.rs`,
  with a bound of 900 s.
  It is not timed on its own.
- `m1_read_write` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs
  `m1_read_write_script` in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_keys.rs`,
  with a bound of 900 s.
  It is not timed on its own.
- `timings` in `package/git-policy/cli.e2e/src/check_guest_start_probe_arms.rs` runs `timings_script`
  in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_timings.rs`,
  with a bound of 1,500 s.
  It took 14 s.
- `timings_boot_first` in `package/git-policy/cli.e2e/src/check_guest_start_probe_timings.rs` runs
  `timings_boot_first_script` in `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_timings.rs`,
  with a bound of 900 s.
  It took 12 s.
- The judge in `package/git-policy/cli.e2e/src/check_guest_lost_events_driver.rs` runs `judge_arguments`
  from `package/git-policy/cli.e2e/src/check_guest_lost_events_zed_arms.rs` plainly,
  with a bound of 300 s (`JUDGE_BOUND_SECONDS` in `check_guest_lost_events_fixture.rs`).
  It is not timed on its own;
  it reads the deliveries and the receipts the case script left and prints `LOST-EVENTS every case held`.

## The management grammar's two ZFS route words

`check_guest_cancel_and_settle` in `package/git-policy/cli.e2e/src/bin/check_guest_cancel_and_settle.rs`
runs the two words the management grammar admits in a guest of the same recipe:
`git monochromatic-git-policy-cli cancel-worktree-removal <slot>` and
`git monochromatic-git-policy-cli settle-worktree-clone-record <slot>
--confirm-removal-of <slot> --confirm-clone-guid <digits>`.
Both commands read `/dev/zfs` and this process's mount table,
so the arms run only in a guest of the round's own,
and each one starts the built wrapper through a `git` link in a fixture search
path with an environment that names no session bus.

The arms live in `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_grammar_commands_guest_tests.rs`
and run one at a time,
one `native_binary` nextest run each,
because each builds the design's checkout and its clone over the same pool:
the cancel word's refusal of a slot no removal has touched,
the settling word's refusal of a clone that still stands and its settlement of a
clone a person destroyed outside the wrapper,
and the cancel word's reversal of a removal a kill left,
which the shipped handler answers on its own sweep while the wrapper waits for the receipt.

Every arm's fixture is the add's own state rather than a hand-written one:
the binding record of a filled slot,
the origin-side inventory read from the guest's pool
(`binary_zfs_origin_inventory_guest_fixture.rs`),
the clone's copied administration exchanged for the registration pointer
(`git-administered-copy` beside it),
and the clone's own `unmount` request,
which the killed removal's arm writes where the real unmount writes it before it waits for the receipt.
A command that reads the slot's pointer meets a directory until that exchange runs,
and a removal's entry has nothing to prove its lineage against until the inventory is published.
The driver runs the three arms in one guest,
so an arm takes down the clone an earlier arm left mounted before it rebuilds the layout,
because a mount holds the dataset the rebuild destroys.

The cancel word's two refusals are told apart by what the slot holds:
a slot whose records hold no plan,
no staged record and no `unmount` request is refused with exit `2` as not being removed,
and a slot name no folder answers is a damaged `.git` pointer at exit `1`
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/cancelling_a_zfs_clone_removal/the_proof_reads.rs`,
`read_the_records`),
so an arm about a slot no removal has touched names a slot the fixture built.

A run passes only when the pulled `grammar-commands-arm.log` carries every `GRAMMAR` line and no `SKIPPED` line.

Each arm compares `/etc/hostname` to `CLI_GIT_ZFS_GRAMMAR_GUEST` itself,
before it builds anything,
so the driver exports the hostname form the backend answers on
(`hostname_of` in `package/git-policy/cli.container-tests/src/guest_options_backend.rs`),
which is the run's name on a libvirt guest and `mvm-<name>` on an OVHcloud instance.

```sh
# package/git-policy/cli: one throwaway guest for all three arms
MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.cancel-and-settle-commands -- all --backend ovh --name <guest> --log-dir <dir>
```

The size a guest round names is `b3-8-flex`:
2 vCPUs,
8000 MiB and 50 GB of disk,
about CA$0.098 an hour,
and five of them fit inside the project's 44000 MiB quota at once.
That is the owner's answer of 2026-11-28
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"The size guest rounds name"),
whose option said what it gives up:
half the cores,
so each build takes longer than on four,
and the forced-removal arms had only run on 100 GB of disk until 2026-11-29.
A round whose arm does not fit says so and takes the next flexible size up.

## The step 22 measurement driver

`measure_guest_zfs_step_22` in `package/git-policy/cli.e2e/src/bin/measure_guest_zfs_step_22.rs`
runs plan step 22's guest half in a guest of the same recipe:
the add against ordinary Git with an interleaved control,
the mount request's wait,
the unmount's with the holder scan,
the sweep's cost at sixteen and at sixty-four clones,
what expiration and removal free,
the forced arm's three waits,
and the snapshot-destroy request budget
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
step 22).
Its build,
its two pools,
its measurement arm
and the holder scan beside it are in `package/git-policy/cli.e2e/src/measure_guest_zfs_step_22_arms.rs`,
with the detached-step reader selection in `package/git-policy/cli.e2e/src/measure_guest_zfs_step_22_detached_step.rs`,
and two more arms live beside the measurement arm as files of the `native_binary` test target,
which the same test calls in the order the record reads:
`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_step_22_large_parent_guest_tests.rs`
sweeps a parent at 16,
64,
128,
256 and 512 clones after the run-to-run spread on unchanged input,
and `binary_zfs_step_22_pinned_output_guest_tests.rs` writes incompressible bytes,
pins them with an hourly snapshot,
overwrites them,
and reads what a clone's removal,
the snapshot's expiry and the live copy's removal free,
beside the same counts over one repeated byte as the probe's positive control.
The numbers one run took are recorded in `doc/planning/cli-git-zfs-step-22-guest-half-measurements.md`;
the task `//package/git-policy/cli:e2e.zfs-step-22-measurements` runs the driver,
so a round that needs the numbers again runs that task:

```sh
# package/git-policy/cli: one throwaway guest for the whole measurement
MVM_BACKEND=libvirt pants --no-pantsd run //package/git-policy/cli:e2e.zfs-step-22-measurements -- all --name <guest> --log-dir <dir>
```

## The step 21 guest arms

`check_guest_zfs_step_21` in `package/git-policy/cli.e2e/src/bin/check_guest_zfs_step_21.rs`
runs plan step 21's guest half in a guest of the same recipe:
the pnpm offline frozen-lockfile install after an add beside the same install on the checkout's own dataset,
the Cargo clean with its lock recovered across file systems,
the mise launcher repair,
the watch rebinding after a clone's fill,
and the queued repair beside the inline one
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
step 21).
Its steps are in the `check_guest_zfs_step_21_*.rs` modules beside the driver:
the Node tooling the pnpm arm starts,
the crate's test build,
the file-backed pool,
and the arms themselves,
which are the one test `binary_zfs_step_21_guest_tests.rs` holds,
reached through the crate's own guest-arm files beside it.
`pants --no-pantsd run //package/git-policy/cli:e2e.zfs-step-21-arms` runs this driver in a throwaway guest,
and a round that needs these arms runs that task rather than the file by hand.

The arms add worktrees on the step 19 design's layout,
which the guest makes rather than finds because the owner's migration has not run,
and each arm clears the slot it made,
so one guest serves the whole run.
Each measured arm alternates its order with its control inside the same round,
and the pulled log carries one `STEP21` line per thing an arm did,
the readings of each side,
and the ratio of the two,
so a run that reported an arm without performing it fails the marker check.

`create` and `prepare` are the recipe's own steps;
`tools` installs the distribution's `nodejs` and `npm` and the `pnpm` the repair starts;
`build` pushes this checkout and builds the test target;
`run` lays the pool and runs the arms;
`destroy` takes the guest away.
`all` runs them in that order and destroys the guest even when a step refused.

```sh
# package/git-policy/cli: one throwaway guest, step by step
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.zfs-step-21-arms -- create --name <guest> --log-dir <dir>
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.zfs-step-21-arms -- prepare --name <guest> --log-dir <dir>
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.zfs-step-21-arms -- tools --name <guest> --log-dir <dir>
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.zfs-step-21-arms -- build --name <guest> --log-dir <dir>
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.zfs-step-21-arms -- run --name <guest> --log-dir <dir>
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.zfs-step-21-arms -- destroy --name <guest> --log-dir <dir>
```
## The lost-event triggers' guest cases

Use `e2e:lost-event-triggers` to check delivery and ordering through a real `zfs-zed.service`.
The guest replays a request on start,
drops unrelated events with and without a waiting caller,
runs overlapping handlers,
replaces a stale receipt and answers an unmount pending across a restart.

The fixture uses the real event filter,
run claim,
pending mark and receipt writer.
The body of each pass reads a request from `/opt/lost-events` and writes the receipt.
See [the release checks][live-zed] for the separate test with an encrypted checkout and the real Git commands.

### Prepare the test executable

Use a **trusted** native test archive for the source revision being checked.
The driver runs its `native_binary` executable with `--list` on the host.
The binary must run on both the host and the guest.
The release executable has no Rust test entry points.
Reuse a compatible archive.
When one needs building,
the existing `native:test:archive` task writes `target/verification/native-tests.tar.zst` in this package.
Run the build where Cargo's cache is warm.

```sh
# From the repository root with an existing trusted archive
pants --no-pantsd run //package/git-policy/cli:e2e.lost-event-triggers -- check --test-archive "$archive"
```

The host check needs no guest backend.
It selects one executable under `target/`,
requires both fully qualified test names and prints its SHA-256.
Use an absolute path for an archive outside the package.
Omit `--test-archive` to read this package's default archive.
A matching digest confirms the transfer.
It does not establish the source revision or the archive's origin.

### Run on a disposable guest

```sh
# From the repository root with a unique guest name and an absolute log folder
MVM_BACKEND=ovh pants --no-pantsd run //package/git-policy/cli:e2e.lost-event-triggers -- all \
  --name "$guest" --log-dir "$logs" --test-archive "$archive"
```

`all` checks the archive before creating the machine.
Both `all` and the driver's own `prepare` step call the shared recipe's `prepare-zfs` step.
That prepares OpenZFS for the running kernel without installing Rust or compiling nextest.
The driver pushes only the selected test executable and verifies its digest after installation.
The guest must have no imported pool,
existing handler or sweep state.
It makes a file-backed pool named `zfsr9`.
ZED reads the handler in `/opt/openzfs-2.4.4/etc/zfs/zed.d` on the recipe's build
or `/etc/zfs/zed.d` with the distribution daemon.

Inspect `lost-event-arm.log` for the case markers and delivery trace.
Check `lost-event-judge.log` for exactly one passing judge and `LOST-EVENTS every case held`.
See [diagnosing missing deliveries][guest-failures] for the negative controls.

The individual steps are `create`,
`prepare`,
`arms`,
`judge` and `destroy`.
`all` destroys only a guest it created.
`--keep-guest` retains it after success or failure.
Use `destroy` with the same backend and guest name once inspection is over.

[live-zed]: ../doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md
[guest-failures]: ../../../../doc/troubleshooting/git-zfs-ordering-guest-runs-no-tests-or-waits-for-a-completed-event.md

## The system unit's phase, its control's red, and a typed two-force removal against a held clone, 2026-11-30T08:04:56-05:00

Round of 2026-11-30 over the alpha.58 read's ninth and fourteenth findings,
unapproved and non-final:
only the owner declares work complete.

What it covers:
the arm's phase for a task of a system unit,
which the read found arranged so that its control could not fail for the reason it was written for,
and three arms of the forced removal's driver that type
`git worktree remove --force --force` at a clone a child of the run holds.
The wrapper the arms exercised is `main`'s code at `012c437ae4`:
the guest built this branch at `3ce6bdb865`,
whose five files under `package/git-policy/cli/src` against that commit are all test files or the child-start ledger,
so no release source of the wrapper differs between the two trees.
`main` moved after these runs,
to `48570f009a`,
whose round changed sixty-five release sources of the wrapper;
this branch merged that as `dd6da1e66d`,
and no arm here was run again against it.
The same guest carried every run:
an OVHcloud instance of the size every guest round names,
Ubuntu 24.04,
kernel `6.8.0-136-generic`,
OpenZFS `2.4.4-1` (userspace and module,
which `zfs version` answered).
Its own name was `zb-1`,
and it was destroyed by that name at 2026-11-30T08:03:54-05:00,
after which the project's listing asked for this round's prefix answered `no VM begins this round's prefix`.

### Phase 11 before this round: `unmount=errno 2`, and a control that could not fail

The release's phase mounted the checkout and the clone in the guest's root mount namespace,
because a unit's task descends from process 1 and can never see a mount another namespace made,
and then asked its control unmount,
its unmount and its head destroy from the phase's own private namespace,
where neither path exists.
The arm therefore printed this on `main`'s tree,
and stopped there,
while every phase before it held:

```text
FORCEDACT phase=system-unit-task-ended manager=system unit=forced-act-system-holder control=refused end=exited-after-the-ask unit-after=gone unmount=errno 2 destroy=refused caller-job=alive ms=10120
thread 'removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_test_modules_of_the_forced_removals_arm::the_forced_act_guest_arms::the_forced_act_guest_arm_tests' (149838) panicked at src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_forced_act_guest_arms_tests.rs:890:5:
the host's unmount and the head destroy follow: FORCEDACT phase=system-unit-task-ended manager=system unit=forced-act-system-holder control=refused end=exited-after-the-ask unit-after=gone unmount=errno 2 destroy=refused caller-job=alive ms=10120
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 11731 filtered out; finished in 79.23s
```

The `refused` in that line is the control's own word for `ENOENT`,
which is the errno a private namespace's unmount of a path it does not hold answers,
and the destroy was refused because the root namespace still held the copy it had mounted.

### Phase 11 after this round: one namespace, and the errno in the line

The phase now runs in the namespace the guest's own system manager and its units stand in,
mounts there,
and asks its control unmount,
its unmount after the end and its head destroy there.
Its line names the namespace the copy is in and the one the unmount was asked in,
and the control names the errno the kernel answered.

```text
FORCEDACT phase=system-unit-task-ended copy-in=the-namespace-the-units-see unmount-asked-in=the-namespace-the-units-see manager=system unit=forced-act-system-holder hold=working-directory control=refused-errno-16 end=exited-after-the-ask unit-after=gone unmount=accepted destroy=gone caller-job=alive ms=10119
FORCEDACT phase=arm-finished phases=12 result=every-phase-held
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11731 filtered out; finished in 79.29s
```

`refused-errno-16` is `EBUSY`,
which is the refusal the phase is about:
the unit's task works in the mount and the unmount cannot take it while it does.
The arm's assertion now requires that word,
so `accepted` and every other errno are the phase's failure,
and an unrelated error reads as its own number and never as `refused`.
The count in that closing line is the arm's on the day of this run;
the arm states `13` since the stop's journal phase was added beside the unit's own
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_forced_act_guest_arms_tests.rs`,
where the count and the phase names are).

### The control shown red: the holder taken out

`AGENTS.md`'s `GFP` says a guard proves nothing until it is shown to fail.
The phase was therefore built once with the holder taken out of the control:
the unit's task worked in `/root` instead of the slot,
and the control answered `accepted`,
which is what a control that names no refusal must do:

```text
FORCEDACT phase=system-unit-task-ended copy-in=the-namespace-the-units-see unmount-asked-in=the-namespace-the-units-see manager=system unit=forced-act-system-holder hold=working-directory control=accepted end=exited-after-the-ask unit-after=gone unmount=errno 22 destroy=gone caller-job=alive ms=10127
thread '...the_forced_act_guest_arms::the_forced_act_guest_arm_tests' (168739) panicked at src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_forced_act_guest_arms_tests.rs:885:5:
the unmount is refused with `EBUSY` while that unit's task holds the copy, which is the refusal the phase is about and not another error: FORCEDACT phase=system-unit-task-ended ... control=accepted ...
```

`unmount=errno 22` in that line is the phase's own second unmount of a slot its control already took out,
which is the `EINVAL` the release's own `release-own-namespace-*` phases print for the same reason.

### The typed command against a held clone, three shapes

The forced removal's driver gained three arms
(`package/git-policy/cli.e2e/src/check_guest_removal_force_arms.rs`,
`7a`,
`7b` and `7c`),
each on its own pool,
each starting one child of the run and one bystander of the run,
and each typing the person's own words through the built wrapper with the handler's sweep beside it:

```sh
# package/git-policy/cli, in the guest
git worktree remove --force --force /root/removal-force-arm-13/checkout/.claude/worktrees/fix-flaky-test
```

The three lines the arms printed,
each before the arm judged any of it:

```text
REMOVAL-FORCE arm=13 holder-shape=working-directory holder-word=sleep holder-after=alive-when-read bystander-word=sleep bystander-after=alive-when-read exit=1 clone-after=stands mounted-at-the-slot-after=yes plan-after=0 act-line=none
REMOVAL-FORCE arm=14 holder-shape=open-file holder-word=sleep holder-after=alive-when-read bystander-word=sleep bystander-after=alive-when-read exit=1 clone-after=stands mounted-at-the-slot-after=yes plan-after=0 act-line=none
REMOVAL-FORCE arm=15 holder-shape=own-mount-namespace holder-word=sleep holder-after=ended-before-the-read bystander-word=sleep bystander-after=alive-when-read exit=0 clone-after=gone mounted-at-the-slot-after=no plan-after=0 act-line=two forces were given, so this removal ended the holder namespace mnt:[4026532361] holds it at /root/removal-force-arm-15/checkout/.claude/worktrees/fix-flaky-test (exited-after-the-ask)
```

What each row says,
with the command's own words after the lines:

- `7a`,
  a working directory in the clone.
  A `sleep` whose working directory is the slot;
  two forces were given and nothing was handed to the act.
  The command exited `1`.
  Its own words:
  ```text
  removal of `fix-flaky-test` cancelled itself: the clone's unmount was blocked by a holder in another session, so nothing was destroyed and every snapshot survives. The clone is mounted at its slot.
  The staging folder, its record and its claim are kept and reported (claim-folder: the claim folder /root/removal-force-arm-13/checkout/.git/monochromatic-git-policy-cli-worktree-copy/staging could not be held (No such file or directory (os error 2))).
  Ways forward: end that job and run the removal again, or run `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` to read the state and put the clone back.
  ```

  One sentence of that answer is left out here:
  it named the clone's dataset GUID,
  and a scan of a public branch refuses a digit run of that shape
  (`pants --no-pantsd run //package/mvm/cli:run -- scan-a-branch`,
  class `machine-identifier`).
  What it said is that the removal wrote a fresh `mount` request under a new nonce
  and that the handler answered it,
  and the worktree's own path stays in the quote as the command printed it.
  Ended by number and command word:
  nothing.
  Spared:
  the holder (`sleep`) and the run's own bystander (`sleep`).
  The pool's state after:
  the clone's dataset stands,
  mounted at the slot,
  no plan.
- `7b`,
  a file of the clone held open on a descriptor,
  with the holder's working directory in `/`.
  The same three facts,
  in the same words,
  with its own pool and its own numbers.
- `7c`,
  a child in a mount namespace of its own,
  whose copy of the slot's mount is the only one left once the removal takes this process's copy out.
  The record below is the arm's reading at the wrapper of `012c437ae4`,
  and the assertions that stood beside it,
  until 2026-12-01T08:49:55-05:00,
  required the command to exit `0`,
  the clone gone and the holder ended,
  which was true of that wrapper and is true of no release since `420f1a8050`.
  That record is kept as it was read.
  What the arm asserts now,
  and the reading this round took,
  is the section "What the arm asserts now:
  the weighing refuses a copy no task holds",
  below.
  The command exited `0`,
  destroyed the clone,
  and printed the act's own sentence naming the namespace and the mount point,
  then
  "the ZFS worktree clone at `fix-flaky-test` (dataset `removalforce15/step8/monochromatic-git-worktree-clone-datasets/fix-flaky-test`) is destroyed,
  with 0 of the snapshot(s) this removal recorded."
  Ended by number and command word:
  the holder,
  a `sleep` of 600 seconds,
  by the act's `SIGTERM`.
  Spared:
  the run's own bystander.
  The pool's state after:
  the clone's dataset gone,
  nothing mounted at the slot,
  no plan.
- `7d`,
  a shell whose own working directory is the clone,
  in a session of its own,
  which types the person's words from inside itself and stays alive holding the clone.
  This is the holder the owner's answer of 2026-12-02 is about,
  and no arm of this driver had typed it:
  the command refused by name with the line to run again and exited `1`,
  the clone stood mounted at its slot with no plan and no process ended,
  and the shell was alive when the arm read it.
  The arm then typed the same line from a shell outside the worktree,
  once the shell that held the clone had ended,
  and the removal finished.
  The page `the-typed-command-against-a-shell-standing-in-the-clone-and-the-holder-it-may-end.md`,
  beside this file,
  holds its reading and the command's own words.
- `7e`,
  a task of this account in a unit of its own,
  holding the clone through its working directory and standing outside the command's unit and control group.
  This is the order's other state:
  two forces ended it in place before the plan,
  the report named the ending of its process,
  and the removal finished.
  The same page holds its reading,
  and what the guest's own managers answered when this arm was built.
- `7f`,
  a slot nothing holds:
  the positive control of the two above,
  which pays the read and finishes in the command,
  with the bystander spared.
  The same page holds its reading.

The three arms ran 79 s together.
What they show is the wrapper of `012c437ae4` as it stands:
the two path shapes are not holders any production code lists,
so the unmount refuses and two forces reach nothing,
which is the read's sixteenth finding shown by a typed command;
and the namespace shape is a holder the scan can name,
whose one task the act ends by its number so the destroy finishes.
The third of those three facts is false of every release since `420f1a8050`,
as the section below records from a run of this round.

Note of 2026-12-02T05:56:22-05:00,
taken from the source and not from a run,
because this round ran no guest:
the first two rows above are readings of the wrapper `012c437ae4` and are kept as they were read,
and the tree this round's branch leaves changes what a person typing those lines meets.
The arm now reads the path holders of the command's own mount namespace before it asks for the clone's unmount,
and ends the ones force may end there
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holders_the_arm_ends_before_the_plan.rs`),
so arm `7a`'s holder is the process that is asked out before the plan rather than a process two forces never list.
A holder of that namespace that this command may not end,
which is the command's own process,
the shell it was started from,
a process above it,
or a job of the unit that asked,
is refused by name with the line to run again and exits 1
(`package/git-policy/cli/README.md`,
the paragraph on a two-force removal).
The two rows' `act-line=none` and `exit=1` are therefore not what a run of the arm's own wrapper prints for them,
and the arms need re-taking in a guest of a later round.
That re-taking is a page of its own beside this file,
`the-typed-command-against-a-shell-standing-in-the-clone-and-the-holder-it-may-end.md`,
which reads the three rows again in a guest of this round's own,
and adds three arms to this driver.

### What the arm asserts now: the weighing refuses a copy no task holds

The third arm was measured again on 2026-12-01,
in a guest of that round's own,
with two builds of the same machine.
The first build is the tree before the arm's change,
which is this branch's parent;
the second is the arm's own commit `851ecbe851`.
Both were run with the same words:

```sh
# package/git-policy/cli
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.removal-force -- build --name <guest> --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.removal-force -- arm --arms 7a,7b,7c --name <guest> --log-dir <dir>
```

At the tree before the change the arm failed,
and its own reading is the same line the run then made:

```text
REMOVAL-FORCE arm=15 holder-shape=own-mount-namespace holder-word=sleep holder-after=alive-when-read bystander-word=sleep bystander-after=alive-when-read exit=1 clone-after=stands mounted-at-the-slot-after=no plan-after=1 act-line=none
```

The run's own lines about that arm,
whole:

```text
thread 'zfs_removal_force_guest_holders::zfs_removal_force_guest_a_holders_namespaces_arm' (147714) panicked at src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_removal_force_guest_holders_tests.rs:660:5:
the act ended the one task of the namespace that held the copy, so the clone's destroy could finish: REMOVAL-FORCE arm=15 ...
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1452 filtered out; finished in 1.79s
```

At the arm's own commit the same three arms passed,
and the third printed the same reading:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1453 filtered out; finished in 1.87s
        PASS [   1.876s] (1/3) monochromatic-git-policy-cli::native_binary zfs_removal_force_guest_holders::zfs_removal_force_guest_a_holders_namespaces_arm
```

What the reading says,
with the command's own words after it:

- the holder was not ended.
  `holder-after=alive-when-read`,
  and the run's own bystander stands too:
  the act ended nothing.
- the command exited `1`,
  the status a removal that changed nothing ends in,
  and its words are the weighing's refusal and not the act's ending sentence or the report:
  ```text
  two forces were given, and this removal could not name the processes that hold the clone in mount namespace mnt:[4026532363]: the clone stands at /root/removal-force-arm-15/checkout/.claude/worktrees/fix-flaky-test and no task of that namespace is shown to hold it, so ending nothing is the whole of what this act may do there, and this build has no route that unmounts inside a namespace. Nothing was ended and nothing else was changed
  ```
- the clone's dataset stands.
  `clone-after=stands`.
- nothing is mounted at the slot.
  `mounted-at-the-slot-after=no`:
  this removal unmounted its own copy before it weighed the holders,
  which is the order the entry runs in.
- the plan the entry wrote stands.
  `plan-after=1`.
- `act-line=none`,
  because the act ended no process.
  The arm's search for that line reads the clause the sentence is built with
  ("so this removal ended process"),
  where it read a phrasing the sentence has not used since the act's lines were rewritten;
  a control beside the arms holds the search to that sentence and to a refusal's not being one,
  because no run of these arms has printed an ending since the sentence changed.

What a person meets at this shape is therefore:
two forces cannot free a copy that only another mount namespace holds and that no task of it holds through a path,
and the removal says so and changes nothing.
The refusal it prints says nothing was changed,
although this removal unmounted the clone at the slot;
that sentence is round B4's subject and not this round's.

The steps' own moments,
each read from the modification time of the log that step wrote
(`stat --format=%y`):

- `create` wrote its log at 2026-12-01T08:09:38-05:00;
- `prepare` finished at 08:24:27;
- the first `build` finished at 08:44:15,
  which is 15 m 55 s of `cargo build` for the whole crate on that guest;
- the red `arm` finished at 08:45:44;
- the second `build` finished at 08:59:34,
  which is the crate's own test target rebuilt after one changed file;
- the green `arm` finished at 09:00:58,
  and its three tests took 1.87 s,
  2.87 s and 2.95 s of the run itself.

### What these runs do not show

- The unprivileged account.
  Every arm here ran as `root` in the guest,
  as every arm of this driver does,
  so what an unprivileged caller's scan reaches,
  and the receipt folder an unprivileged child cannot write,
  are the read's findings and not this run's.
- A detach.
  The holders of these three shapes are none of the command's own session leader or ancestors,
  so nothing was handed on to a child of the command's own session,
  and no run of these arms shows what such a child makes.
- The read's first two findings.
  Nothing here mends them,
  and the two path shapes are the state which shows the second:
  the act is never reached,
  so no process is chosen at all.
  The namespace shape is the state which shows what the act does when it is reached and reads no holder:
  it ends nothing and refuses,
  so a copy nothing holds through a path cannot be freed by two forces in this release.

### The commands

```sh
# package/git-policy/cli: one guest, prepared once
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.forced-act -- create --name zb-1 --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.forced-act -- prepare --name zb-1 --log-dir <dir>
# main's tree at 012c437ae4: the phase's red
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.forced-act -- run --name zb-1 --log-dir <dir-a>
# this branch: the phase's green
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.forced-act -- run --name zb-1 --log-dir <dir-b>
# this branch with the holder taken out of the control: the phase's red
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.forced-act -- run --name zb-1 --log-dir <dir-d>
# the typed command's three arms, behind one build of the other test target
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.removal-force -- build --name zb-1 --log-dir <dir-c>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.removal-force -- arm --arms 7a,7b,7c --name zb-1 --log-dir <dir-c>
# and the machine away by its name
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd run //package/git-policy/cli:e2e.forced-act -- destroy --name zb-1 --log-dir <dir>
```

The steps' own wall times,
each from the run's log folder:

- `create` and `prepare`:
  2026-11-30T05:41:06-05:00 to 2026-11-30T05:55:24-05:00,
  which is 858 s;
- `main`'s `run`:
  05:56:34 to 06:24:23,
  which is 1069 s,
  most of it the crate's test build;
- this branch's `run`:
  06:29:34 to 06:49:10,
  which is 1176 s,
  79.29 s of it the test itself;
- the other target's `build`:
  06:56:23 to 07:14:45,
  which is 1102 s,
  and the guest's own line said 16m 54s;
- its three arms:
  07:28:18 to 07:29:37,
  which is 79 s;
- the planted `run`:
  07:35:46 to 07:55:25,
  which is 1179 s;
- `destroy`:
  08:03:36 to 08:03:54.
