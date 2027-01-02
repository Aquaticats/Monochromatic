# Run-commit as a program of its own

Status:
unapproved and non-final.
Written by Claude on 2027-01-01T21:36:40-05:00.
Checked:
[`run-commit-is-a-program-of-its-own-and-mvm-knows-no-git.md`][own],
[`mvm-has-one-server-for-each-account-like-bazel.md`][server],
[`mvm-client-and-server.md`](mvm-client-and-server.md),
the files named in section 2,
and one `rg` over the TypeScript `mvm`.
Open:
section 4 and section 6 need the owner;
no code is written and no machine is rented.

[own]: ../decision/run-commit-is-a-program-of-its-own-and-mvm-knows-no-git.md
[server]: ../decision/mvm-has-one-server-for-each-account-like-bazel.md

## 1. What mvm must offer

Stated without any repository thing.

### Rent a machine with at least so much

Today:
`mvm create` with `--vcpus`,
`--memory`,
`--disk-gib`,
`--image`,
`--rental` or `--no-spot`,
`--needs-vm`,
`--location` and `--quota-wait-seconds` (`package/mvm/cli-rust/src/command_line/commands_making_and_running.rs:91`,
`command_options.rs:536`),
`mvm run` (`:211`),
`mvm sizes` (`:130`),
and `auto` ordering offers by price (`package/mvm/cli/doc/the-auto-backend.md:3`).
Missing:
a data answer with machine,
place,
size,
price and image;
no command prints `--json` today (`rg -- '--json'` over `command_line/` and `index-parsers*.ts` finds none);
offer choice and earlier job size sit inside one command.

### Run a command with its output and status

Today:
`mvm exec <name> -- <words>` returns output and status (`commands_making_and_running.rs:185`;
`package/mvm/cli/doc/running-commands-in-a-machine.md:1`),
a signal-ended command as 128 plus the signal (`:69`);
`mvm run` makes a machine and runs one command (`:211`).
Missing:
output beyond a libvirt answer of about 3 MiB (`running-commands-in-a-machine.md:91`);
a command that goes on when its caller is gone (only one provider detaches and reconnects,
`package/mvm/cli/doc/what-a-dropped-connection-does-to-a-command.md:1`);
command status told apart from machine fate;
a normal-user account and setup phase for `exec`.

### Copy files out

Today:
`mvm pull <name> <guest> <host>` and `push` copy one file (`commands_transfer_and_maintenance.rs:98`;
`package/mvm/cli/doc/moving-files-in-and-out-of-a-machine.md:1`);
a one-command run takes `--pull PATH` (`commands_making_and_running.rs:263`).
Missing:
copy-out of an unwatched run (results are read while the machine stands,
`package/mvm/cli/src/backend/run-commit/read-what-the-command-left.ts:6`);
one answer per file;
a destination outside the working folder;
a streaming pull (`moving-files-in-and-out-of-a-machine.md:92`).

### Store the machine as an image under a name and start from it

Today:
no command saves a machine under a caller's name;
only one command's kept-image path does (`package/mvm/cli/src/backend/run-commit/port.ts:149`,
`:153`,
`:224`),
a template,
boot disk or qcow2,
which expires in a cloud after 24 hours (`package/mvm/cli/doc/running-a-command-on-a-pushed-commit.md:322`).
`create --from` clones a whole disk (`command_options.rs:544`);
`--image` names only base images `mvm` bakes.
Missing:
public save and start under NAME on every backend;
listing,
removing and owning caller images;
lifetime rules;
an answer naming image and expiry.

### Say why a machine is gone

Today:
one command alone has fates and statuses:
121 gone with a reason (taken back,
provider words,
unknown) at `package/mvm/cli/src/backend/run-commit/machine-gone.ts:26`,
120 no machine (`:46`),
122 and 123 a connection with no record (`connection-gave-up.ts:24`,
`:31`),
125 a guest that failed before the command (`command-not-started.ts:15`);
a destroy that did not see the machine gone says it may still stand,
see `package/mvm/cli-rust/src/gcloud/gcloud_destroy_text.rs:82`.
Missing:
one fate answer with a stable code (ended by command or caller,
taken back,
never made,
unreachable,
lost connection);
`exec` gives a plain error on a missing machine.

### End it

Today:
`mvm destroy <name>`,
and `destroy --all` with `--prefix` or `--no-enforce-one-round` (`commands_listing_and_destroying.rs:223`);
only Google Cloud has `destroy --by run-name` (`package/mvm/cli/README.md:160`);
a run destroys its machine once at its end.
Missing:
ending a run's machine by run name or id on every backend;
the server ending it at command end or when a person ends the run;
a machine-readable gone confirmation.

### Keep a run without a window

Today:
none;
there is no server.
A command belongs to its client,
whose signal destroys the machine (`package/mvm/cli/src/backend/run-commit/run-commit-on-chosen-port.ts:173`),
and whose hard kill leaves lock and record for a later sweep (`run-commit-lock.ts:5`;
`package/mvm/cli/src/backend/run-owned-machines.ts:146`).
Missing:
[`mvm-client-and-server.md`](mvm-client-and-server.md:33) for runs:
a server owning runs and output,
a record found later,
attachment,
starting the same run again,
Ctrl-C ending run and machine.

### In which form a program uses it

- Rust library talking to the server.
  Pros:
  typed answers,
  streams,
  passed files,
  signals and attachment.
  Cons:
  a crate per system and a protocol version.
- Command line with `--json`.
  Pros:
  any language or workflow gets one text contract.
  Cons:
  none has `--json` today;
  a process per call,
  and streams,
  Ctrl-C and attachment are awkward.
- Both:
  one client library with a `--json` front.
  Pros:
  the program gets typed answers and streams while scripts get `--json`;
  `mvm`'s command line is the first client.
  Cons:
  two surfaces to specify and test.

Ranking:
Both > Rust library > command line with `--json`.
Both beats the library alone because scripts,
workflows and a Rust test runner call by command line.
The library beats the command line because streams,
signals and attachment need state,
not a process and a snapshot per step.
Suggestion:
the program uses the library;
`--json` is built on it for other callers.

## 2. What goes to the new program

Labels:
program,
mvm,
both,
cut here.

### `package/mvm/cli/src/backend/run-commit/`

- program:
  `commit-source.ts`,
  `commit-remote.ts`,
  `commit-git-query.ts`,
  `commit-published-at-remote.ts`,
  `commit-checkout.ts`,
  `commit-checkout-lines.ts`,
  `commit-fetch-retry.ts`,
  `remove-ignored-files-no-tool-checks.ts` and tests:
  they read Git,
  a checkout and a pushed commit.
- program:
  `run-commit-name-words.ts`,
  `run-commit-machine-name.ts`,
  the words and digest of `run-commit-name-thinning.ts`.
- mvm:
  `place-name-limits.ts` and the crate's `place_name_limits.rs`;
  shortening a full name to a provider's limit is both,
  cut here.
- program:
  `run-commit-work-needs.ts`,
  `run-commit-package-needs.ts`,
  `run-commit-added-needs.ts`,
  `run-commit-need-reasons.ts`,
  `what-a-run-commit-machine-carries.ts`,
  `run-commit-toolchain.ts`,
  `run-commit-android-toolchain.ts`,
  `run-commit-gradle-mirror.ts`,
  `toolchain-lock-read.ts`,
  `toolchain-pins.ts`,
  `keep-machine-ask.ts`:
  this repository's folders,
  lock and tools.
- both,
  cut here:
  `run-commit-plan.ts`,
  `run-commit-phase-scripts.ts`,
  `run-commit-guest-phases.ts`,
  `stream-guest-phase.ts`.
  Checkout,
  fetch retry,
  ignored-file removal and toolchain preparation are the program's;
  the command phase (status file,
  start claim,
  normal-user account,
  exported setup values,
  metrics) and the stream telling command status from a lost connection are `mvm`'s.
- mvm:
  `normal-user.ts`,
  `run-commit-command-status.ts`,
  `command-start-claim.ts`,
  `claim-phase-scripts.ts`,
  `setup-exports-reach-the-command.ts`,
  `command-not-started.ts`,
  `command-was-lost.ts`,
  `connection-lost.ts`,
  `connection-gave-up.ts`,
  `machine-may-still-stand.ts`,
  `run-commit-kept-template-line.ts`.
- both,
  cut here:
  `run-commit-results.ts`,
  `read-what-the-command-left.ts`,
  `run-commit-kept-machine-ask.ts`,
  `run-commit-outcome.ts`:
  pulling named files before the end is `mvm`'s;
  which files,
  where they go and the answer shape are the program's.
- both,
  cut here:
  `machine-gone.ts`,
  `no-machine-error.ts`,
  `no-machine-refusal.ts`,
  `run-commit-refusal-message.ts`,
  `starting-again-after-a-machine-was-lost.ts`,
  `keep-cleaning-up-through-signals.ts`:
  `mvm` names the fate;
  the program keeps statuses (120,
  121,
  122,
  123,
  125,
  3),
  sentences and its rule to run the command again.
- both,
  cut here:
  `port.ts`,
  `backend-run-commit-port.ts`,
  `port-that-keeps-no-disk.ts`,
  `port-that-keeps-no-new-template.ts`,
  `run-commit-choose-attempt.ts`,
  `run-commit-on-chosen-port.ts`,
  `run-commit-on-chosen-port-arguments.ts`:
  provider ports,
  offer order,
  name-taken retry,
  image saving and one teardown are `mvm`'s;
  the provider folders (`backend/beam`,
  `backend/gcloud`,
  `backend/libvirt`,
  `backend/aws`,
  `backend/hyper-v`,
  `backend/utm`,
  `backend/asks-each-place-in-turn`) and their `run-commit` files are that side.
- both,
  cut here:
  `run-commit-recorded-size.ts`,
  `run-commit-report.ts`:
  `mvm` stores records and measures usage and cost under a caller job name;
  the program chooses the size,
  prints its line and decides when to measure.
- program:
  `run-commit-core.ts`,
  `what-a-run-commit-call-is-given.ts`,
  `run-commit-lock.ts`,
  `run-commit-lock-claims.ts` while no server holds a name.
- program,
  plus a forwarding command until the last caller moves:
  `package/mvm/cli/src/index-parsers-run-commit.ts`,
  `run-commit-command.ts`.

### `package/mvm/run-commit-rust/src/`

- program:
  `names_of_a_run/words.rs`,
  `worktree_words.rs`,
  `digests_and_legacy_names.rs`,
  `what_a_command_needs/`,
  `tool_releases_from_the_lock/`,
  `the_pushed_commit/`,
  `sha256_text/`,
  and `lines_that_install_the_dev_tools/` unless section 4 keeps the recipe in `mvm`.
- mvm:
  `names_of_a_run/place_name_limits.rs`,
  `name_validation.rs`,
  `names_by_place.rs` as provider limits.
- both,
  cut here:
  `scripts_that_run_in_the_machine/`.
  `checkout_and_command_script.rs`,
  `fetch_and_ignored_files.rs`,
  `setup_phase_script.rs` and the checkout and toolchain lines of `command_phase_script.rs` are the program's;
  `command_status_file.rs`,
  `command_start_claim.rs`,
  `claimed_phase_scripts.rs`,
  `normal_user_lines.rs`,
  `guest_environment_lines.rs`,
  `preparation_exports.rs`,
  `guest_metrics_*.rs`,
  `two_phase_metrics_wrapper.rs` and `guest_metrics_epilogue.rs` are `mvm`'s;
  `shell_words_and_guest_paths.rs` and `fixed_guest_values.rs` go to a shared library.
- both,
  cut here:
  `sentences_and_exit_statuses/`:
  `machine_gone.rs`,
  `connection_lost.rs`,
  `connection_gave_up.rs`,
  `command_was_lost.rs`,
  `kept_template_lines.rs`,
  `statuses.rs` name a fate for `mvm`;
  `run_commit_refusal_message.rs`,
  `starting_again_after_a_machine_was_lost.rs` and the exit numbers callers act on are the program's.
- both,
  cut here:
  `the_size_a_run_asks_for/` (choice is the program's,
  records are `mvm`'s) and `what_a_run_used_and_cost/` (measurement and record are `mvm`'s,
  job name and printed advice are the program's).
- `tests/` follows the moved folders.

### Pieces of `doc/planning/mvm-run-commit-in-rust.md`

Program:
1 (except provider limits),
2,
3a,
6,
10;
11 moves with a forwarding command.
Program or `mvm` by section 4:
3b,
3c,
7a2's bake start.
Both,
cut here:
4,
5,
9c (setup against command,
fate words against caller statuses and retry,
spot log,
record store and pull against size choice and result line).
`mvm`:
7a,
7b,
7b2,
7c,
7d,
8,
9a,
9b;
9a's dead-owner takeover is dropped,
because the server holds names ([`mvm-client-and-server.md`](mvm-client-and-server.md) "What is no longer built").
The plan's drop suggestions are left to the owner.

## 3. Files outside run-commit that name Git or a worktree

Search:

```sh
rg -l -i '\bgit\b|\bworktree\b' package/mvm/cli/src --glob '*.ts' \
  --glob '!*.test.ts' --glob '!*.unit.test.ts' --glob '!fixture.*'
```

It returns 125 files:
66 with `run-commit` in the path (section 2),
59 without.
The decision counted 62 and 34 by its own search;
this section reports the search run here.

### branch-scan: goes

`branch-scan-additions.ts`,
`-main.ts`,
`-tree.ts`,
`-what-a-branch-adds.ts`,
`folder-git-reads-run-in.ts`.
It reads a branch through Git,
so it leaves `mvm` for the Git policy program,
which already scans a commit's text and asks `mvm` for a live listing.
The `scan-a-branch` words in `index-parsers.ts:269` and the export at `index.ts:383` go with it.

### The dev tools recipe and images: stays for now

26 files:
`dev-tools-recipe*.ts`,
`dev-tools-compiled-program*.ts`,
`dev-tools-template-*.ts`,
`windows-dev-tools-*.ts`,
`backend/hyper-v/{base,windows-base}-image-dev-tools-recipe.ts`,
`backend/podman/dev-tools-image.ts`;
with `backend/beam-container/cachyos-plain-image.ts`,
`backend/stored-cloud-images/stored-image-recipe-choice.ts`,
`template-linux.ts`,
`template.ts`,
`windows-guest-paths.ts`,
`toolchain-lock-on-main.ts`.
They stay,
because `mvm create` and other jobs use the images,
as `doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md` says.
Section 4 decides their owner;
if the recipe moves,
`stored-image-recipe-choice.ts` and `toolchain-lock-on-main.ts` move or take lock text as an argument.

### The kept machine's record and `list`: stays, renamed

`backend/provider-record-types.ts` and `-construction.ts` store a `worktree` field,
`backend/run-owned-machines.ts` passes it,
`list-command.ts:166` prints `made in <worktree>`.
Rename it to a caller's note (such as `note`) and print the note.
`backend/types.ts` keeps the machine side and takes the caller's image name.

### Run records keyed by a command: both, cut here

`backend/run-report/job.ts` builds a job key with `folderGitReadsRunIn` and `gitQueryOf`,
replacing commit hashes in a command.
The record store stays in `mvm`;
the caller hands in the job key.

### Comments, evidence and a credential name: stays

`background-sweeps-for-a-command.ts`,
`backend/gcloud/gone-run-machine-sweep-worker.ts`,
`backend/gcloud/kept-machine-types-file.ts`,
`backend/gcloud-run/what-an-execution-printed.ts`,
`backend/hosts/host-note-json.ts`,
`backend/memory-for-a-rented-machine.ts`,
`backend/size-request.ts`,
`image-private-material-scan.ts` (`.git-credentials` as a secret file name),
`reactos-builds.ts`,
`user-cache-home.ts`.
Only words implying Git knowledge change.

### Images and their names: stays, reworded

`backend/beam/remove-image.ts`,
`stored-image-names.ts`,
`stored-image-store.ts` keep dev-tools images apart from kept images.
That stays;
the second becomes "an image a caller saved under a name".
`backend/beam/exports-for-built-artifact-verification.ts` exports `commit-git-query.ts` for a test,
and goes with the commit preflight.

## 4. Where this meets an earlier decision

The owner's question on 2026-12-23:
`doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md`
quotes "Make mvm default images come pre-baked with common dev tools this repo needs";
that page says how;
`mvm create`,
the rented jobs,
the ZFS guest recipe and `run-commit` use them.
The new decision says `mvm` knows no Git and works for any folder;
the recipe installs Git and pins this repository's tools.
This page decides nothing.

Question for the owner:
where does the recipe live,
and what does somebody who types `mvm create` get?

- A.
  Keep the earlier decision:
  `mvm` bakes the repository's tools into its default images.
  Pros:
  `mvm create` gives a ready machine and `mvm update` renews it.
  Cons:
  `mvm` keeps the repository's packages,
  pins,
  Git build and its `toolchain-lock-on-main.ts` Git read.
  For `mvm create`:
  Ubuntu,
  CachyOS or Windows with the tools,
  as today.
- B.
  `mvm` bakes an image from a recipe a caller hands in.
  `mvm` takes a recipe script with name and digest,
  bakes and stores it under a caller's name,
  with today's 24-hour cloud lifetime and removal rules;
  the repository recipe is input the new program or daily update hands in.
  Pros:
  no repository tool or Git knowledge in `mvm`;
  one bake for any repository.
  Cons:
  a recipe interface and digest to state;
  the caller names the image or registers it as default;
  the daily bake leaves `mvm`.
  For `mvm create`:
  a plain image unless a recipe image is named (or an account default names one);
  naming it gives today's prepared machine.
- C.
  The new program owns the recipe and bakes through `mvm`'s saved image.
  `mvm` rents plain machines and saves or starts caller-named images;
  the new program installs the tools and saves the result.
  Pros:
  the smallest `mvm`,
  with only section 1.
  Cons:
  the git-policy check and ZFS guest recipe need the new program or a baker too;
  Windows dev-tools layers and the daily bake leave `mvm`.
  For `mvm create`:
  plain Ubuntu,
  CachyOS or Windows with no repository tools.

Ranking:
B > C > A.
B beats C because the two other jobs using the images still get a prepared machine from `mvm create`.
C beats A because it keeps `mvm` free of Git and this repository's lock,
while A leaves `mvm` reading both.
Nothing is chosen here.

## 5. Order

### Who calls `mvm run-commit` today

- `core-exec`:
  `package/monorepo-task/core-exec/src/ci-rented-check.ts:172` runs gcloud `run-commit` with its options;
  `daily-update-gradle-checksums.ts:418` runs it for the daily update;
  `ci-rented-machine-leg.ts:5` and `ci-rented-machine-rules.ts:18` describe it.
- Workflows:
  `.github/workflows/rust-checks-on-rented-machines.yml:80` runs `ci-rented-check.ts`,
  and `:86` calls `mvm destroy --by run-name`;
  `git-wrapper-zfs-worktree-tests-on-rented-machines.yml:113` runs the ZFS suite,
  reaching `package/zfs/request-to-openzfs-kernel-device/e2e/building-the-add-tests-on-a-rented-machine.ts:230`.
- `native.rented.try` builds its words at `package/git-policy/cli.container-tests/src/remote_try_providers.rs:106`,
  with `PROVIDERS` at `:39`;
  target `package/git-policy/cli/BUILD:11229`.
- Guardrail and briefs:
  `package/pi-plugin/guardrail/src/heavy-work-elsewhere.ts:27` and `heavy-work-programs.ts:112` name it;
  in `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
  the section "Running heavy work on Beam" tells briefs to call it.
  `.agents/skills/pi-as-subagent/SKILL.md:255` points briefs at that file;
  no skill names `run-commit`.
  `AGENTS.md:382` names `mvm` only.
- The MCP server calls no `run-commit` (`package/mcp/mvm/src/tools-*.ts`);
  `package/mcp/mvm/README.md:257` describes the kept template.
- No shell script calls it (`rg -l 'run-commit' --glob '*.sh'` finds none).

### Pieces, one commit each, at most an hour and about 400 lines

[`mvm-client-and-server.md`](mvm-client-and-server.md) lands first (shared packages,
arguments,
server,
kept connections,
`exec`/`create`/`destroy` through the server,
runs and `attach`).
Pieces 7 to 11 run beside it;
pieces 12 onward wait.

1.  mvm:
    rental answer as data.
    One call and `mvm create --json` with name,
    place,
    size,
    price,
    image and stored-image use.
2.  mvm:
    run offering,
    command phase.
    Status file,
    start claim,
    normal-user account,
    setup exports and metrics from section 2's command half.
3.  mvm:
    run offering,
    streaming and fate.
    Stream loops and fate reasons per provider,
    output and status kept when a client is gone,
    `attach` (split by provider if over 400 lines).
4.  mvm:
    copy files out of a run.
    Pull by run name with one answer per file.
5.  mvm:
    saved image under a caller's name,
    one backend at a time.
    Save,
    list,
    remove and start,
    with the 24-hour lifetime;
    one commit per backend or pair.
6.  mvm:
    run records,
    prices and usage.
    Store a run under a caller job name,
    serve earlier sizes,
    measure usage and cost (split if over 400 lines).
7.  new program:
    names.
    Worktree and branch words,
    digest,
    machine and image names (two commits if over 400 lines).
8.  new program:
    needs.
    Work and package needs,
    reasons and machine-carries line (two commits).
9.  new program:
    locks and build tools.
    Lock pins,
    Android and Gradle lines,
    the crate's lock folder and commit preflight (three commits).
10. new program:
    checkout and setup script.
    Checkout,
    fetch retry,
    ignored-file removal and setup script (two commits).
11. new program,
    or section 4's owner,
    the dev tools recipe.
    Recipe pins and script;
    skipped under A,
    handed in under B.
12. new program:
    statuses,
    size and printed lines.
    Exit statuses and retry,
    size choice over `mvm` records,
    kept-image and result lines (two commits).
13. new program:
    the run.
    Plan,
    core,
    outcome and retry,
    calling `mvm` for every machine step (two or three commits).
14. new program:
    parser and entry,
    then `mvm` forwards.
    Parser and command move;
    `mvm run-commit` forwards with every word still answered (two commits).
15. Callers move,
    one commit each.
    `native.rented.try`;
    `core-exec` `ci-rented-check.ts` and its workflow;
    the daily update;
    the ZFS e2e and its workflow;
    guardrail texts,
    rules file and `AGENTS.md` if it names the command;
    MCP README.
    `mvm run-commit` forwards after each.
16. `mvm run-commit` goes.
    Remove forwarding command and parser (`commands_making_and_running.rs:245`,
    `index-parsers-run-commit.ts`),
    then provider ports and line files one provider per commit.
17. mvm loses the last Git words.
    Rename the record field and `list` word to the caller's note;
    move `branch-scan` and its helper to the Git program;
    carry out section 4's answer;
    delete the groups section 3 marks gone (one commit per group).

## 6. Five names for the program

No name contains `mvm`.
No choice is made here.

- `run-commit`:
  a stranger thinks it runs a commit or tests one;
  it is today's command without `mvm`,
  so callers keep their word.
- `pushed-run`:
  a stranger thinks it runs something whose input must be pushed,
  not what runs or that a machine is rented.
- `commit-runner`:
  a stranger thinks it runs a command or tests for a commit on a machine;
  it says neither pushed nor rented.
- `commit-box`:
  a stranger thinks it gives a machine kept for one commit;
  it does not say what runs there or that it is rented.
- `rented-run`:
  a stranger thinks it runs a job on a rented machine;
  it says nothing about Git or a pushed commit.
