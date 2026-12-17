# The evidence scripts become TypeScript

Status:
unapproved and non-final.
Only the owner declares work complete.

What this folder holds:
the inventory of every shell and Python script that stood under `package/linter`,
what this round did with each one,
and what was checked before it did it.
The round is the one that answered the second-pass read of `0.5.2-alpha.26` (2026-11-28);
the read's own note said the 24 scripts "are kept evidence and ship in no archive,
and no file deletion in them uses a variable ...
Noted for the owner;
no effect on the linter".

## The rule these scripts met

`AGENTS.md` rule `SCR`:
"Never write bash/powershell scripts or `mise.<action>.ts` files;
put task logic inline via `shell = "node --input-type=module-typescript -e"` or in a package bin."
The scripts were written before the round read them,
and a script the repository keeps is still a script the rule governs.

## The search

```sh
git ls-files 'package/linter/**' | grep -E '\.(sh|bash|py|mjs|cjs)$'
```

It listed 30 files,
none of them untracked or ignored:
a second search,
`find package/linter -type f \( -name '*.sh' -o -name '*.py' -o -name '*.bash' \)`
without the paths `git ls-files` returns,
printed nothing.
Five are Python and 25 are shell,
of which 24 sit in evidence folders of past rounds
and one is a citation probe.

## The six rewritten as TypeScript

Each was rewritten as a `.ts` file that `node` (26.13.1) runs directly,
and each prints the same bytes as the script it replaces on the same input.
"Same bytes" was checked by running both and comparing with `diff`;
the hashes below are of the two outputs,
taken with `sha256sum`.

- `a-survey-of-line-breaks-at-no-semantic-boundary/figures-the-proposal-derives/figures-for-each-kinds-answer.ts`
  from `figures-for-each-kinds-answer.py` (206 lines).
  Input:
  `a-survey-of-line-breaks-at-no-semantic-boundary/output.txt`,
  which stays in the folder.
  Both print `a0f75fdd5c7d075b...` (16 hex digits of the full digest).
  The kept `.output.txt` holds the same bytes after its first line,
  which is the `Running as unit: ...` banner the round's own command added.
- `.../the-rule-files-prose-walked.ts` from `the-rule-files-prose-walked.py` (81 lines).
  Input:
  `AGENTS.md` at commit `bc5b4ca2ba`,
  remade with `git show bc5b4ca2ba:AGENTS.md`.
  Both print `52b399558e2ec5ad...`.
  The kept `.output.txt` differs only in the `file:` line,
  which prints the copy's own path.
- `.../the-examples-checked-against-their-files.ts` from its `.py` (112 lines).
  Input:
  the seven paths the script names,
  each at `bc5b4ca2ba`.
  Both print `706f9a383476fdc8...`,
  and the kept `.output.txt` is the same bytes after its banner line.
- `.../forced-clauses-a-rewrap-cannot-clear.ts` from its `.py` (105 lines).
  Input:
  the 163 Markdown files of `doc/audit` at `bc5b4ca2ba`,
  one per basename,
  which is the count the script prints.
  Both print `4fe72778f49dab2d...`,
  and the kept `.output.txt` is the same bytes after its banner line.
- `.../the-proposals-quotations-checked.ts` from its `.py` (116 lines).
  Input:
  the proposal at `bc5b4ca2ba` and the copies of the 19 paths it names.
  Both print `4ddd8f95b806dd1b...` and exit `1`,
  each reporting the same three mismatches:
  the proposal quotes three blocks that its own copies do not hold,
  which is what the recorded read found too.
  A first run of the TypeScript differed on one figure
  (`clauses whose every position is ordinary-class: 20` against `1`)
  because it measured the cut by characters rather than by words;
  the comparison above is of the corrected file.
- `dylint-driver-proposal-evidence-2026-11-28/gate-read-second-2026-11-28/probe-citation-spot-check.ts`
  from `probe-citation-spot-check-script.sh` (42 lines).
  Input:
  the repository at commit `8638a53928`,
  which `git` still holds;
  the root is the one argument,
  the current directory when it is left out.
  Its output is byte-identical to the kept `probe-citation-spot-check-output.txt` (37 lines),
  the same file the old script printed.

## The twenty-four removed

Each of these ran inside a container or drove `podman` from a scratch folder of a past round.
Their input is not kept,
so no rewrite can be shown to print the same output,
and their output is kept in the folder beside each.
Nothing a build,
a task or a test runs reads them.
The text each review cites by line stays readable with `git show <commit>:<path>`,
at the commit that added the script:

```sh
git show <commit>:<path>
```

The adding commit was read with `git log --diff-filter=A --format='%h' -1 -- <path>`.
One script was edited after it was added:
the comment at `m16-in-container.sh`'s lines 5 and 6 changed at `5c4e04684d`,
so the text the reviews cite there is readable at that commit,
and the commit that added the script (`2c7ae1ca9e`) holds the comment before the edit.
Corrected on 2026-11-28 by the round that answered the second-pass read of `0.5.2-alpha.27`:
this paragraph said each cited text stays readable at the commit that added the script,
which is false for that one comment.

### The closure-check round, `7a4081e29b`

- `arm.sh` (107 lines),
  `run-arms.sh` (72),
  `stub-arms.sh` (75),
  under `closure-check-a-run-that-checked-nothing-2026-11-28/scripts/`.
  Their output is `arm-a-before/`,
  `arm-a-after/`,
  `no-driver-directory/` and `stub-cargo/` beside them.

### The driver-proposal round, `1ff9550081` and `3a5f697cae`

- `m1-in-container.sh` (104),
  `m2-in-container.sh` (117),
  `m3-in-container.sh` (57),
  `m4-in-container.sh` (28),
  `m5-in-container.sh` (98),
  `m6-in-container.sh` (70),
  all from `1ff9550081`.
- `m7-in-container.sh` (66),
  `m8-in-container.sh` (64),
  `m10-in-container.sh` (38),
  `m11-in-container.sh` (25),
  all from `3a5f697cae`.
  Their output is the folder named after each one beside them
  (`m1-f1-nonproxy-cargo/`,
  `m2-f2-proxy-cargo/`,
  `m2a-proxy-alone-fails-at-rustc-dev/`,
  `m3-f3-skips-with-a-driver-1/`,
  `m3-f3-skips-with-a-driver-2/`,
  `m4-f10-rpath-and-other-home/`,
  `m5-option-k-end-to-end/`,
  `m6-clean-driver-and-probe/`,
  `m7-k-with-minimal-floating-channel/`,
  `m8-option-i-on-the-host-like-floating-build/`,
  `m10-skip-statuses/`,
  `m11-rustup-installs-an-absent-toolchain/`).
  The folders do not all hold the same files:
  each holds a `run.txt` and its `log/`,
  except that `m2-f2-proxy-cargo/`,
  `m3-f3-skips-with-a-driver-1/`,
  `m3-f3-skips-with-a-driver-2/`,
  and `m5-option-k-end-to-end/` hold only their `log/`,
  because their console transcripts were never committed,
  and `m11-rustup-installs-an-absent-toolchain/` holds only a `run.txt`.
  `m2a-proxy-alone-fails-at-rustc-dev/` also holds the finding record its run printed,
  `m5-option-k-end-to-end/` also holds the toolchain file its run used,
  and `m7-k-with-minimal-floating-channel/` also holds the `inputs/` its script read.
  The folder `m11-rustup-installs-an-absent-toolchain/` held the name
  `m11-rustup-does-not-install-an-absent-toolchain/` until 2026-11-28T20:19:00-05:00,
  which stated the opposite of what its `run.txt` shows.

### The third round, `2c7ae1ca9e`

- `m12-in-container.sh` (63),
  `m13-in-container.sh` (70),
  `m14-in-container.sh` (70),
  `m15a-in-container.sh` (68),
  `m15b-in-container.sh` (31),
  `m16-in-container.sh` (57),
  `m17-in-container.sh` (38),
  `run-m15.sh` (40),
  `run-m16.sh` (25),
  `run-m17.sh` (24),
  `run-measurements.sh` (73),
  under `dylint-driver-proposal-evidence-2026-11-28/third-round-2026-11-28/scripts/`.
  Their output is the `m12/` to `m17/` folders beside them,
  each with its `run.txt` and `log/`.
## The lint surface these scripts sit on

The six `.ts` files are evidence scripts,
not package code.
They live under `doc/` and outside the package's `tsconfig.json` project,
which is where the repository's other `doc/**/*.ts` analysis scripts also live
(`doc/handover/ts-index-imports-build-all.analyse-resolution.ts`,
`doc/planning/line-break-count-of-2026-11-28-and-what-clears-it/analyse.ts`).
Passing one of those to `mise run //package/linter/monochromatic-lint:lint:scripts:oxlint` (retired on 2026-12-17; the whole package, including `doc/**/*.ts`, now runs under `mise run //package/linter/monochromatic-lint:lint:oxlint` and `lint:types:tooling`) fails the same way
this round measured for the six:
the type-aware rule has no project of the package to read the file's types from.
The package's Oxlint profile also forbids regular expressions (`no-restricted-syntax(no-regex)`)
and requires TSDoc on every declaration,
which a script whose work is matching rows of a kept survey cannot meet.
So their check is the one this folder records:
the same bytes as the script they replaced,
on the same input,
compared with `diff`.

## What was checked before each removal

- The output the script produced is kept in the folder the section above names:
  the folders were listed,
  and the files each holds are named above.
  Five of them hold no console transcript,
  and one holds no `log/`;
  that is stated there rather than claimed as one shape for all.
- No `mise.toml` task,
  test,
  build or script names the file:
  the only hits of each basename are the prose and the probe logs named here.
- The reviews' line citations name a text that stays readable with `git show <commit>:<path>`;
  each record that cites one now says so beside the place it first names a removed script.
- No figure in any record changes:
  no record is edited except to name a moved or removed script.

## What this round did not do

- It did not edit `doc/handover/questions-for-the-owner.md`,
  which names `scripts/run-arms.sh` at lines 5714 and 5715 and `scripts/stub-arms.sh` at line 5716,
  because that folder is not a round's to edit.
  Those three citations now point at nothing;
  the text they name is at `7a4081e29b:package/linter/monochromatic-lint/doc/closure-check-a-run-that-checked-nothing-2026-11-28/scripts/`.
- It did not re-run any container arm,
  so no removed script's output was reproduced:
  the images and the scratch folders those runs used are gone,
  and a container build writes outside this round's worktree and scratch folder.
