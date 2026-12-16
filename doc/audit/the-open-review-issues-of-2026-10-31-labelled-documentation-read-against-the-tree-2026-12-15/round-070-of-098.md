This file holds the verdict,
evidence,
real-run status and lost-class for the twenty open `documentation` issues of round 070 of 098,
read against `origin/main` at commit `c66596952b` on 2026-12-15;
the files named here are unchanged at the tip reached during the run.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 4841

Verdict:
`holds`.
Evidence:
`doc/agent/triage-labels.md:3` still reads "The skills speak in terms of five canonical triage roles.",
and no tracked `SKILL.md` under `.agents/skills` contains `needs-triage`,
`needs-info`,
`ready-for-agent`,
`ready-for-human`,
`wontfix` or `mattpocock`;
`doc/agent/triage-labels.md:43` still quotes the phrase "apply the AFK-ready triage label".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who looks for the skills the premise names must search the skill files and finds none
of those roles or that phrase.

### Issue 4842

Verdict:
`holds`.
Evidence:
`doc/agent/domain.md:10` still reads "Cached code summaries stale quickly and create false confidence.",
so the first clause still has no main verb.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A missing verb is a grammar defect,
and the sentence's meaning stays clear to every reader.

### Issue 4844

Verdict:
`holds`.
Evidence:
`doc/agent/regression-suite.md:192` still reads "the terminal wrote `VISIBLE_TERMINAL_SMOKE_OK` to
`/tmp/codex-regression-visible-terminal.out`.",
`:196` still names `/tmp/run-codex-targeted-verification.sh`,
`:197` still names `/tmp/codex-targeted-verification.md`,
and the Record list at `:14` still says "Session transcript path."
with no durable location.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
All three recorded paths are absent from the filesystem,
so a reader following them finds no evidence there.

### Issue 4845

Verdict:
`holds`.
Evidence:
`doc/planning/agents-cannot-load-the-host.md:51` still reads "`RXI` in `AGENTS.md` already says
stress and load runs go in `podman run --memory=2g --cpus=2 --rm`.",
while `AGENTS.md:929` defines `RXI` as a per-command `systemd-run --user --scope` cgroup rule,
`AGENTS.md:949` defines `HXR` as the `podman run` rule without those values,
and `AGENTS.md` contains `--memory=2g` nowhere.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The citation sends a reader to `RXI`,
which describes another mechanism and sets neither flag value the text attributes to it.

### Issue 4846

Verdict:
`no longer holds`.
Evidence:
commit `bb22c0cfb3` added the dated 2026-12-14 measurement to `doc/planning/agents-md-machine-contract.md`,
where `:28` reads "All 304 shared rules and all 314 rules in the generated `CLAUDE.md` fit."
and `:29` reads "The maxima are 37 words and 199 clusters.";
the 2026-10-31 figures stand only as dated history at `:133`,
`:134` and `:174`,
with `:173` reading "measured 2026-10-31 with `~/temp/agent/agents-md-audit.ts`:".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The record now dates the 2026-10-31 figures,
and the 2026-12-14 re-measurement shows every rule fits,
so no stale figure stands as current.

### Issue 4847

Verdict:
`holds`.
Evidence:
`doc/planning/artifact-archive-text.md:50` still reads "-   PER-SLICE `incumbentText` IS ALREADY
THERE and is already enough for every analysis run so far.",
`:55` reads "-   STORE `targetText` WHOLE.",
`:58` reads "-   STORE A HASH plus the corpus commit,",
and `:68`,
`:77`,
`:87`,
`:99` and `:108` still carry "SELF-SUFFICIENCY IS SOMETHING THIS PROJECT HAS REPEATEDLY PAID FOR.",
"NO NEW CLASS OF CONTENT IS ADDED.",
"RECONSTRUCTION FROM THE CORPUS DOES WORK,",
"A LARGER CORPUS CHANGES THE RATIO,"
and "THE LICENCE QUESTION IS UNCHANGED BUT WORTH RE-ASKING DELIBERATELY.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
ALL-CAPS emphasis departs from rule `WR3` while every sentence stays readable and none misleads.

### Issue 4848

Verdict:
`holds`.
Evidence:
`doc/planning/critic-attribution.md:230` still reads "IT ADDS NO CORPUS TEXT TO THE ARTIFACT,",
and `:237`,
`:248`,
`:307`,
`:463` and `:518` still carry "READERS VERIFIED BEFORE THE FIRST ARTIFACT WAS WRITTEN,",
"TWO OF THE TRAPS BELOW TURNED OUT MOOT,",
"THE TESTING LESSON,",
"THE RESULT IS NOT VACUOUS,"
and "PARTIAL JOINS WERE COUNTED AS SUPPORT.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The capitals break rule `WR3` and read as shouting,
while each verdict line's meaning is plain.

### Issue 4849

Verdict:
`holds`.
Evidence:
`doc/planning/agent-search-io-throttle.md:80` still measures 131 characters ("Kernel documentation
says `io.max` limits are enforced by blk-throttle on all devices
(docs.kernel.org/admin-guide/cgroup-v2.html),"),
and five further prose lines measure 120 or more characters at `:333`,
`:450`,
`:583`,
`:635` and `:803`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Long lines break rule `MD1` in content that still reads correctly,
with the same words and nothing misread.

### Issue 4850

Verdict:
`holds`.
Evidence:
`doc/planning/agent-search-io-throttle.md:363` still splits the code span that closes at `:364`
("--perf-no_write_workqueue`"),
and `doc/planning/cli-git-spawn-and-sync-reduction.md:2076` still opens the bold span that closes
at `:2079` ("names that exist in the working directory or in sysfs**:"),
while the other four cited sites are joined onto one line. Real run: `a reader's observation`. Lost while it stays: `nothing a user meets`. The two remaining spans keep their words and command, breaking rule `MD8` while misleading nobody.

### Issue 4852

Verdict:
`holds`.
Evidence:
`doc/planning/cli-git-spawn-and-sync-reduction.md:1495` measures 142 characters,
and `:1556` measures 121,
`:2067` still carries the bold-label bullet `- **A mount covered by a later mount on an ancestor**:`,
and the bold span opened at `:2076` still closes at `:2079`;
the count of prose lines over 120 characters has fallen from 23 to 2.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The remaining long lines and bold markup break rules `MD1`,
`MD6` and `MD8`,
while the text stays correct and readable.

### Issue 4854

Verdict:
`holds`.
Evidence:
`doc/planning/final-newline-normalization.md:86` still reads "- 18 tracked outputs under
`package/claude-code-plugin/*/dist/final/node/`.",
and `:172` reads "The current 18 tracked outputs all omit the final LF,",
while `git ls-tree` at `origin/main` finds no tracked path under `dist` in `package/claude-code-plugin`,
and `.gitignore:110` and `:111` ignore `.dist/` and `dist/`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The present-tense count contradicts `git ls-files`,
so a reader trusts a byte saving and a set of tracked outputs that Git does not record.

### Issue 4856

Verdict:
`holds`.
Evidence:
`doc/planning/final-newline-normalization.md:85` still reads "`file-enforcer.config.ts` copies
package-local license texts verbatim from the canonical root source.",
and `:245` reads "`file-enforcer.config.ts` will propagate the canonical bytes to package-local
`LICENSES/` directories.";
only `file-enforcer.config.jsonc` is tracked at `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The named owner file does not exist in the tree,
so a reader told to change it opens a path that is not there.

### Issue 4857

Verdict:
`holds`.
Evidence:
`doc/planning/duplicate-accepted-issues.md:5` still reads "This is a PROPOSAL for `#65`,",
`:60` still reads "## The cost is NOT duplicated work,
and the first version of this said it was",
and `:45`,
`:78`,
`:106`,
`:111` and `:201` still capitalise "ITSELF",
"ALREADY",
"FOR",
"ENVELOPE" and "CORROBORATION".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The capitals breach rule `WR3` and add no misreading to the proposal's plain sentences.

### Issue 4861

Verdict:
`holds`.
Evidence:
`doc/planning/monorepo-manager-route-research/gxhash-owned.md:32` still defines "`scratchpad`
means `/tmp/claude-1000/-var-home-user-Monochromatic/<an identifier of the 8-4-4-4-12 shape>/scratchpad`.",
`:24` still cites `scratchpad/gxhash/threads/`,
`doc/planning/monorepo-manager-route-research/per-user-config.md:220` still cites
`scratchpad/per-user-config/tofu-discovery.ts`,
and `git grep` finds scratchpad paths in 24 planning files.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The session-scoped directory no longer exists in a fresh checkout,
so a reader following any citation meets a path that is not there.

### Issue 4866

Verdict:
`holds`.
Evidence:
`doc/planning/depot-native-registration-research.md:453` still splits the code span that closes at
`:454` ("registration-probe -n 200 --output json`"),
`doc/planning/module-i18n-compose.md:164` still opens a bold span that closes at `:165`
("** The naive"),
and `doc/planning/mise-toml-file-enforcer.md:262` still splits a bold span to `:265`
("** Pure filesystem probes work for ~80% of cases.");
further splits remain at `depot-native-registration-research.md:793`, `:821` and `:1061`. Real run: `a reader's observation`. Lost while it stays: `nothing a user meets`. Split spans break rule `MD8`;
each break falls between words and the rendered command and prose stay correct.

### Issue 4867

Verdict:
`holds`.
Evidence:
`doc/planning/monorepo-manager-route-research/stack-rust-crates.md:36` measures 127 characters
("  - `SRC/` is
`/tmp/claude-1000/-var-home-user-Monochromatic/<an identifier of the 8-4-4-4-12 shape>/scratchpad/rust-crates/src/`,"),
`doc/planning/ide-gpu-snapshot-harness.md:871` measures 120 characters ("with `SLINT_WGPU_CPU=1`
the application started and logged `adapter=llvmpipe (LLVM 22.1.8, 256 bits) (Cpu, llvmpipe)`."),
and `stack-rust-crates.md` holds 5 such lines while `ide-gpu-snapshot-harness.md` holds 6.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The remaining long lines break rule `MD1` while carrying the same text,
with nothing misread.

### Issue 4873

Verdict:
`holds`.
Evidence:
`doc/planning/oxlint-warm-sweep-attribution.md:50` still opens the bold span that closes at `:51`
("the outgoing overlay.**"),
`doc/planning/pi-goal-stop-hook.md:87` still splits the code span path that closes at `:88`,
and `doc/planning/monorepo-manager-route-research/stack-typescript.md:284` still splits a JSON
code span at `:285` ("ne-3"],\"maxTimerGapMs\":22`"),
with further splits in `oxlint-warm-sweep-attribution.md` at `:38`, `:94`, `:307`, `:317`, `:330`, `:798` and `:922`. Real run: `a reader's observation`. Lost while it stays: `a wrong result`.
Splits inside a path and a JSON string render a space inside the token,
so a reader who copies the path or JSON gets text that is wrong.

### Issue 4874

Verdict:
`holds`.
Evidence:
`doc/planning/one-sided-pairing-census.md:246` still reads "> A REGION WITH NO PAIRED UNIT LEAVES
ITS BLOCKS UNCOVERED.",
`:481` reads "GFP RAN THREE TIMES,",
`doc/planning/naturalness-lane-reach.md:303` still reads "THIS WEAKENS THE B-OVER-C ARGUMENT ABOVE.",
and `doc/planning/music-player-production-implementation.md:570` still reads "READY TO MERGE,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Capitals breach rule `WR3` in three planning papers whose sentences remain clear.

### Issue 4876

Verdict:
`holds`.
Evidence:
`doc/planning/rust-linter-oxlint-parity.md:9` reads "Status:",
`:10` reads "decisions still being collected.",
and `:11` reads "Nothing here is ratified until the user accepts;";
`:613` reads "## Status:
implementation complete";
`:626` reads "## Status:
design confirmed,
implementation started";
and `:628` reads "Shared understanding reached 2026-07-25.".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The opening status tells a reader nothing is ratified while the `## Status: implementation
complete` section records landed work,
so the file states its current state wrongly.

### Issue 4878

Verdict:
`holds`.
Evidence:
`doc/planning/rust-linter-oxlint-parity.md:211` still reads "JSON matching the schema above so
the existing wrapper tooling works unchanged.",
and `:708` still reads "The `implicit_return` debt recorded here earlier is cleared.";
the other four cited sites now name their heading,
at `:318`,
`:620`,
`:712` and `:887`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search the 916-line document for the schema and the retracted debt text that the
two pointers name by position.
