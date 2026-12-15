# Keeping the repository linter at zero findings

This is a proposal for the repository owner.
Nothing in it is built,
and no option is adopted until the owner chooses.

The owner's words that frame it:
"Principle 1:
Lint issues need to be taken care of asap."
and "Layout + linting fixes are the biggest priority."

## What happened

A repository-wide `monochromatic-lint` run on `main` at `136a40fe69` reported 174,916 findings.
By rule,
`markdown/semantic-line-breaks` made up 171,262 of them,
`markdown/no-bare-urls` 1,961,
`rust/require-rustdoc` 999 (731 errors and 268 warnings),
`rust/avoidable-closure` 516 (508 warnings and 8 errors),
the `shell/*` rules about 100,
`rust/max-lines` 18,
`markdown/fenced-code-language` 11,
`rust/tests-in-sidecars` 10,
and a few other Markdown rules.
The branch `fix/repository-passes-monochromatic-lint` records what each fix commit changed and what was left.

The semantic line break rule has been in `monochromatic-lint.config.jsonc` at severity `error`
since `0b49ae109e` (2026-10-06T18:38:11-04:00),
the commit that moved the repository from the earlier Markdown and Rust linters to `monochromatic-lint`.
That commit's own cutover handover,
`doc/handover/unified-linter-cutover.md`,
recorded the Markdown and Rust counts at that time,
and no commit after it burned them down.

From lines 49126 to 49133 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

The semantic line breaks:
"Put the semantic line break findings on hold."
then,
"Put the semantic line break findings on hold.
They aren't the most serious issues right now."
The rule,
its history and the count it stands at are in `doc/planning/repository-linter-stays-at-zero.md`.

## The count on 2026-11-28, and what clears it

One run of the installed linter,
`0.5.2-alpha.25`,
over a worktree of `main` at `c20340be962cd9bee011f0dc8f89248e37fce2af`,
started 2026-11-28T17:24:06-05:00 and ended at 17:24:12,
reports 34,365 findings of `markdown/semantic-line-breaks` in 274 files,
every one at `error`.
That is 136,897 fewer than the 171,262 the 2026-11-07 run reported,
20.07% of that count,
and the same run holds 34,623 findings of every rule against the earlier 174,916.
The run,
its command,
and every figure below are in `doc/planning/line-break-count-of-2026-11-28-and-what-clears-it/`.
None of it is approved,
and this round cleared nothing.

The hold of 2026-11-04 on these findings was lifted on 2026-11-28,
and the decision records what that means:
"today's findings become work again at `error`"
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The hold on the semantic line break findings is lifted").
So the count above is the queue,
and the rounds below are the order that clears it.

### What the run read, and what it left out

The command is `monochromatic-lint` with no path,
which walks `.` from the worktree's root under the repository's own ignore rules,
in one `systemd-run --user --scope --slice=agent-work.slice` scope capped at 12 GiB.
It read 3,574 tracked Markdown files,
36 MDX files,
7,136 Rust files,
whose doc comments this rule judges as prose,
and the workflow YAML whose shell steps another rule reads.

The count is not the repository's,
because the walk left out:

- `.claude/`,
  ignored at the repository root,
  so no worktree under `.claude/worktrees/` was read,
  and this worktree holds no nested one;
- what else `.gitignore` hides:
  `node_modules`,
  `.cache`,
  `dist`,
  `.terraform`,
  1,009 Markdown files of a tool's own scratch folder `.slopo.local.dir`,
  31 `*.local.*` Markdown files,
  and the ignored copies of the skills under `.claude/skills` and `.factory/skills`;
- the configuration's `ignored-trees`:
  `package-paused/` and its 49 tracked Markdown files,
  `package-deprecated/`,
  `.out-of-scope/`,
  and the four fuzz seeds;
- every TypeScript doc comment,
  because the linter reads Rust,
  Markdown,
  MDX and YAML only
  (`package/linter/monochromatic-lint/src/run_paths.rs`,
  `Language::processor`),
  and no finding of the run names a file of another extension.

A tracked generated file is read like any other,
because the walk cannot tell one from a hand-written file.

### The counts

A finding is one place a line break belongs,
not one line:
one line can hold several,
and ten of the files show more findings than they have lines.
By top folder,
`doc/` holds 30,189 in 168 files,
`package/` 4,098 in 104,
`.agents/skills` 78 in 2,
and no file at the repository's root.
By package,
`package/linter/monochromatic-lint` holds 3,114 in 42 files,
`package/pi-plugin/rate-limit-fallback` 528 in 5,
`package/browser-selector/desktop-app` 76 in 6,
`package/cpu-temperature/cli` 59 in 7,
`package/agent-harness-shared/shell-command-analyzer` 56 in 1,
`package/garage-file-sync/linux-client` 54 in 1,
`package/file-enforcer/core-rust` 27 in 5,
`package/pi-plugin/guardrail` 24 in 1,
`package/search-shadow/cli` 20 in 5,
`package/git-policy/cli.fuzz` 19 in 5,
and 25 further packages hold between 1 and 18 each.
The files under `doc/` belong to no package,
so they are counted by family:
`doc/planning` 19,481 in 45 files,
`doc/audit` 7,479 in 10,
`doc/troubleshooting` 2,459 in 73,
`doc/decision` 452 in 26,
`doc/research` 185 in 3,
`doc/handover` 125 in 8,
`doc/runbook` 6 in 2,
and `doc/agent` 2 in 1.
By kind of file,
33,854 findings sit in 212 Markdown files and 511 in the doc comments of 62 Rust files,
and none in MDX or any other kind.
95 files hold more findings than a tenth of their lines,
72 more than a quarter and 36 more than a half,
again because a finding counts a place and not a line.

Two folders hold most of the queue:
`doc/planning` and `doc/audit` together hold 26,960 of the 34,365.
The ten largest files are:

- `doc/planning/cli-git-zfs-staging-under-cache-design.md`,
  3,491 findings over 2,257 lines;
- `doc/planning/cli-git-zfs-start-probe-design.md`,
  3,135 over 2,282;
- `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
  2,871 over 2,258;
- `doc/planning/cli-git-zfs-runtime-layout-checker-design.md`,
  2,817 over 4,401;
- `doc/planning/cli-git-zfs-checkout-boot-mount-provider-and-ordering-design.md`,
  2,302 over 2,845;
- `doc/planning/cli-git-typed-network-command-next-step-at-a-new-host-key-design.md`,
  1,783 over 2,453;
- `doc/audit/tech-recursive-file-watcher-for-garage-bisync-vet-2026-11-25-5b780144.md`,
  1,676 over 1,935;
- `doc/audit/tech-rust-crate-for-openzfs-vet-2026-11-18-discovery-records.md`,
  964 over 1,895;
- `doc/audit/tech-recursive-file-watcher-for-garage-bisync-vet-2026-11-25-5b780144.targeted-evidence/onchange.md`,
  938 over 1,323;
- `doc/audit/tech-recursive-file-watcher-for-garage-bisync-vet-2026-11-25-5b780144.targeted-evidence/watchexec.md`,
  866 over 1,100.

Six of the ten are `doc/planning` design records and four are `doc/audit` records,
so a plan that starts with the largest files starts in those two folders.

### What the fixer does to them

Copies of the 274 files,
at their own repository-relative paths with the repository's configuration at the copies' root,
were fixed with `--fix` in a scratch folder and never in the tree.
A control run on the untouched copies reports the tree's own 34,365,
so the copies are the tree for this question.
The fixer changed all 274,
left 273 with no finding,
and left one holding 64:
`doc/planning/cli-git-zfs-root-modes-in-the-one-wrapper-executable-design.md`.
Those 64 are the only 64 findings of this rule in the whole tree whose line sits inside a fenced code block,
they sit in a fenced Rust listing the record quotes,
and "Two linter behaviors that make a clean run harder" above already names that shape:
the fixer "breaks `///` doc comments inside fenced Rust listings".
The other 396 findings in that file are prose,
and the fixer clears them.

What it changes besides whitespace:
264 of the 274 copies keep the same prose word stream once the `///` and `//!` markers are folded away.
The other ten differ by a `>` and nothing else,
194 markers across the ten,
because the fixer adds the blockquote marker to each line it breaks inside a quotation.
Two of the ten open with quoted text:
`doc/planning/claude-code-bash-caller-timeout-cap.md` with the owner's words,
and `doc/audit/tech-recursive-file-watcher-for-garage-bisync-vet-2026-11-25-5b780144.targeted-evidence/watchexec.md`
with its stopped-run note.
The form of both changes and their words stay.

Rendered text:
the 212 Markdown copies were rendered with `pandoc --from=gfm --to=html5` before and after,
and no file's rendering differs,
with a positive control showing that a break inserted inside a fenced listing is seen.
The fixer's three recorded defects did not fire here:
two of the 212 files hold a `///` line inside a fence and 38 hold a URL inside a code span,
and neither changed,
and no file in the tree holds a pipe table,
because `markdown/no-pipe-tables` reports nothing in the same run.
That is a fact about this population and not a repair of the defects.
2026-11-28,
after the `0.5.2-alpha.25` run above:
the three defects were repaired before that run was made,
by `1aea3c84d2`,
`eae8b994b7` and `32cf800a91` (2026-11-07),
so the run found no shape they damage for the reason those guards exist,
not only because this population is free of such shapes;
"What became of the three behaviors" below names each commit and its control.
The `64` findings are the one thing that closure left:
the rule reported them and could not fix them,
and `cd9ead3f3c` (2026-11-28T17:47:11-05:00) reports none of them,
so `--fix` leaves that file with no finding of the rule at all.

The price is size:
the 274 files hold 206,847 lines before the fix and 239,450 after,
so the sweep adds 32,603 lines,
about one per finding it clears.

### The order that clears them

Each round is one folder,
cleared by `monochromatic-lint --fix <folder>` on a branch of its own,
against two checks a script can make:
the linter reports no finding of the rule on any file the round touched,
and every touched Markdown file renders as it did with `pandoc --from=gfm --to=html5`.
The order runs from the rounds nothing holds to the rounds a branch holds:

1. `doc/audit`,
   7,479 findings in 10 files,
   which no branch changes.
2. `doc/planning` minus eleven files,
   18,610 findings in 34,
   leaving out the ten files a branch changes and the one file the fixer cannot finish.
3. `doc/troubleshooting` minus eleven files,
   2,325 in 62.
4. `doc/decision` minus three files,
   437 in 23,
   which is also the round where the answer of 2026-11-10 governs:
   "form-only prose fixes,
   and moved-path notes only",
   and the render comparison is exactly that test.
5. `doc/research`,
   `doc/handover` and `doc/runbook` minus two files,
   312 in 11.
6. The 28 Markdown files of the other packages that no branch holds,
   773 findings,
   with each package's own `mise run` gates before its commit.
7. The 26 Rust files of those packages,
   167 findings in their doc comments,
   where the marker folding above is the extra check and the package's tests must pass.

Two rounds wait,
and neither waits for a person to read prose:

- `package/linter/monochromatic-lint`,
  3,114 findings in 42 files,
  waits because another round is in the fixer's own code,
  and six of its files are on branches as well.
- `.agents/skills`,
  78 findings in 2 files,
  waits for eight branches:
  `pi-as-subagent/SKILL.md` alone holds 74 of them and is changed by `feat/agent-branch-landing-cli`,
  three `feat/pi-shared-subagent-driver-*` branches,
  two `fix/pi-shared-subagent-driver-*` branches,
  `fix/git-policy-cli-issue-6293-*`
  and `fix/git-policy-cli-review-findings-worktree-trash-hand-over-round-231`.

One round needs an eye rather than a command,
and it is one file:
`doc/planning/cli-git-zfs-root-modes-in-the-one-wrapper-executable-design.md`,
whose 64 remaining findings sit in a quoted Rust listing.
Clearing them by hand means breaking a `///` line inside a fenced listing,
which is the fixer's own recorded defect,
so that round waits for the defect's repair,
or for the owner to say the quoted listing may be reflowed.
That is why the file is not in round 2.

### What a sweep of a held folder costs

Of the 328 branches on `origin`,
31 change at least one of the 274 files,
over 61 branch-and-file pairs and 43 distinct files,
and those 43 files hold 727 findings,
2.1% of the queue.
A sweep of a folder one of them holds makes that branch conflict at its next merge,
and the conflict is in the file the branch exists to change,
so its author must resolve text a robot rewrote,
and the branch's own version then arrives with unbroken wraps,
which dirties the file again and asks for a second sweep.
The rounds above therefore clear the files no branch touches first,
and each held file joins its folder's round in the week its branch lands or is deleted:
411 findings of `doc/planning`,
134 of `doc/troubleshooting`,
15 of `doc/decision`,
one of `doc/handover`,
three of `doc/runbook`,
two of `doc/agent`,
and 44 in eight package README files,
which is 610 findings in 35 files.
The `package/linter/monochromatic-lint` round holds its own 43,
and the skills round its 74.

Two things this leaves open.
The dates of the 31 branches run from 2026-10-05 to 2026-11-28,
and no record says a branch untouched for weeks still holds its files;
this round counted every branch on the remote and deleted none.
And the fixer breaks at every place it finds,
one clause per line,
which is tidier than some hand-wrapped prose here and less readable than other;
whether that is the house style is the owner's to say,
since MD1 asks for a break at a semantic boundary and not for the shortest line.

## Why nothing caught it

Four separate gaps each let the count grow,
and any one of them alone would have been enough.

### The commit policy runs one Markdown rule

The Git wrapper's `markdown/autofix` policy is configured in `monochromatic-git-policy-cli.config.jsonc`
as `["warn", { "rules": ["lfs-image-url"], "exclude": ["package/ssg/"] }]`.
In `package/git-policy/cli/src/native/config/config_schema.rs` the type `MarkdownRule` has one variant,
`LfsImageUrl`,
and `markdown_rule_from_name` accepts only `lfs-image-url`;
the configuration reader rejects any other name with "the shipped rule is \"lfs-image-url\"".
`0b49ae109e` wired the policy with the defaults `['monochromatic-lint']` and `['markdown/lfs-image-url']`,
so from the first day the commit path rewrote LFS image links and checked nothing else.
The policy's severity is `warn`,
and it covers staged Markdown only:
no commit path runs any Rust rule or any workflow shell rule.

### The CI step cannot run

`.github/workflows/advisory-core.yml` has a step `Static changed paths`
that runs `task-run lint:monochromatic-lint -- <changed .md, .mdx and .rs files>`.
Three facts make it empty:

- The binary is not installed.
  `.github/actions/repo-tools-setup/action.yml` installs `file-enforcer`,
  `mpm-shadow` and `cargo-shadow`,
  and the job installs nothing else that provides `monochromatic-lint`.
  In the four runs of the last 400 where the job ran with changed static files
  (run numbers 42349671262,
  42349787203,
  42350454505 and 42351528780,
  all on 2026-11-07),
  the step log says `task-run: line 1: monochromatic-lint: command not found`.
  The step has `continue-on-error: true`,
  so GitHub reports its `conclusion` as success
  and only its `outcome` as failure,
  which a later step turns into a failed run.
- The job almost never runs.
  The `gate` job admits at most 2 runs per minute,
  4 per hour and 8 per day,
  and skips the rest.
  Of the 400 most recent runs of the workflow (2026-11-04 to 2026-11-07),
  394 skipped the `advisory core` job.
- The workflow is advisory.
  Its summary says "results are advisory:
  no required checks and no branch-protection change",
  and pushes reach `main` straight from auto-push,
  so a red run arrives after the commit is already public.

### The full lint is a manual task

`mise run lint` is the only place that runs every rule together,
and nothing starts it.
The Rust closure check inside it runs Dylint once per Cargo package,
which is expensive:
on this machine a run restricted to one Rust file still took 89.65 seconds because it checked the file's whole package.
The measured cost of the Markdown rules is small:
`monochromatic-lint doc` over the documentation tree took 3.84 seconds.

### Ratchets are not enforced either

`.github/workflows/monochromatic-lint.config.jsonc` holds a ratchet per workflow
(the worst step each file may have,
"raising a number needs the repository owner's approval").
Two steps were over their file's limit on `main` at `b8e5bf3b0c`:
the version detection step of `cargo-publish.yml` (38 code lines against a ratchet of 37,
and four `&&` against three),
which commit `7c5b49ac23` (2026-11-07T09:55:37-05:00) introduced
(the same file at its parent commit passes,
checked with the ratchet configuration as it is now),
and the cli executable step of `npm-release.yml` (3 lines against the default of 2).
Nothing failed when they landed,
because the same gaps apply.

### Two linter behaviors that make a clean run harder

The fixer was run over every documentation family.
It is not a pure whitespace tool,
and these behaviors showed up in the files it was refused for:

- It breaks `///` doc comments inside fenced Rust listings,
  which adds `///` markers to quoted upstream source in troubleshooting records.
  `doc/handover/unified-linter-cutover.md` already recorded this as a case where "the new linter is wrong".
- It wraps a URL that sits inside a code span as `` `<https://example.com/`> ``,
  and `markdown/no-bare-urls` also reports a URL inside a code span.
- It converts a pipe table to an HTML table,
  which rule MD5 also forbids.

These belong in the linter package,
and are listed in the report of the branch that fixed the findings.

### What became of the three behaviors

Status:
written 2026-11-28 by the round that built a control for each of the three behaviors;
unapproved and non-final,
and the owner declares completion.

The passage above says where they belong and does not say whether they were closed.
All three are closed in the linter's own source,
each with a whole-invocation control that was committed red before its fix:
`e8fc88dd65` at 2026-11-07T14:59:24-05:00,
`package/linter/monochromatic-lint/src/run_command_whitespace_fix_tests.rs`.

- The `///` doc comments inside fenced Rust listings:
  `1aea3c84d2` (2026-11-07T15:09:21-05:00) withholds the line-break fix there,
  so no comment marker is written into a quotation,
  and `cd9ead3f3c` (2026-11-28T17:47:11-05:00) reports no finding of the rule there either,
  so a file holding a listing comes clean and a second run writes the same bytes.
- The URL that sits inside a code span:
  `eae8b994b7` (2026-11-07T15:09:20-05:00) offers no wrap when the link text holds a backtick,
  and a URL the parser read as a code span is no link at all,
  so neither `--fix` nor `--fix-content` wraps one.
- The pipe table:
  `32cf800a91` (2026-11-07T15:09:21-05:00) removed the HTML rewrite,
  and `markdown/no-pipe-tables` reports without a fix.

A fourth behavior of the same round,
a blockquote line break that added a `>` token,
is closed by `1507b0a483` (2026-11-07T15:09:21-05:00).

The rendered-text question was measured again on 2026-11-28,
on copies of the `3,638` files under `doc/` of the tree merged with `origin/main` at `1f2803e94d`,
and with the built `0.5.2-alpha.26`:
`monochromatic-lint --fix` changed `188` of them,
and `pandoc --from=gfm --to=html5` rendered all `188` identically before and after,
as did `pandoc --from=gfm --to=plain`;
a second `--fix` over the fixed copy changed no byte and left no finding of the rule.
`--fix-content` over a fresh copy changed the same `188` files,
and rendered `6` of them differently in HTML and `4` in plain text,
all from two content fixes of other rules:
`markdown/commands-show-output` deleting a prompt `$ ` from four prompt-only console blocks,
and `markdown/fenced-code-language` adding a language word to two fences.
Plain `--fix` applies neither,
which is the class split this page's option B asked for.

The inserted line's indent is the paragraph's own,
as the package README says:
a paragraph whose first continuation line is indented by one space gets lines that begin with one space,
and the rule accepts that shape,
so it is not a finding and this round swept none of it.
Counted 2026-11-28 with a script over every `doc/**/*.md` file and over `AGENTS.md`,
prose lines outside fenced blocks whose first column is a space and whose second is not:
`59,263` in `925` of the `2,813` Markdown files under `doc/`,
and `1,248` of the `1,997` lines of `AGENTS.md`
(counted inside fenced blocks as well,
`doc/` holds `61,145` such lines).

### What the rounds of 2026-11-28 cleared

Written 2026-11-28T18:50:08-05:00 by the coordinating session,
from the reports of the rounds,
each read whole before its branch was merged.
Unapproved and non-final.
The rounds' scratch folders expire;
the figures here and in each merge's commits are what stays.

Each round ran `--fix` by path on the files no open branch changes,
and checked every file four ways:
the rule reports nothing,
no other rule reports more,
the file renders byte for byte as before,
and its words are the same in the same order.
No file failed a check and none was restored.

- `doc/decision`:
  23 files,
  437 findings,
  merged as `bb6c66e5a9`.
  Three files an open branch changes are left,
  with 15 findings.
- `doc/audit`:
  10 files,
  7,479 findings,
  merged as `eef051cf0b`.
  Nothing is left.
- `doc/planning`:
  33 files,
  18,605 findings,
  merged as `eb63177459`.
  Twelve files are left with 876 findings:
  ten an open branch changes,
  the quoted Rust listing of the root modes design,
  and one a round beside it was editing.
  The fixer added 164 quotation markers in six files;
  rendering did not change.
- `doc/research`,
  `doc/handover` and `doc/runbook`:
  11 files,
  312 findings,
  merged as `4bc5a13a58`.
  Two files an open branch changes are left,
  with 4 findings.
- `doc/troubleshooting`:
  61 files,
  2,324 findings,
  merged as `b844837a72`.
  Eleven files an open branch changes are left,
  with 134 findings.
- The Markdown files of packages:
  26 files,
  772 findings,
  merged as `60c5f6e564`.
  Ten files an open branch changes are left,
  with 45 findings,
  and `package/monorepo-task/core-exec/README.md` with one.
- The Rust doc comments of packages:
  22 files,
  153 findings,
  merged as `106838562e`.
  The four files of `package/git-policy/cli.fuzz` are left,
  with 14 findings,
  because that crate does not compile on `main`.
- The linter's own package is left to its rounds:
  3,114 findings in 42 files,
  344 of them in Rust files.

The fixer's round merged as `c7f2eda61b`:
the rule now reports nothing inside a fenced listing,
which takes the root modes design's findings away without a fix.
That is the round's pick,
with the owner's veto open.

Still unanswered,
and raised by every one of these rounds:
whether one clause on a line,
which is where the fixer breaks,
is the house style.

### The class of a line break at no boundary is built and on

Written 2026-11-28T20:01:07-05:00.
Unapproved and non-final.
The rule `markdown/semantic-line-breaks-at-no-boundary` merged as `09262944ec`,
was released in `monochromatic-lint` `0.5.2-alpha.28`,
and is on at `warn` in `monochromatic-lint.config.jsonc` since `1ac93e0b0f`.
Between the merge and that commit the two configuration entries were held back (`d744fe7069`),
because a linter that predates a rule refuses a configuration that names it.
At `warn` the class changes no exit status,
and `--quiet` leaves its findings out.
The round that built it measured,
over the whole tree:
132,228 findings in 7,733 files,
about 58 MiB of output,
and 2.78 to 3.11 times the time of the same program with the class off.
It attached no fix until 2026-12-15;
"The whole tree of Markdown files,
swept on 2026-12-15" says what the fix is.
Open for the owner,
in `doc/handover/questions-for-the-owner.md` once the evening's picks are moved there:
whether that much output for a whole run is usable or a cap is wanted,
and which round works the older rule's remaining queue.

### The whole tree of Markdown files, swept on 2026-12-15

Written 2026-12-15T09:54:44-05:00 by the session that ran it,
on the owner's words of that day:

```text
There are many many md linting issues across the whole repo. Fix them.
```

The owner chose to land it on 2026-12-15.
It is the second and the third round of
`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`,
"The rounds that build the class",
and it leans on two picks of that page whose veto is open:
the join keeps the host line's bound (decision 3),
and the first repair covers the whole tree in one round (decision 8).

At `0159b734a0` the installed `0.5.2-alpha.32` reported 121,386 findings in the tracked Markdown and MDX files:
103,551 breaks at no boundary,
17,779 of `markdown/semantic-line-breaks`
(17,748 of them the one-space indent that rule reports since `0.5.2-alpha.32`),
and 55 of `rust/require-rustdoc` in fenced Rust.
One more finding carried a Unicode line separator in its message and was not split by rule.

What cleared them:

- Plain `--fix` over 1,260 files took the indent off and added the missing breaks.
- `--fix-content`,
  which joins a break at no boundary since this round,
  over 3,138 files.
- Two blocks of `monochromatic-lint.config.jsonc`,
  by the owner's rule for text that must not change
  (`doc/decision/owner-answers-of-2026-12-15-on-the-markdown-lint-sweep.md`):
  61 breaks in quoted doc comments and 55 missing rustdocs in quoted Rust are no findings any more,
  in the files the blocks name and nowhere else.
  One more break stood in an example of our own and was joined by hand.

Every changed file was compared with its text before the pass,
by its `pandoc --from=gfm --to=html5` rendering and by its word stream.
The MDX files were compared by what the site's own `@mdx-js/mdx` compiles them to.
The comparison was first shown to see a lost hard break,
a flattened list,
a line joined inside a fence and one changed word.
One file differs,
on purpose:
`doc/decision/translation-repair-work-titles-established-vocabulary.md` held a break between two Chinese words,
and the join writes no space there,
which is how the quotation stood when `7c54d346bd` first recorded it.
A second run of either fixer changes nothing,
and no joined line reaches 120 characters.

What is left,
and why:

- Ten files with 332 findings of the first count were left out at first,
  because a branch younger than two weeks changes the same lines.
  The owner ended that the same day
  (`doc/decision/owner-answers-of-2026-12-15-on-the-markdown-lint-sweep.md`,
  "Files other branches change"),
  and they were swept with the same two passes and the same comparison.
- `doc/planning/agents-md-optimization.md`,
  whose text holds retired rule codes the `security/forbidden-strings` policy refuses,
  so no commit may touch that file as it stands.
- Nothing in the doc comments of Rust files:
  the 28,432 findings of the same two rules in 4,622 files were cleared next,
  as the section "The doc comments of Rust files,
  swept on 2026-12-15" says.

A citation of the form `file.md:LINE` into a swept file may now name another line,
because the joins took out about a hundred thousand line endings.
None was rewritten but the three that `lint:forced-removal-record-amendments` holds to exact lines,
in that task and in the record it checks:
a citation that also quotes its text still finds it.
That task still reports the six problems it reported before the sweep,
because the source folder it names was renamed.

### The doc comments of Rust files, swept on 2026-12-15

Written by the session that ran it.
The owner chose it as "Sweep them next",
and then had the files other branches change swept as well
(`doc/decision/owner-answers-of-2026-12-15-on-the-markdown-lint-sweep.md`).

The same two passes ran over all 4,622 files in 43 packages,
and no finding of either rule is left in a Rust file.
Each file was compared with its text before:
every line that is no doc comment is the same and in the same order,
and the doc comments keep their words and their `pandoc` rendering.
One file,
`package/zfs/request-to-openzfs-kernel-device.fuzz/fuzz_targets/nvlist_codec.rs`,
holds its text in a `/*!` block the comparison does not read,
and its change was read by eye.

Each package got one commit,
after its own tests.
Forty passed,
the container gate of `package/git-policy/cli` with its 14,047 tests among them;
for three of them,
`package/forbidden-strings/cli.fuzz`,
`package/forbidden-strings/core.bench` and `package/zfs/request-to-openzfs-kernel-device.fuzz`,
that was a compile and no test.
Three could not run their tests here,
with the change or without it:

- `package/music-player/android-app` compiles for Android only,
  and its cross-compile for both ABIs passes.
- `package/ide/app`'s test container could not fetch `helix-core` from Git.
  Run on the host without the container's language files,
  771 tests pass and 56 fail,
  the same 56 with the change and without it.
- `package/linter/monochromatic-lint-closure` does not compile:
  `dylint_linting` 6.6.0 does not match the `declare_lint` macro of the nightly of 2026-12-15
  (`doc/troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md`).
  Its three files rest on the comparison alone.

## Options

Each option is a separate choice,
and combinations are reachable.

### Option A: the commit policy runs every Markdown rule as a check

`markdown/autofix` gains the other Markdown rules in its `rules` list,
at `error` severity,
in report-only form.
A commit that stages a Markdown file with a finding is refused with the finding's text,
and the author runs `mise run format:monochromatic-lint -- <paths>` to fix it.

Pros:

- The finding is reported at the moment of decision,
  on the files being committed,
  in the same tool that already runs.
- It never rewrites a commit's content on its own,
  so a fixer defect cannot silently change a record.
- Markdown rules are cheap,
  as measured above.

Cons:

- It needs a change to `package/git-policy/cli`,
  which other branches are changing.
- It does not cover Rust or workflow shell steps,
  because the policy sees Markdown only.
- A commit made with `--no-enforce-markdown/autofix`,
  a web edit or another clone still gets through.

### Option B: the commit policy applies the fixer to staged Markdown

Same place as option A,
but the policy runs the fixer on the staged files,
as it does for `lfs-image-url` today.

Pros:

- The author does nothing:
  the commit already contains the fixed text.
- It is the shortest path from the owner's "asap" to a clean tree.

Cons:

- The fixer changed rendered text in 58 of the 498 files it changed in the documentation families,
  so a blind apply would rewrite records that the owner treats as quoted evidence,
  with no proof step.
- The proof used here needs `pandoc`,
  which the wrapper does not embed.
- It has option A's reach limits and option A's package cost.

### Option C: a required CI workflow runs the whole linter

A new workflow `monochromatic-lint.yml` (or a repaired `advisory-core.yml` step) installs the pinned `monochromatic-lint`
from `toolchain.lock.json` the way `repo-tools-setup` installs the other tools,
and runs `monochromatic-lint` over the whole tree on every push and pull request,
outside the advisory run budget,
with the closure check included or run by a second job.
The owner marks it required in branch protection.

Pros:

- It is the only option that covers Rust rules,
  workflow shell rules and every way around the commit wrapper.
- A whole-tree run keeps the guarantee that the count is zero,
  not only that changed files are clean.
- It repairs a gap that exists today:
  the current step cannot start.

Cons:

- It detects after a push,
  because auto-push puts commits on `main` before CI runs;
  only the required status check on pull requests prevents.
- The closure check needs every package's dependencies and costs minutes,
  so the job needs a measured time limit.
- Marking a check required is the owner's branch-protection setting,
  which no file in the repository can set.

### Option D: a daily run that opens an issue

The daily update the repository already schedules (`feat/monorepo-task-daily-update-opens-fix-forward-issues`)
runs the whole linter and opens or updates one issue with the finding counts by rule.

Pros:

- No friction for authors,
  and it reuses the issue mechanism that is being built.
- It measures the count over time.

Cons:

- Findings stay for up to a day,
  which does not meet "asap".
- It depends on the daily update branch landing first.

### Option E: only repair the existing advisory step

Install the binary in `advisory-core.yml` and leave everything else as it is.

Pros:

- The smallest change,
  and it removes a step that fails whenever it runs.

Cons:

- The job still skips nearly every run,
  and the check stays advisory.
- It checks changed files only,
  so a file that becomes dirty without being touched is never seen.

From lines 39013 to 39013 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

`doc/decision` 1,785 (answered on 2026-11-10:
form-only prose fixes,
and moved-path notes only);

## Ranking

Ranking:
A > C > B > D > E,
because:

- A over C:
  A reports at the commit,
  where the author can fix it in the same minute,
  and C reports after the commit is public;
  C is still the only option that reaches Rust and workflow shell rules,
  so it follows directly.
- C over B:
  C needs no change to a package under active work and covers more rules,
  while B would rewrite quoted records without a proof step until the fixer defects under
  Two linter behaviors that make a clean run harder are fixed in the linter.
- B over D:
  B at least puts a fixed file into the commit,
  while D only counts what is already wrong.
- D over E:
  D adds a whole-tree measurement and an issue to act on,
  while E leaves a mostly skipped advisory check.

"A,
then C" is reachable and is the recommendation:
A closes the Markdown gap at the commit,
which is where almost the whole original count was,
and C closes the Rust,
workflow and bypass gaps.
Option B becomes worth reconsidering after the linter stops changing quoted rustdoc,
code spans and pipe tables.
On 2026-11-28 it has stopped;
the commits and the measurement are under "What became of the three behaviors".

## Open questions for the owner

- Whether the whole-tree run in option C includes the closure check in the required job or in a second,
  slower job.
- Whether the required check's name goes into branch protection,
  which only the owner can set.
- Whether the fuzz seeds under `package/linter/monochromatic-lint.fuzz/seed/` get an ignore entry:
  they hold rule violations on purpose,
  and four findings stay until the owner approves one (rule LN7).
