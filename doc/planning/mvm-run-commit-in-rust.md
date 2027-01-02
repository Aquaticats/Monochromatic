# Moving run-commit to Rust in pieces

Status:
unapproved and non-final.
**Written by Claude** on 2027-01-01T17:42:18-05:00.
Per revision the owner gave no acceptance,
rejection or edits:
the brief of this run states the requirements.
What is done:
the path of one command is traced from parsed words to exit status,
one plain run is measured under the stand-in of the tests,
the imports that bring the rest of the 48,353-line closure in are named,
the Rust folder shape is proposed,
and the pieces are sized with a progress measure.
What is checked:
the source lines of `main` at `fd195d13c97`,
one plain stand-in run under `strace`,
a graph of value imports and dynamic imports,
and a read-only scan of agent logs under
`/home/user/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests-run-folders`.
What is open:
no product code is written,
no comparison test of a future piece is run,
no real Beam machine is rented for this page,
and every suggested drop is the owner's decision.

## What the path of one plain call does today

This is `mvm --backend beam run-commit --name x -- 'cargo test'`.
The line numbers are those of `main` at `fd195d13c97`.

### Dispatch before the run

- `package/mvm/cli/src/cli.ts:54` reads `rawArgs` after the script name.
- `package/mvm/cli/src/cli.ts:63` answers a hidden worker word.
- `package/mvm/cli/src/cli.ts:84` strips global flags before `--`.
- `package/mvm/cli/src/cli.ts:97` parses the command line and refuses a wrong one.
- `package/mvm/cli/src/cli.ts:129` runs `dispatch`;
  `:131` keeps mvm log lines off standard output for `runCommit`.
- `package/mvm/cli/src/cli.ts:165` resolves the backend kind,
  `:191` loads stored credentials and the backend,
  `:192` sweeps machines of ended runs.
- `package/mvm/cli/src/cli.ts:348` loads `run-commit-command.ts` and calls it at `:349`.
- `package/mvm/cli/src/run-commit-command.ts:65` refuses `--image`,
  `:73` refuses a backend without `runCommit`,
  `:78` refuses `--again-when-taken-away` where machines are never taken away.
- `package/mvm/cli/src/run-commit-command.ts:85` calls `backend.runCommit`.
- `package/mvm/cli/src/run-commit-command.ts:107` sets the exit status;
  `:109` sets `MACHINE_MAY_STILL_STAND_EXIT_STATUS` when the machine is not confirmed gone.
- `package/mvm/cli/src/backend/beam/index.ts:110` maps `runCommit` to `beamRunCommit`.
- `package/mvm/cli/src/backend/beam/run-commit.ts:115` refuses an unmet need,
  `:119` refuses `--disk-gib`,
  `:126` calls `runCommitWithPorts`.
- `package/mvm/cli/src/backend/run-commit/run-commit-core.ts:77` is the shared core;
  `:89` sends mvm logs to standard error,
  `:102` builds the plan,
  `:111` holds the template locks,
  `:120` names the job and reads a recorded size,
  `:167` builds provider attempts,
  `:248` chooses one attempt,
  `:296` and `:297` print the offer and provider lines,
  `:332` runs the chosen port,
  `:353` and `:359` retry after a machine is taken away.

### What is read and decided before a provider is asked

- `package/mvm/cli/src/backend/run-commit/run-commit-plan.ts:234` reads `--pull` targets and refuses a folder.
- `run-commit-plan.ts:241` reads the commit source through `commitSourceOf`.
  - `package/mvm/cli/src/backend/run-commit/commit-source.ts:171` runs `git status --porcelain`.
  - `:186` asks `git ls-files --others` about a stale untracked folder.
  - `:201` and `:209` run `git rev-parse` for the commit.
  - `:229` runs `git symbolic-ref --short HEAD`.
  - `:246` reads the remote name,
    `:255` its URL,
    `:262` strips userinfo,
    query and fragment,
    `:268` asks `git ls-remote`,
    `:277` proves the commit can be fetched into an empty bare repository,
    `:294` refuses an unpushed commit and names the push command.
- `run-commit-plan.ts:248` folds the worktree or `--prefix` words,
  `:261` digests the canonical worktree path,
  `:265` derives the template name,
  `:279` reads yesterday's legacy name,
  `:287` derives the machine name.
  Names come from `run-commit-name-words.ts` and `place-name-limits.ts`;
  the worktree path is `git rev-parse --show-toplevel` plus `realpath`,
  and the suffix is random bytes.
- `run-commit-plan.ts:296` reads what the command needs through `runCommitNeedsOf`:
  it walks up for `chromapm.lock.json`,
  reads named package `Cargo.toml`,
  `package.json` and `BUILD`,
  adds `--needs` values,
  and keeps the reason for each need.
  `:302` prints the machine-carries sentence.
  `:327` reads toolchain pins;
  `:328` builds the preparation script from the dev-tools recipe,
  Android and workspace lines.
- `run-commit-plan.ts:344` builds the one-script guest script,
  `:352` the command-phase script,
  `:364` the setup-phase script.
- `package/mvm/cli/src/backend/run-commit/run-commit-phase-scripts.ts:180` builds setup:
  `set -eu`,
  an early writeback switch,
  an `flock` lock beside the checkout,
  a clean Git environment at `:128`,
  checkout of the pushed commit at `:277` to `:299`,
  removal of ignored files outside tool folders at `:295`,
  `cd` into the checkout,
  metric marks,
  toolchain preparation,
  normal-user setup and exported setup values.
- `run-commit-phase-scripts.ts:356` builds the command phase:
  the same environment,
  setup exports,
  `cd`,
  a status file at `:415`,
  the caller's line in a subshell at `:418` to `:425`,
  the status write at `:428`,
  an optional `sync` at `:436`,
  and the status exit at `:444`.
- `package/mvm/cli/src/backend/run-commit/claim-phase-scripts.ts:75` gives setup and command random claim paths.

### What is written on this computer before the machine is made

- `package/mvm/cli/src/backend/run-commit/run-commit-lock.ts:236` holds one lock under the mvm data folder.
  It is an atomic symbolic link at `:278` whose target at `:274` names process id,
  start id,
  token and namespace.
- `package/mvm/cli/src/backend/run-commit/run-commit-locks.ts:125` replaces the held names when the chosen provider's template name is known;
  `:191` seeds the run with the plan template name and legacy name.
- `package/mvm/cli/src/backend/run-owned-machines.ts:90` wraps the Beam port with a run-owned provider record;
  `:117` writes the `creating` record before create,
  `:134` replaces it with the ready record,
  and `:139` removes it when create fails.
- `package/mvm/cli/src/backend/run-commit/run-commit-recorded-size.ts:60` names the job and reads a recorded size,
  printing the default-size line when no record matches.

### What Beam is asked

- `package/mvm/cli/src/backend/run-commit/run-commit-choose-attempt.ts:64` holds the template lock names and lists templates;
  `package/mvm/cli/src/backend/beam/run-commit-port.ts:111` calls `listBeamTemplates`,
  which runs `beam vm template list` through `package/mvm/cli/src/backend/beam/run-commit-template.ts:95`.
- `run-commit-choose-attempt.ts:218` validates the template and machine names,
  `:227` logs `making <full name> ...`,
  `:239` creates the machine and retries a taken name up to four tries at `:30`,
  `:282` moves to the next offer on a recoverable refusal,
  `:295` loads the no-machine classification only on a refusal.
- `package/mvm/cli/src/backend/beam/run-commit-port.ts:70` calls `beamCreate`.
  `package/mvm/cli/src/backend/beam/create.ts:197` validates the request,
  reads the fault size and the Beam price list,
  and refuses a named size or location.
  `:218` chooses a stored dev-tools template and may start a bake beside the create.
  `:237` watches SIGINT and SIGTERM during the create.
  `:238` tries spot,
  shared and performance unless a tier is pinned.
  `:257` runs `beam new` with the full `mvm-<name>` and a five-minute bound at `:97`.
  `:276` reads the created answer,
  `:293` falls back from a refused stored template,
  `:306` waits on an account quota refusal,
  `:327`,
  `:347` and `:387` remove a failed create's machine,
  `:438` and `:446` print the size line.
- `package/mvm/cli/src/backend/beam/run-commit-port.ts:86` saves the template through
  `package/mvm/cli/src/backend/beam/run-commit-template.ts:157`,
  which runs `beam vm template create` with a five-minute bound at `:181`;
  `:112` removes it with `beam vm template rm` at `:124`.

### What runs in the guest

- `package/mvm/cli/src/backend/beam/run-commit-port.ts:194` says the template is saved before the command and is a snapshot of a running machine.
- `package/mvm/cli/src/backend/run-commit/run-commit-core.ts:308` builds the command script and `:316` the setup script for the chosen port.
- `package/mvm/cli/src/backend/run-commit/run-commit-guest-phases.ts:124` streams the setup phase;
  setup checks out the commit,
  prepares the toolchain and writes the status marker.
- `run-commit-guest-phases.ts:176` streams the command phase;
  the command script writes its status file and exits with the command's status.
- `package/mvm/cli/src/backend/beam/stream-beam-command.ts:131` creates the start watch and `:143` starts it.
- `package/mvm/cli/src/backend/beam/beam-command-sending.ts:257` spawns
  `beam --no-input vm exec --cwd /root <full name> -- sh -c <wrapped script>`.
  `package/mvm/cli/src/backend/beam/beam-client-end.ts` wraps the script to print an end marker on standard error.
  `beam-command-sending.ts:300` kills a sending after one hour at `:39`;
  `:310` kills it on abort.
  `:319` forwards standard output and `:326` forwards standard error through `beam-stream-stderr.ts`.
- `package/mvm/cli/src/backend/beam/beam-command-start-watch.ts:49` waits 20 seconds for output or a claim,
  then asks the machine at `:418` whether the claim exists.
  `:60` allows two sendings;
  `:438` to `:446` refuses when the claim is still absent after both.
  `package/mvm/cli/src/backend/beam/beam-machine-question.ts` runs these short questions through `beam vm exec --json`.
- When the command phase ends,
  `run-commit-guest-phases.ts:199` removes an old template and saves the new one;
  a lost connection or an interrupt skips the save and discards an early template at `:186` to `:195`.

### What is printed, written and returned after the command

- `package/mvm/cli/src/backend/run-commit/run-commit-on-chosen-port.ts:194` runs the chosen port's phases.
- `run-commit-on-chosen-port.ts:226` reads what the command left while the machine still stands:
  named `--pull` files come back through `beamPull` and are written under the caller's working folder
  at `package/mvm/cli/src/backend/run-commit/run-commit-results.ts:253`;
  guest metrics are pulled by `package/mvm/cli/src/backend/run-commit/run-commit-report.ts:117`.
  A failed pull prints one line and changes a successful status to 1 at `read-what-the-command-left.ts:100` to `:130`.
- `run-commit-on-chosen-port.ts:125` destroys the machine once:
  `port.destroyMachine` at `:128` calls `beamDestroy` with `allowAbsent` at `beam/run-commit-port.ts:93`.
  Beam destroy lists machines,
  runs `beam vm rm mvm-<name>`,
  waits until two listing reads show it gone,
  removes the host machine folder and lets the run-owned record wrapper remove the record.
- `run-commit-on-chosen-port.ts:141` writes the spot-machine end line;
  `:283` prints and saves the run report,
  whose store is `package/mvm/cli/src/backend/run-report/run-report.ts:314`.
  The spot log is `package/mvm/cli/src/backend/run-report/spot-machine-log.ts:433`.
- A destroy failure prints `cleanup failed for <name>: ...` and the may-still-stand sentence
  at `run-commit-on-chosen-port.ts:135` to `:137`;
  `run-commit-command.ts:109` then ends with the may-still-stand status.
- Standard output is the command's own output.
  mvm progress lines go to standard error through the logger,
  forced there by `run-commit-core.ts:89` and `cli.ts:131`.

### Ctrl-C, a killed program, a lost connection, and who ends the machine

- `package/mvm/cli/src/backend/run-commit/run-commit-on-chosen-port.ts:160` listens for SIGINT,
  SIGTERM and SIGHUP through `package/mvm/cli/src/backend/run-commit/keep-cleaning-up-through-signals.ts:21`.
  On the first signal it logs the signal,
  sets interrupted,
  calls `abort.abort()` at `:164`,
  waits for one destroy at `:166`,
  then re-sends the signal to its own process at `:168`.
  Later signals only print that removal continues at `:174`.
  A gone standard-output reader (`EPIPE` or `EIO`) is ignored at `keep-cleaning-up-through-signals.ts:31`.
- A command that exits nonzero or is killed by a signal still writes its status in the guest;
  mvm returns that status,
  saves the template when the connection stayed and the run was not interrupted,
  pulls named results,
  and destroys the machine.
- A connection that ends with Beam's gone words is checked once against Beam's listing
  at `package/mvm/cli/src/backend/beam/stream-beam-command.ts:161` to `:170`.
  A listing failure or a machine still `running` or `starting` ends with the connection-lost status and sentence
  (`package/mvm/cli/src/backend/beam/machine-after-client-gone.ts);
  an absent or stopped machine ends with status 121 and the gone sentence.
  The run then skips template save and pulls, prints the gone sentence at `run-commit-on-chosen-port.ts:251`,
  and still calls its one teardown at `:282`.
- An mvm killed with SIGKILL cannot run its handler.
  Its local lock link stays and a later caller treats the owner as dead
  (`package/mvm/cli/src/backend/run-commit/run-commit-lock.ts:325` to `:372`).
  Its run-owned record stays and a later command of the same provider sweeps a dead owner's machine
  (`package/mvm/cli/src/backend/run-owned-machines.ts:209`).
  Until then only the provider's own end can end that machine.
- On the normal path,
  a signal,
  or a lost connection,
  mvm ends the machine through Beam destroy.
  When the provider itself took a spot machine back,
  the provider ended it and mvm only observes it.

### What `auto` adds before that path

- `package/mvm/cli/src/backend/asks-each-place-in-turn/index.ts:128` calls `runCommitOverChain`.
- `package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-chain.ts:371` validates virtual-machine needs
  and `:375` selects a container or a virtual machine.
- `run-commit-chain.ts:203` asks whether this workstation is admitted by its toolchain and load probe;
  `:225` orders this workstation first,
  last or never.
  `:273` excludes places too old for the build tools;
  `:287` gathers cloud offers by price before the first create.
  `:174` wraps each provider port with its provider record;
  `:433` calls `attemptWithRoom`.
- `package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-provider-with-room.ts` asks every offer with zero quota wait,
  retries the cloud offers after a wait when quotas are full,
  waits up to `--quota-wait-seconds` and can tell the owner all places are full.
- `package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-chain.ts:445` adds recorded-size reading for virtual machines.

## One plain run measured with the test stand-in

This is a stand-in measurement,
not a real Beam machine.
The command ran through the built `package/mvm/cli/dist/final/node/cli.mjs`
with `--backend beam run-commit --name x -- 'cargo test'`,
the test fixture checkout and pushed commit,
and the Beam stand-in named by `MVM_BEAM_COMMAND`.
The trace was `strace --follow-forks --trace=execve,openat,connect`.
The host was loaded during the run.

- Empty Node took 20,
  21 and 34 ms.
- `node cli.mjs --help` took 470 and 712 ms.
- `node cli.mjs --backend beam run-commit --help` took 1,458 and 1,461 ms.
- Across plain runs,
  the first `git` child appeared 4.1 to 7.9 seconds after Node started.
- The traced run had 2,370 `openat` calls,
  0 `connect` calls and 38 `execve` calls.
  Its first `git` child appeared at 7,867 ms and the command-phase `beam vm exec` at 10,628 ms.
  The timeline was:
  7,867 ms first `git status`,
  8,003 ms first `beam vm template list`,
  8,707 ms second template list,
  9,313 ms `beam vm new`,
  10,017 ms setup-phase `beam vm exec`,
  10,628 ms command-phase `beam vm exec`,
  11,114 ms template create,
  11,677 ms metrics status exec,
  12,129 ms listing,
  14,331 ms `beam vm rm`,
  14,718 ms and 15,119 ms gone listings.
- Of the 10,628 ms before the command phase starts:
  7,867 ms is mvm's own process before its first external child,
  0.14 seconds is the Git preflight,
  and 2.63 seconds is the stand-in Beam child processes.
  Of mvm's own 7,867 ms,
  pure Node startup is 20 to 34 ms;
  the rest is Node loading and executing mvm's module graph,
  measured indirectly by the 0.47 to 0.71 second `--help` and 1.46 second `run-commit --help` lower bounds.
- What Rust can win from this run is therefore the mvm process time before external work,
  at most about 7.9 seconds of 10.6 seconds before command start on this loaded host,
  and not the Git child time or the stand-in Beam child time.
  Node startup alone is under 1% of that time;
  loading the TypeScript module graph is the large part.

## What Beam's plain run-commit needs of 48,353 lines

The graph script on `main` at `fd195d13c97` reports:

- `package/mvm/cli/src/backend/beam/run-commit.ts` pulls in 397 files with 48,353 code lines.
- By folder:
  `backend/gcloud` 17,227,
  top-level 6,272,
  `backend/run-commit` 5,668,
  `backend` 5,072,
  `backend/beam` 4,905,
  `backend/run-report` 2,730,
  `backend/beam-container` 1,473,
  `backend/ovh` 1,260,
  `backend/podman` 1,018.
- The 56 files under `backend/run-commit` hold 5,849 code lines;
  38 of them hold 3,464 lines that touch no file,
  no program,
  no clock and no process.
- In the traced plain run,
  the main Node process opened 243 TypeScript source files with 27,109 code lines.
  206 of those files (23,786 lines) are inside the closure;
  37 files (3,323 lines) are CLI,
  parser and dispatch files outside it.
- 191 files (24,567 lines) of the closure were never opened.
  None of them is under `backend/gcloud`,
  `backend/aws`,
  `backend/beam-container`,
  `backend/ovh`,
  `backend/hetzner`,
  `backend/podman`,
  `backend/container-routes` or `backend/libvirt`.
  The only unopened run-commit file is `backend/run-commit/no-machine-refusal.ts` (35 lines).

After removing the files that serve sibling commands or the compiled-program build chain,
the pieces below cover 184 files and 20,782 code lines of the plain run's need.
The 13 crossed import edges that bring the 24,567 unopened lines in are:

- `package/mvm/cli/src/backend/create-timeout.ts:20` to `backend/aws/config.ts`,
  `:26` to `backend/beam-container/sandbox-on-a-tier.ts`,
  `:29`,
  `:32`,
  `:38`,
  `:43` and `:52` to `backend/gcloud/create-limits.ts`,
  `:35` to `backend/hetzner/api.ts`,
  `:46` to `backend/ovh/instance-waits.ts`,
  `:49` to `backend/podman/create.ts`.
  These dynamic imports run only when a sweep reads a record of that provider
  (`package/mvm/cli/src/backend/run-owned-machines.ts:480`).
- `package/mvm/cli/src/backend/run-commit/run-commit-choose-attempt.ts:295` loads
  `backend/run-commit/no-machine-refusal.ts` on a create refusal.
  That file imports `backend/aws/refusal-kinds.ts:9`,
  `backend/beam/failure.ts:10`,
  `backend/gcloud/run-commit-failure.ts:11`,
  `backend/local-capacity-failure.ts:12` and `backend/route-failure.ts:13`.
- `package/mvm/cli/src/backend/run-owned-machines.ts:467` loads
  `backend/libvirt/run-commit-template-use.ts` only for a libvirt record.
- `package/mvm/cli/src/dev-tools-compiled-program-build.ts:387` loads
  `dev-tools-compiled-program-build-providers.ts` only when a compiled dev-tools program is built.
  That file imports `backend/beam-container/cachyos-plain-image.ts:14`,
  `backend/beam-container/create.ts:15`,
  `backend/beam-container/exec.ts:19`,
  `backend/beam-container/lifecycle.ts:20`,
  `backend/gcloud/create.ts:21`,
  `backend/gcloud/destroy-and-list.ts:22`,
  `backend/gcloud/scp.ts:26` and `backend/gcloud/ssh.ts:27`.
  The path into it runs from `package/mvm/cli/src/backend/run-commit/run-commit-toolchain.ts:19`
  to `dev-tools-recipe.ts:18`,
  to `dev-tools-compiled-programs.ts:25`,
  to `dev-tools-compiled-program-build.ts:387`.
  `backend/gcloud/create.ts:21` imports `backend/price-lists/gcloud-price-list.ts`,
  whose `:33` imports `backend/gcloud-command-runner.ts`.
  This one dynamic edge brings in most of the 17,227 Google lines and the 1,473 Beam container lines.
- The rest of the 24,567 lines come with those targets.

## Shape in Rust: folders in layers

Since 2027-01-01 the layers that only calculate stand in a crate of their own,
`package/mvm/run-commit-rust`,
which depends on nothing that knows a provider,
so the compiler refuses what would mix one in.
Its folders are the layers named here:
`names_of_a_run`,
`what_a_command_needs`,
`tool_releases_from_the_lock` and `lines_that_install_the_dev_tools`,
`scripts_that_run_in_the_machine`,
`sentences_and_exit_statuses`,
`the_pushed_commit`,
and `what_a_run_used_and_cost`.
Files,
programs,
the clock and the providers stay in `package/mvm/cli-rust`,
which hands their answers in.

Each folder uses only folders below it.
No folder uses a folder that uses it.
No provider folder is imported by another provider folder or by shared code;
only the composition root imports provider adapters.

- Layer 0,
  base primitives and existing helpers:
  `running_a_program_with_deadline.rs`,
  the `running_a_program_with_streamed_output/` tree,
  `streaming_a_programs_output.rs`,
  `running_git_with_a_deadline.rs`,
  `shell_line_from_exec_words.rs`,
  `os_random_bytes.rs`,
  and a small folder for file and JSON reads used by run-commit.
  This layer imports no run-commit folder.
- Layer 1,
  `run_commit_name/`:
  words,
  branch and folder words,
  name thinning,
  worktree digest,
  template and machine names,
  provider name limits.
  It is pure and uses layer 0 only.
- Layer 2,
  `run_commit_need/`:
  command needs,
  `--needs` values,
  need reasons,
  machine-carries line,
  toolchain lock and pins,
  recipe pins and the recipe script builder.
  It reads files and uses layers 0 and 1 only.
- Layer 3,
  `run_commit_script/`:
  setup script,
  command script,
  one-script form,
  fetch retry lines,
  ignored-file removal,
  normal user lines,
  setup exports,
  status file,
  start claims,
  two-phase metrics and guest metrics shell.
  It is mostly pure string assembly and uses layers 0 to 2 only.
- Layer 4,
  `run_commit_record/`:
  local lock link and holder,
  provider records and run-owned record wrapper,
  run records,
  run reports,
  recorded size,
  named results and spot-machine log.
  It uses layers 0 to 3 only.
- Layer 5,
  `beam_requests/`:
  Beam command configuration,
  command runner and masking,
  price list file,
  template list and save,
  machine list and destroy wait,
  machine create and its quota wait,
  streaming exec and machine questions,
  file pull.
  It is one provider's requests and uses layers 0 to 4 only.
- Layer 6,
  `run_commit/`:
  the port trait,
  plan,
  attempt chooser,
  preflight glue,
  guest phases,
  stream wrapper,
  signal handling,
  teardown and outcome.
  It uses layers 0 to 4 only and never imports `beam_requests/`.
- Layer 7,
  `beam_run_commit/`:
  the Beam adapter implementing the port from `run_commit/` with `beam_requests/`.
  It uses layers 5 and 6 and is imported only by the composition root.
- Layer 8,
  composition root and command wiring:
  `commands_making_and_running.rs`,
  `which_backend_answers_a_command.rs` and the future auto composition.
  It is the only place that names provider adapters;
  autos and other providers are wired here and never import one another.

Existing Rust files already needed by run-commit count as done base lines:

- Layer 0:
  `running_a_program_with_deadline.rs` (157),
  `running_a_program_with_streamed_output.rs` (56),
  its folder files (149,
  142,
  218),
  `streaming_a_programs_output.rs` (161),
  `running_git_with_a_deadline.rs` (189),
  `shell_line_from_exec_words.rs` (13),
  `os_random_bytes.rs` (15).
- Layer 5:
  `beam_text_masking.rs` (181),
  `beam_streamed_stderr.rs` (179),
  `beam_exec_answer.rs` (300),
  `beam_list_reading.rs` (226),
  `beam_list_command.rs` (77),
  `beam_destroy_answer.rs` (188),
  `beam_destroy_waiting.rs` (101),
  `price_list_file.rs` (44).
- Layer 4:
  `spot_machine_log.rs` (121),
  `reading_provider_records.rs` (265),
  `provider_record_removal.rs` (64).

## Pieces, each at most an hour

All paths in a piece's file list are relative to `package/mvm/cli/src/`.
Each piece replaces those files listed with its total code lines,
has one result sentence,
compares itself with today's program,
and must not change the listed behavior.
Every new Rust test is shown red without its code.

### Pure and local pieces first

1. Names (635 lines):
   files `backend/run-commit/run-commit-name-words.ts`,
   `run-commit-name-thinning.ts`,
   `run-commit-machine-name.ts`,
   `place-name-limits.ts`,
   `backend/machine-name-rules.ts`.
   Result:
   the same folded words,
   template and machine names,
   legacy name,
   suffixes and limits.
   Tests:
   same inputs as today's TS functions and the name cases in `run-commit.unit.test.ts`;
   random suffixes keep shape and letter/digit rules.
   Must not change:
   worktree path and branch source,
   prefix refusal,
   provider limits,
   legacy lookup.
2. Needs (662 lines):
   files `backend/run-commit/run-commit-work-needs.ts`,
   `run-commit-package-needs.ts`,
   `run-commit-added-needs.ts`,
   `run-commit-need-reasons.ts`,
   `what-a-run-commit-machine-carries.ts`,
   `path-exists.ts`.
   Result:
   the same need flags,
   reasons and machine-carries line for the same words,
   packages and `--needs`.
   Tests:
   cases from `run-commit.unit.test.ts` and `run-commit-tools-left-out.unit.test.ts`
   for words,
   package folders,
   missing lock and `--needs` refusal.
   Must not change:
   lock search,
   tool and marker lists,
   reason order,
   refusal sentence.
3a.
   Toolchain lock and pins (448 lines):
   files `backend/run-commit/toolchain-lock-read.ts`,
   `toolchain-pins.ts`,
   `toolchain-lock-on-main.ts`.
   Result:
   the same releases,
   digests and missing-release refusal from `chromapm.lock.json`.
   Tests:
   lock fixtures for Ubuntu,
   CachyOS,
   x64 and arm64 pins.
   Must not change:
   accepted lock shape,
   release names,
   digest inputs,
   refusal words.
3b.
   Recipe pins (787 lines):
   files `dev-tools-recipe-pins.ts`,
   `dev-tools-recipe-systems.ts`,
   `dev-tools-recipe-paths.ts`,
   `dev-tools-recipe-packages.ts`,
   `dev-tools-recipe-compiled-lines.ts`,
   `dev-tools-recipe-cargo-shadow.ts`,
   `shell-history-locations.ts`,
   `pacman-hooks-in-a-container.ts`,
   `pacman-keyring.ts`,
   `dev-tools-compiled-program-key.ts`.
   Result:
   the same package lists,
   release pins,
   paths and constants for the recipe.
   Tests:
   compare generated constants and package lines with today's values.
   Must not change:
   package names,
   paths,
   release addresses and digest data.
3c.
   Recipe script (1,172 lines):
   files `backend/run-commit/run-commit-toolchain.ts`,
   `run-commit-android-toolchain.ts`,
   `run-commit-gradle-mirror.ts`,
   `dev-tools-recipe.ts`,
   `dev-tools-recipe-shell-lines.ts`,
   `dev-tools-recipe-guest-lines.ts`,
   `dev-tools-recipe-component-lines.ts`,
   `dev-tools-recipe-tool-lines.ts`,
   `dev-tools-recipe-lock-component-lines.ts`.
   Result:
   the same preparation shell lines for plain,
   Android and workspace needs.
   Tests:
   compare the generated script with today's script for each need combination.
   Must not change:
   line order,
   heredoc delimiter,
   download rules,
   package commands,
   digest placeholder.
4. Guest scripts (1,354 lines):
   files `backend/run-commit/run-commit-phase-scripts.ts`,
   `commit-checkout.ts`,
   `commit-fetch-retry.ts`,
   `remove-ignored-files-no-tool-checks.ts`,
   `normal-user.ts`,
   `setup-exports-reach-the-command.ts`,
   `run-commit-command-status.ts`,
   `claim-phase-scripts.ts`,
   `command-start-claim.ts`,
   `backend/run-report/run-commit-two-phase-metrics.ts`,
   `guest-metrics-shell.ts`,
   `guest-metrics-memory-kill-count-shell.ts`,
   `guest-metrics.ts`,
   `exec-shell.ts`.
   Result:
   the same setup,
   command,
   claim and metrics shell scripts.
   Tests:
   compare full scripts with today's output for plain,
   normal-user,
   Android,
   fresh-tmp and quiet cases.
   Must not change:
   quoting,
   environment,
   lock,
   checkout,
   status write,
   claim rules,
   metrics lines.
5. Status words (269 lines):
   files `backend/run-commit/machine-gone.ts`,
   `connection-lost.ts`,
   `connection-gave-up.ts`,
   `command-was-lost.ts`,
   `command-not-started.ts`,
   `no-machine-error.ts`,
   `run-commit-refusal-message.ts`,
   `starting-again-after-a-machine-was-lost.ts`,
   `keep-cleaning-up-through-signals.ts`,
   `machine-may-still-stand.ts`.
   Result:
   the same status numbers,
   gone and connection sentences,
   loss retry rule and signal rule.
   Tests:
   table-free cases for every status branch and every sentence.
   Must not change:
   status 120,
   121,
   122,
   125,
   3,
   signal set and re-raise order.
6. Commit preflight (709 lines):
   files `backend/run-commit/commit-source.ts`,
   `commit-remote.ts`,
   `commit-git-query.ts`,
   `commit-published-at-remote.ts`,
   `folder-git-reads-run-in.ts`.
   Result:
   the same commit,
   anonymous URL,
   dirty and unpushed refusals and Git timeouts.
   Tests:
   compare with `run-commit-asks-the-remote-for-the-commit.unit.test.ts`
   and the preflight cases of `run-commit.unit.test.ts`.
   Must not change:
   query order,
   URL rewriting,
   refusal words,
   Git env and temp bare repo cleanup.

### Provider and records pieces after the pure pieces

7a.
Beam stored template and price (1,519 lines):
   files `backend/beam/stored-image-bake-start.ts`,
`stored-image-choice.ts`,
   `stored-image-fallback.ts`,
`stored-image-names.ts`,
`stored-image-refusal.ts`,
   `stored-image-store.ts`,
`backend/price-lists/beam-price-list.ts`,
`dated-price-copy.ts`,
   `price-list-types.ts`,
all six `backend/stored-cloud-images/*.ts` files in the piece list.
   Result:
the same stored-template choice,
bake start and Beam price read.
   Tests:
cases for fresh,
expired and missing templates and a missing price list.
   Must not change:
listing limits,
template age,
bake side start,
price fallback.
7a2.
Dev-tools image and bake start (1,062 lines):
   files `dev-tools-image.ts`,
`dev-tools-virtualization.ts`,
`registry.ts`,
   `cachyos-server-edition.ts`,
`plain-cachyos-image-name.ts`,
`cachyos-image-name.ts`,
   `ready-line.ts`,
`start-an-image-bake-in-its-own-unit.ts`,
`session-daemon-command.ts`,
   `priority-of-an-image-bake.ts`,
`user-cache-home.ts`,
`write-cache-file-into-place.ts`.
   Result:
the same image recipe digest and bake-unit start.
   Tests:
compare digest and started-unit words with today's program.
   Must not change:
recipe digest,
unit name and script,
cache write atomicity.
7b.
Beam create machine (1,607 lines):
   files `backend/beam/created-answer.ts`,
`create.ts`,
`create-setup.ts`,
   `create-stored-template.ts`,
`create-failure.ts`,
`create-failure-messages.ts`,
   `create-interruption.ts`,
`backend/beam/failure.ts`,
`backend/beam-failure.ts`,
   `beam-failure-answer.ts`,
`quota-wait.ts`,
`size.ts`,
`backend/beam-size.ts`,
`image-refusal.ts`.
   Result:
the same `beam new` tiers,
refusals,
quota wait,
failed-create removal,
signals and answer line.
   Tests:
stand-in Beam cases for each tier refusal,
name taken,
quota wait and SIGTERM.
   Must not change:
words,
deadlines,
retry order,
failed-create cleanup and printed lines.
7b2.
Shared create rules (1,024 lines):
   files `backend/which-providers-meet-a-need.ts`,
`disk-size-providers.ts`,
   `machine-kind.ts`,
`rental-kind.ts`,
`size-request.ts`,
`sizes-listing.ts`,
   `memory-for-a-rented-machine.ts`,
`quota-wait-report.ts`,
`credentials-from-the-store.ts`.
   Result:
the same need refusal,
floors,
rental choices and quota wait report.
   Tests:
compare each refusal and parsing rule with today's program.
   Must not change:
allowed values,
refusal sentences and floor math.
7c.
Beam list and destroy (1,326 lines):
   files `backend/beam/machine-presence.ts`,
`records.ts`,
`destroy-and-list.ts`,
   `cloud-machine-folder.ts`,
`run-commit-template.ts`,
`run-commit-port.ts`,
   `backend/beam/run-commit.ts`,
`incomplete-listing.ts`,
`vm-folder.ts`,
   `backend/refuse-run-name-reading.ts`.
   Result:
the same template list and save,
machine list,
destroy,
gone read and folder removal.
   Tests:
stand-in cases for list,
template save,
rm,
absent machine and unconfirmed destroy.
   Must not change:
Beam words,
timeouts,
two gone reads,
record removal and sentences.
7d.
Beam runner (1,068 lines):
   files `backend/beam-configuration.ts`,
`backend/beam-command-runner.ts`,
   `backend/command-output-excerpt.ts`,
`running-a-command-keeping-its-output.ts`,
   `spawn-errors.ts`,
`backend/types.ts`,
`backend/beam/config.ts`,
`runner.ts`,
   `libvirt-tools-configuration.ts`,
`libvirt-errors.ts`,
`ssh-connection-failed-status.ts`.
   Result:
the same Beam command words,
environment,
masking,
excerpts and spawn errors.
   Tests:
compare masked text,
command words and error sentences with today's program.
   Must not change:
masking classes,
output cut lengths,
command array shape.
8.
Beam stream (1,374 lines):
   files `backend/beam/stream-beam-command.ts`,
`beam-command-sending.ts`,
   `beam-command-start-watch.ts`,
`beam-command-change-wait.ts`,
`beam-command-timing.ts`,
   `beam-machine-question.ts`,
`beam-client-end.ts`,
`beam-exec-answer.ts`,
   `beam-stream-stderr.ts`,
`beam-pull.ts`,
`machine-after-client-gone.ts`.
   Result:
the same streaming exec,
end marker,
20-second start watch,
two sendings,
short question and gone handling.
   Tests:
stand-in cases for output,
marker,
too-large output,
claim absent,
no answer,
gone words and pull.
   Must not change:
end marker,
bounds,
claim token rule,
exit statuses and sentences.
9a.
Locks and records (1,796 lines):
   files `backend/run-commit/run-commit-lock.ts`,
`run-commit-locks.ts`,
   `backend/process-owner.ts`,
`iso-with-offset.ts`,
`run-owned-machines.ts`,
   `provider-record-construction.ts`,
`provider-record-io.ts`,
`provider-record-types.ts`,
   `provider-records.ts`,
`background-process.ts`,
`config.ts`,
   `backend/computer-mark.ts`,
`create-timeout.ts`,
`repository-root.ts`.
   Result:
the same lock links,
dead-owner takeover,
run-owned records and sweep timings.
   Tests:
live,
dead and foreign locks;
record write,
replace and remove;
sweep cases.
   Must not change:
lock target shape,
record fields,
atomic writes,
sweep rules.
9b.
Report (1,409 lines):
   files `backend/run-commit/run-commit-report.ts`,
`backend/run-report/command-spans.ts`,
   `memory-kill-counts.ts`,
`memory-kill-line.ts`,
`guest-processor-ticks.ts`,
`job.ts`,
   `run-record-store.ts`,
`run-report.ts`,
`run-summary-lines.ts`,
`run-usage.ts`,
   `measured-exec.ts`.
   Result:
the same guest metrics parse,
memory-kill line,
summary line and saved run record.
   Tests:
compare metrics fixtures,
summary lines and record JSON with today's program.
   Must not change:
record file name,
bounded history,
cost and size advice.
9c.
Results,
spot log and recorded size (1,194 lines):
   files `backend/run-commit/run-commit-recorded-size.ts`,
`run-commit-results.ts`,
   `read-what-the-command-left.ts`,
`backend/run-report/recorded-size-choice.ts`,
   `size-choice-from-run-records.ts`,
`size-choice-from-run-records-parts.ts`,
`spot-machine-log.ts`.
   Result:
the same recorded size choice,
pulled file write,
failure status and spot end line.
   Tests:
record-choice fixtures,
pull failures and spot log append and rotation.
   Must not change:
file names,
newest-record window,
rotation size,
failure status 1.
10.
The run (1,367 lines):
   files `backend/run-commit/run-commit-core.ts`,
`run-commit-plan.ts`,
   `run-commit-choose-attempt.ts`,
`run-commit-on-chosen-port.ts`,
   `run-commit-guest-phases.ts`,
`stream-guest-phase.ts`,
`port.ts`,
   `port-that-keeps-no-disk.ts`.
   Result:
the same preflight-to-exit flow with a provider port,
one teardown and the same retry.
   Tests:
the full case set of `run-commit.unit.test.ts` through the adapter and stand-in.
   Must not change:
phase order,
one teardown,
signal behavior,
answer lines and exit statuses.
11.
Whole plain form wiring:
   replaces `run-commit-command.ts` and the backend wiring in `cli.ts`.
   Result:
Rust answers the plain `--backend beam run-commit` form end to end and hands every other form to TS.
   Tests:
all existing `run-commit*.unit.test.ts` files green with `MVM_PROGRAM_UNDER_TEST` naming the built Rust program,
and a speed test against today's Node program.
   Must not change:
every option,
refusal,
line and hand-over for forms not yet moved.

Pieces that can be written at the same time:

- First parallel group:
  1,
  2,
  4,
  5 and 6 are independent pure or file-read pieces.
- Second parallel group:
  3a,
  3b,
  3c depend on pins and recipe constants but start beside the first group once 1 and 2 land.
- Beam group:
  7a,
  7a2,
  7b,
  7b2,
  7c,
  7d and 8 can run in parallel beside each other and beside the pure group,
  comparing with today's program directly;
  7b uses 7a and 7a2 interfaces,
  and 7c uses 7b2 types.
- Records group:
  9a starts independently;
  9b and 9c start after 9a's record types.
- Piece 10 waits for 1 to 9c;
  piece 11 waits for 10.

## What is simpler to drop than to move

These are suggestions;
the owner decides.
The scan read the agent logs read-only and counted 174 plain `run-commit` invocations:
136 named `--backend beam`,
38 named `--backend auto`,
and none named `gcloud`,
`aws`,
`hyper-v`,
`libvirt` or `utm` directly.
Option counts in those 174 invocations were:

- `--image`: 0.
- `--location`: 0.
- `--no-spot`: 0.
- `--again-when-taken-away`: 1.
- `--needs-vm`: 1.
- `--disk-gib`: 1.
- `--rental`: 3.
- `--needs`: 2.
- `--pull`: 5.
- `--keep-no-disk`: 6.

So the owner can consider dropping `--image windows` and its hyper-v rule,
`--location` and its aws-only rule,
`--no-spot` as a second spelling of `--rental`,
and the low-use `--again-when-taken-away`,
`--needs-vm` and `--disk-gib` forms before porting them.
The source lines that show who those belong to are `package/mvm/cli/src/index-parsers-run-commit.ts:128` for `--image`,
`:264` for `--location`,
`package/mvm/cli/src/index-parsers-run-options.ts:85` for `--no-spot`,
`package/mvm/cli/src/run-commit-command.ts:78` for `--again-when-taken-away`,
`package/mvm/cli/src/index-parsers-run-commit.ts:210` for `--needs-vm`,
and `package/mvm/cli/src/index-parsers-run-commit.ts:289` for `--disk-gib`.

## Progress measure and its output today

The script sums the TypeScript files of each piece with the same code-line rule as the graph:
strip block comments,
count nonblank non-comment lines.
It adds the existing Rust files that are needed by run-commit and already in the crate,
proving each existing piece by its comparison test and by its use in the Rust program.
A piece is done only when its comparison is green and its code is used by the next piece or the program.
Today no run-commit piece is done;
only existing needed Rust helpers count,
2,689 lines,
12.9% of the 20,782 needed lines.

```python
# doc/planning/mvm-run-commit-in-rust.md
import os, re, json
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../.."))
TS = ROOT + "/package/mvm/cli/src"
RS = ROOT + "/package/mvm/cli-rust/src"
def code_lines(text):
    text = re.sub(r"/\*[\s\S]*?\*/", "", text)
    return sum(1 for l in text.split("\n") if l.strip() and not l.strip().startswith("//"))
pieces = {"1 names":["backend/run-commit/run-commit-name-words.ts","backend/run-commit/run-commit-name-thinning.ts","backend/run-commit/run-commit-machine-name.ts","backend/run-commit/place-name-limits.ts","backend/machine-name-rules.ts"],"2 needs":["backend/run-commit/run-commit-work-needs.ts","backend/run-commit/run-commit-package-needs.ts","backend/run-commit/run-commit-added-needs.ts","backend/run-commit/run-commit-need-reasons.ts","backend/run-commit/what-a-run-commit-machine-carries.ts","path-exists.ts"],"3a lock and pins":["backend/run-commit/toolchain-lock-read.ts","backend/run-commit/toolchain-pins.ts","toolchain-lock-on-main.ts"],"3b recipe pins":["dev-tools-recipe-pins.ts","dev-tools-recipe-systems.ts","dev-tools-recipe-paths.ts","dev-tools-recipe-packages.ts","dev-tools-recipe-compiled-lines.ts","dev-tools-recipe-cargo-shadow.ts","shell-history-locations.ts","pacman-hooks-in-a-container.ts","pacman-keyring.ts","dev-tools-compiled-program-key.ts"],"3c recipe script":["backend/run-commit/run-commit-toolchain.ts","backend/run-commit/run-commit-android-toolchain.ts","backend/run-commit/run-commit-gradle-mirror.ts","dev-tools-recipe.ts","dev-tools-recipe-shell-lines.ts","dev-tools-recipe-guest-lines.ts","dev-tools-recipe-component-lines.ts","dev-tools-recipe-tool-lines.ts","dev-tools-recipe-lock-component-lines.ts"],"4 guest scripts":["backend/run-commit/run-commit-phase-scripts.ts","backend/run-commit/commit-checkout.ts","backend/run-commit/commit-fetch-retry.ts","backend/run-commit/remove-ignored-files-no-tool-checks.ts","backend/run-commit/normal-user.ts","backend/run-commit/setup-exports-reach-the-command.ts","backend/run-commit/run-commit-command-status.ts","backend/run-commit/claim-phase-scripts.ts","backend/run-commit/command-start-claim.ts","backend/run-report/run-commit-two-phase-metrics.ts","backend/run-report/guest-metrics-shell.ts","backend/run-report/guest-metrics-memory-kill-count-shell.ts","backend/run-report/guest-metrics.ts","exec-shell.ts"],"5 status words":["backend/run-commit/machine-gone.ts","backend/run-commit/connection-lost.ts","backend/run-commit/connection-gave-up.ts","backend/run-commit/command-was-lost.ts","backend/run-commit/command-not-started.ts","backend/run-commit/no-machine-error.ts","backend/run-commit/run-commit-refusal-message.ts","backend/run-commit/starting-again-after-a-machine-was-lost.ts","backend/run-commit/keep-cleaning-up-through-signals.ts","machine-may-still-stand.ts"],"6 commit preflight":["backend/run-commit/commit-source.ts","backend/run-commit/commit-remote.ts","backend/run-commit/commit-git-query.ts","backend/run-commit/commit-published-at-remote.ts","folder-git-reads-run-in.ts"],"7a Beam stored template and price":["backend/beam/stored-image-bake-start.ts","backend/beam/stored-image-choice.ts","backend/beam/stored-image-fallback.ts","backend/beam/stored-image-names.ts","backend/beam/stored-image-refusal.ts","backend/beam/stored-image-store.ts","backend/price-lists/beam-price-list.ts","backend/price-lists/dated-price-copy.ts","backend/price-lists/price-list-types.ts","backend/stored-cloud-images/expired-images-that-stayed.ts","backend/stored-cloud-images/index.ts","backend/stored-cloud-images/stored-image-bake-cleanup.ts","backend/stored-cloud-images/stored-image-bake-lock.ts","backend/stored-cloud-images/stored-image-lifetime.ts","backend/stored-cloud-images/stored-image-recipe-choice.ts"],"7a2 Dev-tools image and bake start":["dev-tools-image.ts","dev-tools-virtualization.ts","registry.ts","cachyos-server-edition.ts","plain-cachyos-image-name.ts","cachyos-image-name.ts","ready-line.ts","start-an-image-bake-in-its-own-unit.ts","session-daemon-command.ts","priority-of-an-image-bake.ts","user-cache-home.ts","write-cache-file-into-place.ts"],"7b Beam create machine":["backend/beam/created-answer.ts","backend/beam/create.ts","backend/beam/create-setup.ts","backend/beam/create-stored-template.ts","backend/beam/create-failure.ts","backend/beam/create-failure-messages.ts","backend/beam/create-interruption.ts","backend/beam/failure.ts","backend/beam-failure.ts","backend/beam-failure-answer.ts","backend/beam/quota-wait.ts","backend/beam/size.ts","backend/beam-size.ts","backend/beam/image-refusal.ts"],"7b2 shared create rules":["backend/which-providers-meet-a-need.ts","backend/disk-size-providers.ts","backend/machine-kind.ts","backend/rental-kind.ts","backend/size-request.ts","backend/sizes-listing.ts","backend/memory-for-a-rented-machine.ts","backend/quota-wait-report.ts","backend/credentials-from-the-store.ts"],"7c Beam list and destroy":["backend/beam/machine-presence.ts","backend/beam/records.ts","backend/beam/destroy-and-list.ts","backend/cloud-machine-folder.ts","backend/beam/run-commit-template.ts","backend/beam/run-commit-port.ts","backend/beam/run-commit.ts","incomplete-listing.ts","vm-folder.ts","backend/refuse-run-name-reading.ts"],"7d Beam runner":["backend/beam-configuration.ts","backend/beam-command-runner.ts","backend/command-output-excerpt.ts","backend/running-a-command-keeping-its-output.ts","spawn-errors.ts","backend/types.ts","backend/beam/config.ts","backend/beam/runner.ts","libvirt-tools-configuration.ts","libvirt-errors.ts","backend/ssh-connection-failed-status.ts"],"8 Beam stream":["backend/beam/stream-beam-command.ts","backend/beam/beam-command-sending.ts","backend/beam/beam-command-start-watch.ts","backend/beam/beam-command-change-wait.ts","backend/beam/beam-command-timing.ts","backend/beam/beam-machine-question.ts","backend/beam/beam-client-end.ts","backend/beam/beam-exec-answer.ts","backend/beam/beam-stream-stderr.ts","backend/beam/beam-pull.ts","backend/beam/machine-after-client-gone.ts"],"9a locks and records":["backend/run-commit/run-commit-lock.ts","backend/run-commit/run-commit-locks.ts","backend/process-owner.ts","backend/iso-with-offset.ts","backend/run-owned-machines.ts","backend/provider-record-construction.ts","backend/provider-record-io.ts","backend/provider-record-types.ts","backend/provider-records.ts","backend/background-process.ts","config.ts","backend/computer-mark.ts","backend/create-timeout.ts","repository-root.ts"],"9b report":["backend/run-commit/run-commit-report.ts","backend/run-report/command-spans.ts","backend/run-report/memory-kill-counts.ts","backend/run-report/memory-kill-line.ts","backend/run-report/guest-processor-ticks.ts","backend/run-report/job.ts","backend/run-report/run-record-store.ts","backend/run-report/run-report.ts","backend/run-report/run-summary-lines.ts","backend/run-report/run-usage.ts","backend/run-report/measured-exec.ts"],"9c results, spot and recorded size":["backend/run-commit/run-commit-recorded-size.ts","backend/run-commit/run-commit-results.ts","backend/run-commit/read-what-the-command-left.ts","backend/run-report/recorded-size-choice.ts","backend/run-report/size-choice-from-run-records.ts","backend/run-report/size-choice-from-run-records-parts.ts","backend/run-report/spot-machine-log.ts"],"10 the run":["backend/run-commit/run-commit-core.ts","backend/run-commit/run-commit-plan.ts","backend/run-commit/run-commit-choose-attempt.ts","backend/run-commit/run-commit-on-chosen-port.ts","backend/run-commit/run-commit-guest-phases.ts","backend/run-commit/stream-guest-phase.ts","backend/run-commit/port.ts","backend/run-commit/port-that-keeps-no-disk.ts"]}
rust_map = {"1 names":["os_random_bytes.rs"],"4 guest scripts":["shell_line_from_exec_words.rs"],"6 commit preflight":["running_git_with_a_deadline.rs"],"7a Beam stored template and price":["price_list_file.rs"],"7c Beam list and destroy":["beam_list_reading.rs","beam_destroy_answer.rs","beam_destroy_waiting.rs"],"7d Beam runner":["beam_text_masking.rs","beam_list_command.rs"],"8 Beam stream":["beam_exec_answer.rs","beam_streamed_stderr.rs","running_a_program_with_deadline.rs","running_a_program_with_streamed_output.rs","streaming_a_programs_output.rs","running_a_program_with_streamed_output/streaming_a_started_program.rs","running_a_program_with_streamed_output/streaming_a_started_program/starting_the_readers_of_a_started_program.rs","running_a_program_with_streamed_output/streaming_a_started_program/pumping_a_started_programs_streams.rs"],"9a locks and records":["reading_provider_records.rs","provider_record_removal.rs"],"9c results, spot and recorded size":["spot_machine_log.rs"]}
def total_lines(files, folder):
    return sum(code_lines(open(os.path.join(folder, f)).read()) for f in files if os.path.exists(os.path.join(folder, f)))
needed = sum(total_lines(files, TS) for files in pieces.values())
for name in sorted(pieces):
    ts = total_lines(pieces[name], TS)
    rs = sum(code_lines(open(os.path.join(RS, f)).read()) for f in rust_map.get(name, []) if os.path.exists(os.path.join(RS, f)))
    print(f"{name}: {ts} TS lines ({100*ts/needed:.1f}%); existing Rust {rs}")
print(f"needed {needed}; total existing Rust {sum(code_lines(open(os.path.join(RS, f)).read()) for files in rust_map.values() for f in files if os.path.exists(os.path.join(RS, f)))} lines")
```

The counts of the pieces today are:

- 1 names:
  5 files,
  635 TS lines,
  3.1% of needed;
  existing Rust 15 lines.
- 2 needs:
  6 files,
  662 TS lines,
  3.2%;
  existing Rust 0.
- 3a lock and pins:
  3 files,
  448 TS lines,
  2.2%;
  existing Rust 0.
- 3b recipe pins:
  10 files,
  787 TS lines,
  3.8%;
  existing Rust 0.
- 3c recipe script:
  9 files,
  1,172 TS lines,
  5.6%;
  existing Rust 0.
- 4 guest scripts:
  14 files,
  1,354 TS lines,
  6.5%;
  existing Rust 13.
- 5 status words:
  10 files,
  269 TS lines,
  1.3%;
  existing Rust 0.
- 6 commit preflight:
  5 files,
  709 TS lines,
  3.4%;
  existing Rust 189.
- 7a Beam stored template and price:
  15 files,
  1,519 TS lines,
  7.3%;
  existing Rust 44.
- 7a2 Dev-tools image and bake start:
  12 files,
  1,062 TS lines,
  5.1%;
  existing Rust 0.
- 7b Beam create machine:
  14 files,
  1,607 TS lines,
  7.7%;
  existing Rust 0.
- 7b2 shared create rules:
  9 files,
  1,024 TS lines,
  4.9%;
  existing Rust 0.
- 7c Beam list and destroy:
  10 files,
  1,326 TS lines,
  6.4%;
  existing Rust 515.
- 7d Beam runner:
  11 files,
  1,068 TS lines,
  5.1%;
  existing Rust 258.
- 8 Beam stream:
  11 files,
  1,374 TS lines,
  6.6%;
  existing Rust 1,205.
- 9a locks and records:
  14 files,
  1,796 TS lines,
  8.6%;
  existing Rust 329.
- 9b report:
  11 files,
  1,409 TS lines,
  6.8%;
  existing Rust 0.
- 9c results,
  spot and recorded size:
  7 files,
  1,194 TS lines,
  5.7%;
  existing Rust 121.
- 10 the run:
  8 files,
  1,367 TS lines,
  6.6%;
  existing Rust 0.
- Needed total:
  184 files,
  20,782 TS lines;
  existing Rust 2,689 lines,
  12.9%.

## What is not checked

- No real Beam machine was used for the measurement;
  all measured timings are from the test stand-in and the loaded workstation.
- The trace overhead was not separated from the measured Node module time by a second method.
- The 24,567 unopened closure lines are proven unopened by one trace on one input;
  another option can open some of them.
- No product code is written,
  so no Rust comparison test or speed test is shown red or green.
- The drops in the drop section rest on the 174 logged invocations read here,
  not on every use of mvm outside those logs.
