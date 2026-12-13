# Briefs for the mpm-shadow release of the night of 2026-12-07

## What the coordinating session did with this report

Added at 2026-12-07T22:52:37-05:00,
when the report was copied from the round's scratch folder into the repository.
The round's own words follow unchanged,
except that paths outside the checkout are shortened
and its section on the machine at the time is left out.

- The first brief is queued:
  every step the refusal prints is carried out by a control.
  The second,
  on the glibc floor in the four READMEs and this crate's documents on `musl`,
  waits for it and for the rounds that change the same READMEs.
- Its question,
  whether the four shadow tools ship `musl` builds,
  is not decided by the session.
  No run has met a `musl` machine that installs these tools,
  and nothing is lost that was not lost before the rule,
  when such a machine was handed a build made for glibc.
  So no round is opened on it,
  and the question waits for the owner in `doc/handover/questions-for-the-owner.md`
  until the wrapper's split is finished.

## Release candidates on both Linux architectures at 2026-12-13T00:55:14+00:00

Codex tested the four shadow packages at `87c16a7cd8`.
Their contents matched `6e231ad6f2` when the worker moved to the Git checks.
The project made the release choice at 2026-12-13T11:56:32+00:00.
Ship static x86-64 and ARM64 Linux musl archives for the Cargo,
mpm,
pnpm and search shadows after native rehearsals and installation checks.
Keep the GNU archives,
the checksum and attestation checks and refusal of a missing archive.
Add both platforms to the generated lock for each component.
Codex verified the [published releases and their lock entries][shipped-musl] at 2026-12-13T12:59:50+00:00.
The native build jobs ran both architectures.
The isolated Alpine install ran on x86-64.
This updates the build uncertainty in the December 7 findings.

[shipped-musl]: ../../../../doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md

- `cargo-shadow` 0.1.5-alpha.46 and `mpm-shadow` 0.2.7-alpha.45 both linked the C dependency.
  [The isolated C probe][musl-probe] records the two failures and the passing cross-build environment.
- `pnpm-shadow` 0.1.3-alpha.9 and `search-shadow` 0.2.3-alpha.11 passed the same checks.
  The four locked release builds on each of `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`
  left the input lockfiles unchanged.
- `readelf` found the requested machines and no interpreter or needed shared library.
  The same checks detected both in the worker's `/usr/bin/printf`.
  Each binary printed its own version.
  The worker ran x86-64 directly and ARM64 under `qemu-aarch64-static` 11.1.4.
- In a disposable home,
  `cargo`,
  `mpm`,
  `pnpm` and `rg` forwarded a format string,
  spaced words,
  a path and shell punctuation byte for byte to a later `printf`.
  The `rg` invocation named piped input with `-`.
  The `grep` entry returned the same matching line as the real `grep`.
  The package managers' own install operations and a native Alpine installation remain untested.

[musl-probe]: ../../../../doc/troubleshooting/zig-cc-target-and-undefined-behavior-runtime-in-musl-shadow-builds.md

The build jobs in `.github/workflows/cargo-publish.yml` check each component's publication state.
Adding both musl targets costs two more build jobs per selected component,
eight when all four qualify.
The existing GNU jobs remain.
A missing archive still requires explicit refusal.
The platform detector in `package/monorepo-task/core-exec/src/mpm-shadow-lock-read.ts`
already selects a distinct Linux platform for a musl loader.

I rank static archives first because they passed the loader checks on both architectures.
Try the existing native `musl-tools` jobs in rehearsal,
verify the actual packages and attestations,
and exercise installation from the generated lock before claiming support.
Dynamic Alpine builds also offer a download but bind it to the installed loader and require a container build.
Keeping GNU alone saves those jobs and leaves the checkout build as the only route on musl.
No release workflow or lock changed in this experiment.

## The round's report

Status:
unapproved and non-final.
The brief-writing round did the reading and the checking it describes;
the coordinating session and the owner declare completion.

Written at 2026-12-07T22:47:46-05:00,
from `main` as this worktree holds it
(`git log --oneline -1` answered `88da1eb2e2`,
2026-12-07T22:22:46-05:00).
Two briefs are in `keep/briefs.json`.
Nothing was built,
run,
tested or started;
nothing of this round is left running.

## What was read

- `package/mpm-shadow/cli/doc/second-pass-read-of-0.2.7-alpha.42-of-2026-12-07.md`,
  whole (1025 lines).
- `package/mpm-shadow/cli/doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`,
  whole.
- `package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
  the `0.2.7-alpha.42` section (lines 5545 to 5647).
- `package/mpm-shadow/cli/src/toolchain/install_support/the_artifact_row_of_this_host.rs`,
  whole (209 lines),
  and `src/toolchain/update_github.rs` (the resolver),
  `src/toolchain/update_resolve.rs` (the `keep(locked)` arm),
  `src/toolchain/request.rs` (`is_exact`),
  `src/toolchain/sync/the_sync_itself.rs` (the sync loop and its failed arm),
  `src/toolchain/observe/what_the_file_system_holds.rs` (the version-directory observation),
  `src/toolchain/install_argument/the_routes_a_request_can_add.rs`,
  `what_an_argument_names.rs`,
  `src/toolchain/context.rs` (the seams),
  `src/toolchain/layout/platform_ids.rs`,
  `src/toolchain/update_github_assets.rs` (the chooser),
  `src/toolchain/cargo_installs/a_tool_this_repository_publishes.rs`,
  `src/toolchain/commands/the_install_verb.rs`,
  `src/lib.rs`,
  `src/shadow_identity/vetted_program.rs`,
  `src/toolchain/runner/the_bounds_on_a_wait_tests.rs` (its include pair),
  and `src/toolchain/update_resolve_tests.rs` by range.
- `package/mpm-shadow/cli/README.md` around the `github:` resolver bullets and "Lock rows" (lines 425 to 560) and the
  requests paragraph (lines 605 to 625),
  plus `rg -i glibc` over the four crates' READMEs.
- `package/mpm-shadow/cli/tests/printed_remedy.rs` and
  `tests/printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs`,
  `every_command_the_source_prints_is_a_listed_site.rs` (its contract).
- `.github/workflows/cargo-publish.yml`:
  the four shadow-tool build jobs,
  the `forbidden-strings` and `monochromatic-lint` jobs' musl legs,
  the "Install musl tools" and "Add rust target" steps,
  and the archive packaging and "Verify the archive" steps.
- `package/monorepo-task/core-exec/src/mpm-shadow-lock-logic.ts` (the bootstrap's refusal),
  `mpm-shadow.ts` and `mpm-shadow-lock-read.ts` (the `ld-musl` platform probe).
- `doc/handover/questions-for-the-owner.md`,
  "Four choices from the read-only rounds of 2026-12-07 on open tasks";
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "How a finding is sized";
  `doc/decision/container-base-distro.md`,
  "Shipped release binaries keep their glibc floor";
  `doc/decision/music-player-alpine.md`;
  `doc/decision/mise-lock-linux-only-stopgap.md`.
- Every quotation checked against its file by `keep/check-quotations.py` (43 quotations,
  0 missing;
  run it with `python3 -I keep/check-quotations.py` from the scratch folder,
  and each quotation is written out again in the briefs).
- Every count and every search this report rests on is written out with its command and its output in
  `keep/measurements.md`.

## The briefs

1. `mpm-shadow-cli-every-step-the-refusal-prints-is-carried-out-by-a-control-and-the-readme-agrees` One thing:
   every step the platform refusal prints is carried out by a control on a fixture plan and lock and the
   install after it does not refuse,
   with M-1,
   M-2,
   M-3,
   L-1,
   L-2,
   L-3 and L-9's Windows sentence as its work.
   Sized `fix with a control`:
   no record of a run meets the state,
   but a person who carries the second step out as
   worded edits their plan into a state that refuses on every later `install`,
   so the sentence has to become true rather than be stated.
   Waits for nothing.

2. `shadow-tools-the-four-readmes-state-the-glibc-floor-and-mpm-shadow-s-documents-say-what-the-code-does-about-musl`
   One thing:
   the four shadow tools' READMEs and mpm-shadow's record page,
   chooser comments and release section state the C-library facts the code,
   the lock and the workflow make true;
   this is M-4,
   L-6,
   L-8's section sentence,
   one sentence of L-9,
   and the glibc floor sentence the session's pick of 2026-12-07T11:20:03-05:00 owes.
   Sized `cheapest safe change and one control`:
   no run has met any of these states and no work is lost,
   but a `musl` person reads the sentences before installing,
   and the floor is a sentence a recorded choice decides must be written.
   Waits for brief 1 (which holds `README.md` first),
   for `cargo-shadow-cli-an-unreadable-base-lockfile-says-what-was-not-checked-and-each-consumer-has-a-control`,
   for `cargo-shadow-cli-the-docs-say-a-read-stopped-at-its-bound-still-answers-absent-and-name-the-question`,
   and for `search-shadow-cli-its-readme-and-status-part-doc-state-only-this-crates-parts-and-name-each-siblings-readme`
   (each of those four writes a README this brief also writes).
   Those four names are the ones the two other brief-writing rounds of tonight wrote into their own `keep/briefs.json`;
   read that file again when the briefs are started,
   because a round may rename its brief before it runs.
   Its prefix is `shadow-tools-` because the sentence it writes is one fact stated in four crates' READMEs and in no
   single crate's folder;
   if the session reads that prefix as only for a file the four crates share,
   the text of the brief is unchanged and the name may take `mpm-shadow-cli-` instead.

`python3 -I -c "import json,sys; d=json.load(open(sys.argv[1])); print(len(d), [b['name'] for b in d])" keep/briefs.json`
printed `2` and the two names.

## Work that got no brief, and why

### M-5 is met on `main`

Commit `88da1eb2e2` (2026-12-07T22:22:46-05:00) corrected both places that had called the `musl` rule the owner's
choice:
the control's doc in `src/toolchain/update_resolve_tests.rs` (lines 741 to 749) and the record page
(lines 116 to 119) now say the coordinating session chose it on 2026-12-07T11:20:03-05:00 with the owner's veto open.
The other half of that choice,
the four READMEs' glibc floor sentence,
is still unwritten and is brief 2.

### L-4 is fixed inside brief 1

The read's repair for it ("one built-program control that edits a plan,
runs the printed `update`,
and then `install`") is the same control brief 1's bar demands for the version step,
so it needs no brief of its own.

### L-5 gets one stated sentence

Nobody has met the state and nothing is lost:
today the crate's release code holds one `include_str!`,
no `include!`,
no `#[path]` out of `src` and no `build.rs`.
The sentence belongs in the doc of `every_include_in_this_file_names_a_file_inside_the_src_folder_the_crate_ships`
(`package/mpm-shadow/cli/src/shadow_identity_tests.rs`,
the doc from line 2235,
in all four byte-equal copies):
"this control reads `include_str!` and `include_bytes!` with the quote straight after the parenthesis on one line,
so the wrapped form rustfmt writes for a long path,
`include!`,
a `#[path]`,
a path built by a macro and a `..` that leaves the crate are read by no control,
and none of them stands in the crate today."

### L-6's `cargo test` half gets one stated sentence

Nobody runs `cargo test` on an unpacked published crate,
and nothing is lost when they do not:
`src/**/*.rs` ships every `_tests.rs`,
and two of them `include_str!` files the `include` list does not carry
(`src/toolchain/manager_installs_tests.rs` line 4108 reads `manager_installs/dates_lean_retires.txt`,
and `src/toolchain/runner/the_bounds_on_a_wait_tests.rs` lines 245 to 247 read `../../../README.md` and
`../../../doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`),
so `cargo test` of an unpacked crate cannot compile while `cargo package` says nothing.
The sentence belongs beside the `Cargo.toml` comment that says "a packaged test is not compiled"
(`package/mpm-shadow/cli/Cargo.toml`,
lines 8 to 13) and in that control's doc:
`cargo package` compiles no test,
and `cargo test` of an unpacked crate compiles them and meets those two includes.

### L-7 gets one stated sentence

A red control on a host outside the four recorded platform ids loses no work and no run has met it (the repository's
x86-64 and arm64 Linux runners are inside the four).
The sentence belongs in the doc of `the_built_program_prints_the_refusal_and_its_step_from_a_real_install`
(`package/mpm-shadow/cli/tests/printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs`,
from line 278 to 349):
"this control needs a host whose platform id is one of the four the lock records;
on any other host it meets the never-recorded arm,
which prints no version step,
and it fails for that reason and not for the fault it is
for."

### L-8's bootstrap half waits on the question below

If the four shadow tools ship `musl` archives,
the bootstrap's message ("install mpm-shadow 0.2.7-alpha.42 or newer") needs no change,
because a release would then install there;
if they do not,
the message must name the build from a checkout.
No brief until that is answered.
The message is `package/monorepo-task/core-exec/src/mpm-shadow-lock-logic.ts` lines 376 to 388.

### L-9's repetition is stated, not built

It is one sentence,
written by brief 2 where the state is recorded (the record page):
the whole block is printed once per refused tool,
and the tool's name in the first line is the one fact that differs.

### M-1's other half is a question, not a brief

The refusal's words are brief 1's.
Whether a `musl` archive is built at all is the question below.

### The `THEN` items are not this round's

`0.2.7-alpha.43` with its section written before the release,
and that release's read,
are the session's steps once these two briefs' rounds have merged.
Task 872's `search-shadow` and `pnpm-shadow` releases belong to the other brief-writing round of tonight,
whose briefs I read for collisions.

## The question this round drafts for the coordinating session

A `musl` build of the four shadow tools in the release workflow:
ship it,
or keep the refusal and name the checkout?

The facts that decide,
each read today (nothing built):

- No release of the four tools carries a `musl` archive:
  the four build jobs list the two `gnu` targets only
  (`.github/workflows/cargo-publish.yml`,
  `ss-build-binary` 1037,
  `ms-build-binary` 1328,
  `ps-build-binary` 1615,
  `cgs-build-binary` 3093).
  The lock's `musl` rows for this tool are gone since `5ac025d1a5`,
  and a `musl` person is refused (the state brief 1 mends,
  in words only).
- The repository already builds `musl` archives of two other crates by cross-compiling in the same file:
  `forbidden-strings` (job `build-binary` at line 290;
  the two legs at lines 304 to 311 carry `needs_musl: true`;
  "Install musl tools" at 334 to 336 runs `apt-get install musl-tools`;
  "Add rust target" at 338 to 340) and `monochromatic-lint` (`ml-build-binary` at 1911,
  legs at 1926 to 1933).
  The four shadow jobs already run `rustup target add` (for example lines 1067 to 1071),
  so a musl leg needs the two matrix rows and the `musl-tools` step.
- The four crates are not alike in what a static `musl` link must compile:
  `pnpm-shadow` and `search-shadow` link `libc` and nothing C.
  `cargo-shadow`'s lock holds `ring` (C and assembly);
  `mpm-shadow`'s holds `aws-lc-rs` and `aws-lc-sys` (C,
  built with `cc` and `cmake`,
  both in its lock) through `hyper-rustls`.
  No run of this repository has built any of the four for a `musl` target,
  so the first such build is unproven,
  and `mpm-shadow` is the one whose cost is real.
- A `musl` archive's name says `musl` (the archive is `<crate>-<version>-<target>.tar.gz`,
  lines 1117 to 1123),
  so the
  chooser takes it onto `linux-x64-musl` and `linux-arm64-musl` and the lock gains those rows with no rule change.
- The jobs' "Verify the archive" step extracts and runs the binary on the runner (lines 1129 to 1152),
  which a static `musl` build passes and a dynamically linked one does not,
  so the shape that costs least here is the static one.
- The bootstrap names `linux-x64-musl` on an Alpine host by probing `/lib` for `ld-musl-<arch>.so.1`
  (`package/monorepo-task/core-exec/src/mpm-shadow-lock-read.ts` lines 368 to 380,
  `hostLockPlatformId` at line 400),
  so one row is all that stands between an Alpine host and `mise run toolchain:install` working there.
- The other `musl` release in this repository decided the opposite shape for a different kind of program:
  `doc/decision/music-player-alpine.md` (Accepted 2026-10-14) makes the desktop player a dynamically linked build with
  Alpine's own Rust toolchain,
  and rejects a static link because that app loads `libfontconfig`,
  `libfreetype` and `libpipewire-0.3`,
  and cannot `dlopen` in a static binary.
  A shadow tool opens no shared library,
  so that reasoning does not carry over;
  its cost (an Alpine container per arch,
  and Alpine's Rust in the image) is the price of a route the four tools do not need.
- The eight extra legs land on every release and every dry run of `cargo-publish.yml`,
  and the `arm64` `musl` legs need
  an arm runner that can install `musl-tools` (`forbidden-strings` uses `ubuntu-24.04-arm`,
  line 311).

### Option A: add the two `musl` legs to the four build matrices

How it works:
two matrix rows per job with `needs_musl: true`,
the `musl-tools` step the `forbidden-strings` job already has,
and an archive whose name follows the target.
Pros:
an Alpine host installs the toolchain from a release,
the refusal's `musl` arm stops being reachable by a person with no build tools,
and the bootstrap's message becomes true.
Cons:
eight legs of CI on every release,
a first build of `mpm-shadow`'s `aws-lc-sys` for `musl` that no one has run,
and the loss of the promise the session picked this morning,
that a `musl` machine is refused rather than handed a guess.

### Option B: keep the refusal and name the build from a checkout

How it works:
brief 1's clause;
nothing in the workflow changes.
Pros:
nothing to maintain,
no new CI,
and no unproven C build.
Cons:
an Alpine user must have a Rust toolchain and this checkout to get the tool at all,
which is what a prebuilt archive exists to avoid.

### Option C: build inside an Alpine container, as the music player does

How it works:
a `Containerfile.alpine` per crate and a release job that builds there,
dynamically linked.
Pros:
the same as A without cross-compiling,
and the loader is the one the target uses.
Cons:
a container per crate per arch on the release path,
and a dynamic archive whose loader is Alpine's `ld-musl`,
which the four tools do not otherwise need.

Ranking:
A,
then B,
then C.
A is above B because A removes the state instead of describing it,
and its only unknown is a build that either works once or fails loudly on the first leg,
while B leaves an Alpine user with no archive for ever.
B is above C because C pays a container and a dynamic loader to avoid a cross-compile the repository already does
twice in the same workflow,
and the two crates without C would build on the first try.
Recommendation:
A,
run once as a dry run (`workflow_dispatch` with `dry-run`) before a release,
with the `musl` legs
added to `pnpm-shadow` and `search-shadow` first if the two C builds cost more than the session wants to spend.
Nothing here is a decision:
brief 1 mends the sentence in words,
which is right under any answer,
and its report names the clause that goes stale if A is taken.

## Recorded decisions quoted, with path and lines

- `doc/handover/questions-for-the-owner.md`,
  lines 3930 to 3961,
  section "Four choices from the read-only rounds of 2026-12-07 on open tasks (taken 2026-12-07T11:20:03-05:00,
  veto open)":
  the heading,
  "Each read-only round drafted options and ranked them;
  the session took each first-ranked one.",
  the bullet "`mpm-shadow`'s toolchain plan refuses a `musl` platform when no asset names `musl`,
  and the four shadow tools' READMEs state the glibc floor.",
  and its "Not taken:
  the floor sentence alone;
  shipping a `musl` build."
- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  lines 6378 to 6402,
  section "How a finding is sized":
  the owner's choice "By likelihood and harm (Recommended)",
  the rule's draft,
  and "What that means in three sizes" (lines 6393 to 6402),
  which is where rules `SZ1`,
  `SZ2` and `SZ3` are recorded.
- `doc/decision/container-base-distro.md`,
  lines 92 to 118,
  section "Shipped release binaries keep their glibc floor":
  "The owner chose to keep each release's current floor:",
  "Release workflows that build on GitHub runners
  (`cargo-publish.yml`,
  `music-player-release.yml`) keep their Ubuntu 24.04 runners.",
  and the measured floor
  "`ldd --version` in `docker.io/library/ubuntu:24.04` printed `ldd (Ubuntu GLIBC 2.39-0ubuntu8.9) 2.39`".
- `doc/decision/music-player-alpine.md`,
  Status "Accepted 2026-10-14",
  and "The Linux musl target is a dynamically linked build made with Alpine's own Rust toolchain",
  with its static-link measurements (the `ld: cannot find -lfontconfig` capture and the `dlopen` probe).
- `package/mpm-shadow/cli/doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`:
  "The states that reach the sentence" (lines 37 to 52),
  "What the sentence says now" (54 to 71),
  "The step a control shows working" (77 to 87),
  the keys paragraph (89 to 108) and "What is not measured" (110 to 123).
- `package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
  lines 5545 to 5647:
  "No container file or workflow of the repository installs the toolchain on a `musl` platform,
  so no recorded run meets the refusal.",
  "A person on a `musl` machine is then refused with the sentence this release mends.",
  and "The way to give those platforms a row is a `musl` target in the release workflow's build of this tool."
- `package/mpm-shadow/cli/README.md`:
  "an `options.asset` glob that matches a GPU build's name lets that build through,
  and is the only way to ask for one."
  (459 to 460);
  the assumption sentence (463 to 467);
  the refusal bullets
  (478 to 488);
  "Lock rows" (535 to 550);
  and the requests paragraph (611 to 617).

## Where a decision is older than the code it speaks of

- `doc/decision/mise-lock-linux-only-stopgap.md` (2026-10-26,
  superseded 2026-10-28) records the four Linux platform rows that `mise.lock` carried.
  The rows live in `toolchain.lock.json` today,
  and the four ids and the refusal of any
  other key are code (`package/mpm-shadow/cli/src/toolchain/layout/platform_ids.rs`;
  `src/toolchain/model_decode/the_artifacts_and_their_digests.rs`).
  Both briefs quote the code and the README's phrase "the repository's Linux-only stopgap",
  never that page as current policy.
- `doc/decision/container-base-distro.md`,
  "Release workflows that build on GitHub runners (`cargo-publish.yml`,
  `music-player-release.yml`) keep their Ubuntu 24.04 runners",
  was written before the `musl` legs that `forbidden-strings` and `monochromatic-lint` gained;
  those two legs run on `ubuntu-latest` on purpose,
  and each job's own comment says why ("a statically linked musl binary carries no glibc floor").
  So the decision's sentence is true of the `gnu` archives and not of those legs,
  and two open issues (3278, 5924) read it the other way.
  Brief 2 quotes the decision only for the four shadow tools' `gnu` archives,
  where the runners are `ubuntu-24.04` and `ubuntu-24.04-arm` today.
- `doc/decision/music-player-alpine.md` decides a `musl` build for one program,
  not for the four shadow tools,
  and its static-link rejection rests on libraries a shadow tool does not link.
  It is quoted in the question above as the repository's only `musl` precedent,
  with that limit stated,
  and no brief rests on it.

## Seen on the way

Issues 3278 and 5924 (open,
filed 2026-11-01) say `container-base-distro.md` records Ubuntu 24.04 runners where
`cargo-publish.yml` pins `ubuntu-latest`;
since the `musl` legs are `ubuntu-latest` on purpose and their comments say
so,
both issues read a deliberate choice as a defect,
and neither was named by this task.

## What I could not judge by reading

- Whether any of the four crates builds for a `musl` target,
  in particular `mpm-shadow` with `aws-lc-sys` and `cargo-shadow` with `ring`.
  What would settle it:
  one dry run of the workflow with the two legs added.
- Whether every step a refusal could print can be carried out by a control.
  Brief 1 does not assume it:
  it makes the round prove each step or take the clause away,
  and say what no control could do.
  What would settle it:
  that round.
- Whether a glob really settles a state in the chooser.
  I read `score` (line 194) and `glob_matches` (line 255) but ran no chooser,
  so brief 1 asks the round to confirm M-3 before changing the sentence.
- What the built program prints in either arm.
  Nothing was built;
  every sentence about the print is read from source,
  and each brief asks the round to carry it out.
- Whether the crate builds on macOS,
  which is what would make L-7's mispick reachable by a maintainer.
  I read the `std::os::unix::fs::FileExt` import (`src/shadow_identity/vetted_program.rs` line 36) and nothing else.
- Whether `cargo test` of an unpacked published crate fails as I read it:
  I read the `include` list,
  `src/**/*.rs` and the two `include_str!` calls,
  and ran no `cargo`.
  What would settle it:
  `cargo package`,
  unpack,
  `cargo test`.
- The read's count of 33 row-reading tools with no `os` filter.
  Counting the lock's tools that hold artifact rows and no `os` filter with
  `python3 -I -c 'import json;l=json.load(open("toolchain.lock.json"));t=l["tools"];w=[k for k,v in t.items() if v.get("artifacts")];print(len(w), len([k for k in w if not t[k].get("declaration",t[k]).get("os")]), len(t))'`
  answered `41 34 69`.
  Brief 2 tells the round to confirm the number before it writes it.

## The user-facing correction after the release choice, 2026-12-13

Added at 2026-12-13T07:22:56-05:00.
Unapproved and non-final:
the round that wrote it did the work and checked it;
the owner declares completion.

The release work the section "Release candidates on both Linux architectures at 2026-12-13T00:55:14+00:00"
describes is still open,
and no release of the four shadow tools carried a `musl` archive when this section was written.
What has changed is the advice a reader meets,
and this is the record of it.

- The four READMEs' "The C library the Linux archive needs" sections said no archive of those tools runs on a
  `musl` machine because no build job of them names a `musl` target.
  They now state the two GNU archives' glibc 2.39 floor,
  the two `musl` platforms a release is to carry static archives for,
  and the condition that decides a release:
  a `musl` archive exists only where that release's build job listed the platform's `musl` target,
  so a release published before its job did carries the GNU archives alone.
- `the_no_row_refusal` printed a build from a checkout for a `-musl` platform of one of this repository's tools,
  and the sentence around it said no release of one carries a `musl` archive.
  It now prints the release condition instead,
  says that a pin to an older release gives the platform no row,
  and says why a build in a checkout settles nothing:
  `install` reads only this tool's version directory.
  `doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`,
  section "What the `musl` arm says after the release choice of 2026-12-13",
  records the arm sentence by sentence.
- The controls that carry this are
  `package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`
  and `the_own_tool_on_musl_is_told_its_row_comes_from_a_release_that_lists_one`
  in `src/toolchain/install_support/the_steps_the_refusal_prints_tests.rs`.
  The control that failed when a shadow build matrix gained a `musl` target went with the claim it guarded.
- No target selection,
  release workflow,
  version,
  lock row or build metadata changed with this correction.
  The `cargo-binstall` comments in `package/mpm-shadow/cli/Cargo.toml` and
  `package/search-shadow/cli/Cargo.toml` still say releases carry Linux archives for two targets.
  Those are install metadata and the release round owns them,
  and this correction named them rather than editing them.
- The question this choice answers is still open in
  `doc/handover/questions-for-the-owner.md`,
  as the bullet "Whether the four shadow tools ship `musl` builds."
  That file is outside this crate and no round of this correction edited it;
  the release choice above is the answer it waits for.
