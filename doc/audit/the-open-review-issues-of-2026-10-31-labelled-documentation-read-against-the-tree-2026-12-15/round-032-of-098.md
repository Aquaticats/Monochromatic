# Round 032 of 098 documentation issues read against today's tree

This file records the verdict,
evidence,
real-run status and loss class for the open review issues of round 032 of 098 labelled `documentation`,
read against today's tree at `origin/main` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 3251

Verdict:
`holds`.
Evidence:
`doc/audit/2026-05-14-repo-assessment.md:23` reads "Date:"
and line 24 reads "2026-05-15",
while the tracked file is named `doc/audit/2026-05-14-repo-assessment.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The one-day disagreement between the file name and the Date field misleads no reader about the
assessment's content or where to find it.

### Issue 3252

Verdict:
`holds`.
Evidence:
`doc/audit/README.md:211` to line 217 gives Version,
Date and Verdict for feedsmith,
while `doc/audit/README.md:286` to line 289 has only "- **Notes:"
under lfi with "(v4.1.2)" in prose,
and `doc/audit/README.md:386` to line 388 has only "- **Notes:"
under happy-dom with no Version,
Date or Verdict;
happy-rusty AND happy-opfs,
smol-toml and superjson at lines 308,
332 and 360 have only Notes too.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Someone deciding whether a Notes-only dependency was approved must search for a verdict and date that
the Audited record does not give.

### Issue 3253

Verdict:
`holds`.
Evidence:
`doc/agent/self-review.md:1` reads "# Agent Self-Review Is Not Independent Review",
which is not sentence case as rule `MD6` requires.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The heading's capital letters depart from rule `MD6` and mislead nobody.

### Issue 3254

Verdict:
`holds`.
Evidence:
`doc/agent/triage-labels.md:1` reads "# Triage Labels",
which is not sentence case as rule `MD6` requires.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The heading's capital letters depart from rule `MD6` and mislead nobody.

### Issue 3261

Verdict:
`holds`.
Evidence:
`doc/decision/artifact-stores-the-block-pairing.md:42` reads "with the reasoning written into `artifact-v2-read.ts`:"
and line 126 reads "The field is written by `buildSettledArtifactV2` and read by `parseSettledArtifactV2`,",
but no `artifact-v2-read.ts` is tracked and `git grep` over `package` finds neither V2 name.
`doc/troubleshooting/barrel-star-export-drops-ambiguous-names.md:28` to line 30 records that
`buildSettledArtifactV2` and `parseSettledArtifactV2` are now `buildSettledTwoLaneArtifact` and
`parseSettledTwoLaneArtifact`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the decision's pointers reaches a path and two symbols that are not there and
must look elsewhere for the current names.

### Issue 3262

Verdict:
`no longer holds`.
Evidence:
The host setting was restored on the CachyOS install of 2026-11-17,
as commit `1d7b38704e` records in its message,
which says the install set build.build-dir to `~/.cargo/build/{workspace-path-hash}`,
the location `doc/decision/cargo-build-dir-host-cache.md` records,
and `~/.cargo/config.toml:10` today reads `build-dir = "<a path under the home folder>"`,
which matches `doc/decision/cargo-build-dir-host-cache.md:27` and the resolved shape at line 96.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The decision's location facts match the restored host configuration again,
so no reader is sent to a superseded tree.

### Issue 3263

Verdict:
`holds`.
Evidence:
`doc/decision/cargo-build-dir-host-cache.md:224` reads "The repository has 19 Cargo manifests,"
and line 226 reads "and all 19 declare `[workspace]`.",
while `git ls-tree` over `origin/main` today counts 44 tracked `Cargo.toml` files,
all declaring `[workspace]`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader reasoning about build-dir growth from the stated count undercounts the repository's workspaces by 25.

### Issue 3264

Verdict:
`holds`.
Evidence:
`doc/decision/cargo-build-dir-host-cache.md:38` reads "The repository does ship two `.cargo/config.toml` files,"
while `git ls-tree` over `origin/main` tracks three:
`.cargo/config.toml`,
`package/music-player/desktop-app/.cargo/config.toml` and
`package/linter/monochromatic-lint-closure/.cargo/config.toml`,
whose line 1 reads `[target.'cfg(all())']`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader auditing the inventory must search for and explain a third tracked `.cargo/config.toml` the
decision does not mention.

### Issue 3266

Verdict:
`holds`.
Evidence:
`doc/decision/cargo-build-dir-host-cache.md:354` reads "Cargo on this machine is 1.100.0-nightly.",
while a real invocation of `cargo --version` on 2026-12-15 prints
"cargo 1.102.0-nightly (7eba9fe95 2026-12-11)" and `chromapm.lock.json:421` names `nightly-2026-12-15`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale present-tense version number sits beside a version-floor conclusion that rests on the stable Cargo Book,
so no reader's command or decision is misled by it.

### Issue 3267

Verdict:
`holds`.
Evidence:
`doc/decision/ci-caching.md:204` reads "- The `cache: true` of `jdx/mise-action` saved nothing in any workflow."
and line 207 reads "and every workflow sets `install: false`.",
line 294 reads "both `jdx/mise-action` steps:"
and line 637 reads "The `cache: false` set in `cargo-publish.yml` removes the inert restore.",
while `git grep -n 'jdx/' origin/main -- .github` finds no match and no workflow contains
`install: false` or `cache: false`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader auditing cache behavior against the workflows must search for steps and settings the
document says exist and the workflows no longer contain.

### Issue 3268

Verdict:
`holds`.
Evidence:
`doc/decision/ci-caching.md:179` to line 180 still says "The tested cache system is GitHub Actions
`actions/cache` ... not Depot Cache or Cargo artifact caching" "(lines 422 to 423)",
while the quoted statement sits at line 592 to line 593 and lines 422 to 423 now hold cache-prune entry
sizes ("seven entries on `main` of 3,744 to 18,069 bytes,"
at line 422).
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the numeric pointer lands on unrelated text and must search for the statement by
its section name or wording.

### Issue 3269

Verdict:
`holds`.
Evidence:
`doc/decision/ci-caching.md:658` reads "its first dry-run dispatch is recorded in the handover.",
while `git grep -n -E 'cache.prune|cache-prune' origin/main -- doc/handover` finds no match in any
of the tracked handover files.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the pointer must search the handover tree and find no record of the dispatch.

### Issue 3270

Verdict:
`holds`.
Evidence:
`doc/decision/ci-provider.md:48` reads "Every workflow in `.github/workflows/` runs on `ubuntu-latest`,"
and line 49 reads "a standard hosted runner.",
while `.github/workflows/cargo-publish.yml:314` sets `runner: macos-latest`,
line 318 sets `runner: windows-latest`,
line 304 sets `runner: ubuntu-24.04`,
and line 324 reads `runs-on: ${{ matrix.runner }}`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader auditing runner costs from the "every workflow" inventory gets a wrong picture of the
runners the workflows actually use.

### Issue 3271

Verdict:
`holds`.
Evidence:
`doc/decision/ci-provider.md:87` reads "The repo has about 106 packages (101 `package.json`,"
and line 88 reads "5 `Cargo.toml`);",
while `git ls-tree` over `origin/main` today counts 275 tracked `package.json` files and 44 tracked `Cargo.toml` files.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader using the stated package counts reasons about a surface more than double what the counts state.

### Issue 3272

Verdict:
`holds`.
Evidence:
`doc/decision/ci-provider.md:51` reads "question one of the original assessment (\"will we hit
monthly limits\") is moot for minutes.",
while `git grep` for "will we hit monthly limits" across
`origin/main` matches only this line and `doc/audit/2026-05-14-repo-assessment.md` contains no monthly or minutes text.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the quotation's provenance must search the tree and the named assessment without finding its source.

### Issue 3273

Verdict:
`holds`.
Evidence:
`doc/decision/ci-provider.md:13` links `[The Depot CI adoption decision](depot-ci-adoption.md)`
and line 14 records the supersession,
while `git grep -n -i 'ci.provider' origin/main -- doc/decision/depot-ci-adoption.md` finds no match;
`doc/decision/depot-ci-adoption.md:21` to line 23
names only "caching and provider routing for this repository" as its scope.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader starting from the superseding decision must search to learn that the provider decision
record exists and was superseded in part.

### Issue 3277

Verdict:
`holds`.
Evidence:
`doc/decision/container-base-distro.md:70` reads "so an Alpine container installs Node.js from
`apk`" and line 71 cites the `node` handling in `package/test-harness/core-matrix/src/distro.ts`,
whose lines 190 to 195 read "if (manager === 'apk') { throw new Error('Cannot install the node
runtime on an apk (Alpine) image:
... Exclude node combinations on alpine images or use a glibc distro.'"
and no code there installs nodejs through apk.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the record expects node-on-Alpine combinations that the resolver refuses with a throw.

### Issue 3278

Verdict:
`no longer holds`.
Evidence:
Commit `57c2b7773c` on 2026-11-09 changed the x86_64-unknown-linux-gnu legs of the forbidden-strings
and monochromatic-lint archives from `ubuntu-latest` to `ubuntu-24.04`,
and `.github/workflows/cargo-publish.yml:303` to line 306 now reads `target: x86_64-unknown-linux-gnu`
with `runner: ubuntu-24.04` and `target: x86_64-unknown-linux-musl` with `runner: ubuntu-latest`,
with the comment at line 301 to line 302 that "The musl legs stay on ubuntu-latest:
a statically linked musl binary carries no glibc floor.";
`music-player-release-platforms.ts:212` names `ubuntu-24.04` for linux-x64.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The glibc-bearing x64 binary legs now name `ubuntu-24.04`,
and the only floating x64 Linux leg is the statically linked musl build that has no glibc floor,
so nobody is misled about the release floor.

### Issue 3279

Verdict:
`holds`.
Evidence:
`doc/decision/corpus-deny-list-for-forbidden-strings.md:103` reads "`mise.toml` sets
`FORBIDDEN_STRINGS_RULES` to `{{config_root}}/.cache/forbidden-strings.rules.txt`,",
and line 172 reads "`file-enforcer` writes `.cache/forbidden-strings.rules.txt` when rules change,";
today the root `mise.toml` sets no `FORBIDDEN_STRINGS_RULES`,
`.config/mise/conf.d/20-env.toml:66` sets it to
`"{{config_root}}/forbidden-strings.append.txt,{{config_root}}/forbidden-strings.append.local.txt?"`,
and no tracked `package/file-enforcer` code writes `.cache/forbidden-strings.rules.txt`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the where-the-rules-live section looks for a generated cache file and a
mise.toml setting that the current configuration never produces.

### Issue 3280

Verdict:
`holds`.
Evidence:
`doc/decision/corpus-deny-list-for-forbidden-strings.md:141` reads "BUT THE PRECOMPILED SLOT IS
NOT REACHABLE FOR USER RULES.",
line 143 quotes "compiled from text at startup via
`compile_from_text`" from `frx_load.rs` (a string that `git grep` no longer finds there),
line 148 to line 151 says the CLI exposes nothing that persists precompiled bytes,
and line 161 reads "and DO NOT INSTALL IT YET.";
today `package/forbidden-strings/cli/src/frx_load.rs:12` reads "joined into
one text and loaded through the validated per-user runtime cache with text fallback;",
`package/forbidden-strings/cli/src/cli.rs:165` to line 166 defines the `compile-rules` subcommand
that compiles into derived user cache,
`src/runtime_cache/mod.rs:1` to line 19 documents content hashing and atomic publication,
and `doc/handover/forbidden-strings-runtime-precompilation.md:44` to
line 48 records that commit `37fd7136a` shipped the hybrid runtime cache and GitHub closed issue #456 on 2026-08-25.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the decision sees a blocker and a "DO NOT INSTALL IT YET" instruction whose
stated reason is contradicted by the shipped runtime cache and the closed issue.
