# The four reports of 2026-12-04 that a decision or a round's merge rested on have a home in the repository's records

Unapproved and non-final:
the owner declares completion.
Written by the docs run of 2026-12-07T17:06:52-05:00,
on branch
`docs/git-policy-cli-the-four-reports-of-2026-12-04-that-a-decision-or-a-merge-rests-on-move-into-the-records`,
in worktree
`.claude/worktrees/pi-git-policy-cli-the-four-reports-of-2026-12-04-that-a-decision-or-a-merge-rests-on-move-into-the-records`.

The work rests on `main`'s `a959a11fc6`
(`docs(*): the CloudFront mirror records name the S3 origin of 2026-12-04 and re-measure their DNS`,
committed 2026-12-07T16:58:45-05:00),
and the branch merged `origin/main` three times,
the last at `6223d628f3` in `aca5eba057`.

The docs round of 2026-12-04 (`69b90c2f87`,
merged 2026-12-04T01:45:01-05:00) copied 43 files of the coordinating session's scratch folder
`kept-survey-tables-2026-12-02` into the repository,
left four reports of the same folder out because they were written while it read the folder,
and named two of them in its section "What is not here,
and what is open",
so a later run could carry them.
This is that run.
It read each of the four whole,
decided for each whether the repository keeps it,
and copied the ones it keeps beside the page their subject belongs to.
No finding was changed.

## Each of the four: what it is, who reads it, and what was decided

All four stood only in the coordinating session's scratch folder `kept-survey-tables-2026-12-02`:
`find <the account's scratch tree> -maxdepth 3 -name '<each name>'` named that folder and no other,
and rule `SXD` is why that is not a home:
scratch under the home folder expires a day after a file's last change
(`doc/decision/scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md`,
section "Who keeps what lasts").

### The survey of issue 574's candidate word lists: moved

`survey-of-issue-574-candidate-word-lists-report.md`,
185 lines,
is the report of a read-only survey round of 2026-12-02
that measured every word list the name check of issue 574 could carry:
each list's licence and size read from that list's own page or package record,
and the false flags,
misses and allowlist over the 3,058 names this repository's own branches,
merge subjects and worktrees hold.

Who reads it:
the owner,
who was asked in its own last section which of the lists the check should hold,
and the round that writes the check once he answers,
because the readings are the only record of what each list costs
(15.8,
22.0 and 85.0 percent false flags over the names this repository already has,
and 146 words plus 150 identifiers of allowlist for the best of them).

Decided:
**it moves**,
to `package/git-policy/cli/doc/survey-of-issue-574-candidate-word-lists-report.txt`,
beside that package's other second-pass reads and surveys,
because the name check is a policy of the wrapper.

The owner's answer of 2026-12-04 set the subject aside for now
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "Issue 574:
the name policy judges a name by its structure,
with the repetition test left out":
"No piece is matched against words,
so there is no word list,
no allowlist and nothing for a stamp rule to pass."),
and that is a reason to keep the readings and not a reason to drop them:
if the owner ever asks for a word list,
the measurements are what the answer would rest on,
and no record of the repository holds them.

### The briefs for the cost-dismissal hook's bounded read: moved

`briefs-written-for-the-cost-dismissal-hook-and-a-cap-on-every-hook-report-2026-12-04.md`,
263 lines,
is the report of the survey round of 2026-12-03
that measured what the cost-dismissal hook's read of its shadow log costs
and wrote six briefs:
the dedup read bounded to the log's tail,
the Pi extension's seed bounded the same way,
bounds on two other hooks' reads,
a record of what writes the log and what it costs,
and the turn-on over the bounded reads.
Its numbers are the ones every later reading of that hook quotes:
a peak of 846.1 MiB and 0.65 s on a 318 MB log,
0.65 against 45 ms on a 2,000-line log,
a log of 318,906,348 bytes with 99.53 percent of it in records that carry no hit,
and the 512-record window.

Who reads it:
the owner,
who was left one question by it and by the incident page
("May a hook of this plugin that runs past a cap be ended,
and by whom?"),
and the round that bounds the read,
because brief 1's four figures and the two-arm measurement are its brief.

Decided:
**it moves**,
to
`package/claude-code-plugin/source/doc/briefs-written-for-the-cost-dismissal-hook-and-a-cap-on-every-hook-report-2026-12-04.txt`,
because the writer,
`src/handler/cost-dismissal/shadow-record.ts` and the 512-record window are that package's code.
That folder did not exist and this run made it,
with a `README.md` beside the report saying what the folder holds.

### The briefs for issue 6893's round tools: moved

`briefs-written-for-moving-the-round-tools-into-the-driver-package-issue-6893-report-2026-12-04.md`,
370 lines,
is the report of the survey round of 2026-12-03
that read what `main` held for each of the nine Python tools and two shell files
the coordinating session ran out of a scratch folder,
said for each whether the package already met it,
and wrote seven briefs for what it did not.
It is also the record of three decisions a session takes about that queue:
the writer pool's ceiling of twenty rounds running,
the two-letter machine prefix the package must hand out,
and whether a briefs file becomes prompts and batch lists through a command.
Its last sections say which three tools `main` already met
(`resume-one-ended-round-with-a-note-from-the-session`,
`brief-a-wrapper-round-from-a-kept-prompt` in part,
and `wait-until-a-held-batch-has-waited-past-one-pass`),
which is why three of the eleven got no brief at all.

Who reads it:
the session that queues the rounds of issue 6893 and the switching of its own units,
and the round that adds the queue command (brief 5),
because the waits between the seven briefs and the reason each exists are here.

Decided:
**it moves**,
to
`package/pi-shared/subagent-driver/doc/briefs-written-for-moving-the-round-tools-into-the-driver-package-issue-6893-report-2026-12-04.txt`,
beside `the-round-that-answers-issue-6893-the-round-tools-become-commands-of-the-package-2026-12-02.md`,
which is the page of the round its briefs fed.

### The briefs for the open issues no round had taken: moved

`briefs-written-for-the-open-issues-no-round-had-taken-report-2026-12-04.md`,
207 lines,
is the report of the survey round of 2026-12-03
that took every open issue of the wrapper,
the driver and the Pi plugins
that no round had taken since the routing of 2026-12-02,
wrote two briefs,
and gave every piece of work that got no brief a verdict and a reason:
a round is running or finished for it,
`main` already meets it,
one stated sentence and never a round,
a decision of the owner is owed,
or left out by its brief.
Its verdicts are the reading the routing's own successors rest on,
and its one-stated-sentence list names the five sentences that were owed and to which page.

Who reads it:
the session that sizes the open issues after the merges of 2026-12-02 and 2026-12-03,
and the owner,
for the eleven issues its section "A decision of the owner is owed,
so one sentence and no brief" holds,
because what survives the roughly fifty rounds that merged that day is small,
and the sizing rule `SZ1` to `SZ3` sends most of it to a sentence or to him.

Decided:
**it moves**,
to
`doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/briefs-written-for-the-open-issues-no-round-had-taken-report-2026-12-04.txt`,
the evidence folder of the routing its subject follows,
whose `README.md` gained the line saying that this file is the routing of 2026-12-04
and not of that page's day.

### None of the four stays out

Each of the four is a report and none is a rendering,
a working file whose content lives on in the merges it fed,
or a raw log whose facts a record already states:
the page's three kinds that stay out
("Two renderings,
neither kept",
"Nine briefs files,
none kept",
and the log entries of "Twelve logs,
eight kept") are not any of them.
The `.json` briefs files beside each report **stay out**,
because the page's section "Nine briefs files,
none kept" decides that:
each brief in one became the prompt of a round,
and what those rounds did is in their merges,
so a briefs file is not a second record of it.
The four `.json` briefs files here are
`briefs-written-for-the-cost-dismissal-hook-and-a-cap-on-every-hook-2026-12-04.json`,
`briefs-written-for-moving-the-round-tools-into-the-driver-package-issue-6893-2026-12-04.json`
with its `-as-delivered-` copy and its `.names.txt` letter list,
and `briefs-written-for-the-open-issues-no-round-had-taken-2026-12-04.json`.

## What was replaced for publication, by kind and count, never by value

The repository is public,
so each moved file was brought to what a branch may hold
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
"Committing",
and `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"A destroyed machine's label may stay in evidence").
No finding,
no count,
no quotation and no heading was changed.
Six values were replaced,
in all four files,
and they are of one kind:

- **Six paths under the home folder and outside the repository** became plain words
  for what each named:
  one in the survey of issue 574 (its run's scratch `keep/` folder),
  two in the cost-dismissal report (a folder of earlier batches under the account's scratch tree,
  and the scratch tree itself in the sentence about one `/tmp` render),
  one in the round-tools report (the scratch tree,
  inside a quoted sentence this run's own words escaped),
  and two in the open-issues report (a probe folder inside its run's scratch folder,
  and the scratch folder itself).
  Each named a folder of the home folder and none named a repository path,
  so none became a repository path;
  each became plain words,
  as the batch of 2026-12-04 did with the same kind.

The run of 2026-12-19 found one further `/home/` worktree path in the survey of issue 574
and masked it as `@{HOME}`.

Two of those replacements landed on a line that then stood over the prose rule's length,
so **one line break moved** in the cost-dismissal report
(the `/tmp` sentence's) and one more in the open-issues report,
where a break already stood at the same place and was re-cut one word later.
That is the only change of shape;
the reports keep the line counts they had
(measured:
185,
263,
370 and 207 before and after,
by `wc --lines` over each source and each copy).

What was **not** touched:
the two-letter machine prefixes the round-tools report quotes
(`xb` and `up`,
both of which the handover and the driver's README already carry),
the full 40-hex commit ids and the 10-hex abbreviations,
the `${HOME}/temp/agent` in the one quotation of the project's own rules,
and every `keep/...` reference,
which names a file of the run's own scratch folder by a relative path,
as the batch of 2026-12-04 left the same kind.

Measured,
over the four sources and over the four copies:

- this machine's host name,
  its `/etc/machine-id` and its boot id
  (`/proc/sys/kernel/random/boot_id`):
  0 lines in each source and 0 in each copy;
- the shapes of an address,
  a UUID and a key:
  `rg -e '\b[0-9]{1,3}(\.[0-9]{1,3}){3}\b'`,
  `rg -e '[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}'`
  and `rg -e 'sk-[A-Za-z0-9]{10,}|ghp_[A-Za-z0-9]{10,}|AGE-SECRET-KEY|BEGIN [A-Z ]*PRIVATE KEY'`:
  no line in any of the four;
- the one 32-hex-and-longer run in the four is the report's own `main` commit
  `aac197c6b8bb3166ca9ee0630ee7433761babec5`,
  which the repository holds;
- no provider's identifier,
  project or account:
  the only provider words are the two names of providers a run may rent from,
  in a sentence saying no call went to either.

`mise run //package/mvm/cli:scan:branch` was **not** run:
with no listing handed to it,
it asks a provider's backend which machines are alive,
and this run may call no provider's API
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
the machine-label rule).
So the one class a live listing alone answers,
the label of a machine that stands,
rests here on a reading:
no file this run wrote or moved names a machine,
and the two prefixes the round-tools report quotes are on `main` already
(`package/pi-shared/subagent-driver/README.md`,
and the handover).

## The four searches, before and after

Run from this worktree's root,
each as `rg --fixed-strings --count-matches '<name>' doc package .agents .github`.

Before the work (on `main` `a959a11fc6`,
with the four reports still in scratch):

- `survey-of-issue-574-candidate-word-lists-report`:
  **no line**,
  exit 1.
- `briefs-written-for-the-cost-dismissal-hook-and-a-cap-on-every-hook-report-2026-12-04`:
  **no line**,
  exit 1.
- `briefs-written-for-moving-the-round-tools-into-the-driver-package-issue-6893-report-2026-12-04`:
  one line,
  `doc/planning/the-kept-survey-tables-gate-reads-and-reports-of-2026-12-02-and-2026-12-03-moved-into-the-records.md:1`,
  which is the page's sentence naming it as not here.
- `briefs-written-for-the-open-issues-no-round-had-taken-report-2026-12-04`:
  the same page,
  one line,
  the same reason.

After the work,
which is the branch tip:

- `survey-of-issue-574-candidate-word-lists-report`:
  `doc/planning/the-four-reports-of-2026-12-04-that-a-decision-or-a-merge-rests-on-moved-into-the-records.md:7`,
  the lines of this page that name the file and the path it stands at.
- `briefs-written-for-the-cost-dismissal-hook-and-a-cap-on-every-hook-report-2026-12-04`:
  `doc/planning/the-four-reports-of-2026-12-04-that-a-decision-or-a-merge-rests-on-moved-into-the-records.md:7`,
  and `package/claude-code-plugin/source/doc/README.md:1`,
  the index of the folder that holds it.
- `briefs-written-for-moving-the-round-tools-into-the-driver-package-issue-6893-report-2026-12-04`:
  `doc/planning/the-kept-survey-tables-gate-reads-and-reports-of-2026-12-02-and-2026-12-03-moved-into-the-records.md:2`,
  which is its line in that section plus the `.txt` path it now names,
  and this page,
  7 lines.
- `briefs-written-for-the-open-issues-no-round-had-taken-report-2026-12-04`:
  the kept batch's page,
  2 lines,
  `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/README.md:1`,
  the folder index that names it,
  and this page,
  8 lines.

The command reads file contents and not file names,
so it answers the records that name each file and never the moved file itself.
Each moved file is in the tree,
measured by `git ls-files` over the four paths it now stands at,
which names all four.

The survey's name answered nothing on `main` because no file of the repository named it;
this page is the record that names it now,
and it stands on the branch and not on `main` until the branch merges.

## `sha256sum` and `diff` of each moved file against its source

The copies were byte for byte what the folder holds before any edit,
measured by comparing `sha256sum` of each source with `sha256sum` of its copy
(0 differing lines each,
by `diff | rg -c '^[<>]'`).
After the replacements above,
`diff <source> <the copy>` names only the lines of this table,
and `diff ... | rg -c '^[<>]'` counts them:

- the survey of issue 574:
  `97a157b603bc7e55...` became `f6e062854cb179a0...`,
  2 differing lines,
  one replacement (`17c17`);
- the cost-dismissal report:
  `ff10e5a92a656aec...` became `6fd7bf1e66e1bb80...`,
  6 differing lines,
  two replacements and one re-cut break
  (`238c238` and `261,262c261,262`);
- the round-tools report:
  `e877d117f05ab166...` became `70cd605b6e30f720...`,
  2 differing lines,
  one replacement (`191c191`);
- the open-issues report:
  `cb6b6e6c3c26dbcb...` became `666ad902e209d157...`,
  6 differing lines,
  two replacements and one re-cut break
  (`187,188c187,188` and `198c198`).

Sixteen differing lines in all,
of which six carry a replaced value
and ten are the two halves of the two re-cut breaks.
The whole of it is in the run's kept log `sha256sum-and-diff-of-the-four.txt`.

## Where each moved file stands, and the counts

The lines a repository document may not hold in a table are listed here instead:

- `survey-of-issue-574-candidate-word-lists-report.md` (185 lines)
  is `package/git-policy/cli/doc/survey-of-issue-574-candidate-word-lists-report.txt`,
  1 replaced value,
  2 differing lines.
- `briefs-written-for-the-cost-dismissal-hook-and-a-cap-on-every-hook-report-2026-12-04.md` (263 lines)
  is `package/claude-code-plugin/source/doc/briefs-written-for-the-cost-dismissal-hook-and-a-cap-on-every-hook-report-2026-12-04.txt`,
  2 replaced values,
  6 differing lines.
- `briefs-written-for-moving-the-round-tools-into-the-driver-package-issue-6893-report-2026-12-04.md` (370 lines)
  is `package/pi-shared/subagent-driver/doc/briefs-written-for-moving-the-round-tools-into-the-driver-package-issue-6893-report-2026-12-04.txt`,
  1 replaced value,
  2 differing lines.
- `briefs-written-for-the-open-issues-no-round-had-taken-report-2026-12-04.md` (207 lines)
  is `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/briefs-written-for-the-open-issues-no-round-had-taken-report-2026-12-04.txt`,
  2 replaced values,
  6 differing lines.

Each is `.txt` because it fails the repository's prose rule,
and the linter decided that rather than this run:
one run of `monochromatic-lint` over the four files under their `.md` names
(after the copy,
before the replacements)
found 1,110 `markdown/semantic-line-breaks` errors and 2 `markdown/semantic-line-breaks-at-no-boundary` warnings,
280 in the open-issues report,
327 in the cost-dismissal report,
246 in the survey and 259 in the round-tools report,
and exits 1;
the same run over the four under their `.txt` names exits 0 and prints no finding.
A probe measured why:
a two-line `probe.md` under this worktree's configuration answers
`markdown/no-pipe-tables` and `markdown/semantic-line-breaks` and exits 1,
and the same bytes named `probe.txt` answer nothing and exit 0,
so the linter reads no `.txt` file at all.
Keeping a file as `.txt` therefore keeps the text its round wrote
and takes it out of the prose rule's reach,
which is what the batch of 2026-12-04 did with its twenty-two `.txt` files.

## The records this run wrote, and the words it added

- `package/claude-code-plugin/source/doc/README.md`,
  new:
  the index of the folder this run made.
  It says what the one file is,
  who reads it,
  why it is a `.txt`,
  what is not here (the briefs file and the round's own measurements and logs),
  and one thing a reader would otherwise get wrong:
  the report describes 2026-12-03,
  and the read it asks to be bounded is bounded on `main` now
  (`readRecordedKeys` reads the log's tail within `SHADOW_TAIL_BYTES`).
- `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/README.md`,
  one paragraph added:
  "One file here is the routing of 2026-12-04 and not of that page's day:
  `briefs-written-for-the-open-issues-no-round-had-taken-report-2026-12-04.txt`,
  the report of the briefs round that took the open issues no round had taken since that routing,
  with a verdict for each piece of work it left,
  copied here by the docs run of 2026-12-07."
- `doc/planning/the-kept-survey-tables-gate-reads-and-reports-of-2026-12-02-and-2026-12-03-moved-into-the-records.md`,
  one bullet of its section "What is not here,
  and what is open":
  the sentence that listed the open-issues report and the round-tools report among the files that are not here
  now gives each report's repository path,
  says that its briefs files and queueing log are still not here,
  and the sentence that left the choice to the session says which run carried both.
  Nothing else in that section changed,
  the briefs files and queueing logs it lists stand as they were,
  and the three pointers in the handover are still open.
  The run of 2026-12-19 mended those three pointers in the handover's archive
  `doc/audit/cli-git-work-log-2026-11-27.md`,
  naming the repository copies and saying the scratch folder is gone.

## The linter, and each render

`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint`,
run from the worktree's root in a `systemd-run --user --scope --slice=agent-work.slice`:

- `package/git-policy/cli/doc/survey-of-issue-574-candidate-word-lists-report.txt`:
  exit 0,
  no finding.
- `package/claude-code-plugin/source/doc/briefs-written-for-the-cost-dismissal-hook-and-a-cap-on-every-hook-report-2026-12-04.txt`:
  exit 0,
  no finding.
- `package/pi-shared/subagent-driver/doc/briefs-written-for-moving-the-round-tools-into-the-driver-package-issue-6893-report-2026-12-04.txt`:
  exit 0,
  no finding.
- `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/briefs-written-for-the-open-issues-no-round-had-taken-report-2026-12-04.txt`:
  exit 0,
  no finding.
- `package/claude-code-plugin/source/doc/README.md`:
  exit 0,
  no finding.
- `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/README.md`:
  exit 0,
  no finding.
- `doc/planning/the-kept-survey-tables-gate-reads-and-reports-of-2026-12-02-and-2026-12-03-moved-into-the-records.md`:
  exit 0 before the edit and exit 0 after it.
  One intermediate run named two warnings and no error,
  `markdown/semantic-line-breaks-at-no-boundary` at the two places where a
  backticked name stood alone on a line before the word "stands",
  and the wording was changed to cut the break at a comma instead of silencing the rule;
  the run after that change,
  with those two findings mended,
  printed nothing and exited 0.
- `doc/planning/the-four-reports-of-2026-12-04-that-a-decision-or-a-merge-rests-on-moved-into-the-records.md`,
  this page:
  the run before it was brought to the rule exited 1.
  It printed 142 errors of `markdown/semantic-line-breaks`,
  and 15 warnings of `markdown/semantic-line-breaks-at-no-boundary`.
  Its own `--fix` rewrapped the file at the break points the rule names,
  and it changed whitespace only.
  Whitespace removed from both texts leaves them equal,
  but for the two passages this run reworded afterwards.
  The run after that printed nothing and exited 0.

Rendered once each with `pandoc --from=gfm --to=html5` and read:

- both `README.md` files,
  and the two pages.
  No pandoc warning,
  no `**` and no backtick left literal in the prose,
  every heading rendered as a heading and no table rendered,
  and the kept batch's section "What is not here,
  and what is open" reads as the list that names where the two reports stand.

## What this run chose that the brief did not decide

- **Each moved file is a `.txt`,
  not a `.md`.**
  The brief leaves the choice to the linter,
  and the linter cannot tell them apart from a `.md` copy:
  every one of the four fails `markdown/semantic-line-breaks` on its own text,
  which this run may not rewrite without changing the text its round wrote.
  The way not taken:
  keeping four `.md` files that fail the linter,
  as no batch of this repository has.
- **The open-issues report and the survey keep their `.md` names inside their `.txt` names**,
  so a reader who has the report's old name finds the file.
  The way not taken:
  renaming them as the 2026-12-04 batch renamed one drafted question,
  which would break the four searches the brief names.
- **This report stands in `doc/planning/` as well as in the run's `keep/`.**
  `keep/` is deleted when the run ends and expires a day after its last change,
  and rule `SXD` sends a lasting record into the branch.
  The docs round of 2026-12-04 committed its own report the same way.
  The way not taken:
  leaving it in `keep/` only,
  which would leave no file of the repository naming the survey of issue 574 at all,
  and would make the survey's own name answer nothing after the run.
- **The plugin package's doc folder got a `README.md`.**
  The brief asks for one,
  and says the 2026-12-04 round did the same for `package/claude-cpu-cap/daemon/doc/`;
  that round made the folder and put no index in it,
  measured by `git diff --name-only --diff-filter=A 69b90c2f87^1 69b90c2f87 | rg -i readme`,
  which names the two `doc/planning/` evidence folders' indexes and neither package's.
  The index is written anyway,
  because a folder holding one report and no index is what the brief asks to avoid.
- **The routing folder's index got a paragraph rather than a bare line.**
  The brief asks for "one line";
  the file's own shape puts each file it lists on a line of its own with what it is,
  and one sentence naming the file,
  its date and the run that copied it is one item in that shape.
  The way not taken:
  a single line with no name in it,
  which no reader could act on.
- **No `Closes #<number>` line.**
  No issue is this round's;
  the four reports serve decisions and rounds that other issues already name.
- **No test,
  build or container was run.**
  Nothing here is code:
  the change is five prose files and three Markdown records,
  so the controls are searches,
  `sha256sum`,
  `diff`,
  the linter and the renderer,
  and the brief asks for exactly these.

## What could not be judged by reading

- **Whether a word list will ever be asked for again.**
  The owner's answer of 2026-12-04 sets the subject aside,
  and no record says whether it is set aside for good.
  What would settle it:
  his word,
  in a decision record.
- **Whether the checks passed in this worktree are `main`'s checks on the merged tree.**
  `origin/main` moved 231 commits while this run worked,
  78 of them merges,
  and the branch merged it three times,
  the last in `aca5eba057`;
  none of those 231 commits touches a file this run wrote or moved,
  measured by `git log --oneline a959a11fc6..origin/main` over the seven paths,
  which answers nothing;
  the linter run and the renders above were taken again on the merged tree and give the same answers,
  but nothing here was built,
  because nothing here is code.
  Nobody builds the merged tree.
- **Whether the four reports are what their rounds would now write.**
  Two of their subjects have moved since:
  the cost-dismissal read is bounded on `main` now,
  and issue 6893's round merged as `45152af77e`.
  Each report is the record of what its round read and wrote on its day,
  and this run changed no finding in one,
  so a reader who wants the state of today reads the package,
  not the report.
  The plugin folder's index says so for its report;
  the other three reports say what tree and what commit they were read at,
  in their own first lines.

## The machine, when this run ended

- No process,
  unit,
  container or guest of this run is left running.
  Its commands were `rg`,
  `find`,
  `diff`,
  `sha256sum`,
  `wc`,
  `awk`,
  `cp`,
  `mv`,
  `git`,
  `pandoc` and `monochromatic-lint`,
  each in the foreground and ended before the next;
  every `systemd-run` was `--user`,
  carried `--slice=agent-work.slice` with a memory,
  CPU,
  task and runtime bound,
  and ended with its command.
  `systemctl --user --no-ask-password list-units --all` names the launcher service
  `pi-git-policy-cli-the-four-reports-of-2026-12-04-that-a-decision-or-a-merge-rests-on-move-into-the-records.service`,
  which is the session's machinery that started this run and ends when it ends,
  and it names no scope of this run:
  each `run-p<pid>-i<invocation>.scope` the run's own commands started was checked against that listing,
  and the kept file `scopes-of-this-run-gone.txt` holds the answer it took,
  one line per scope,
  `gone` for each and no line `listed`.
  No `podman`,
  `mvm` or `virsh` call was made.
- Nothing on this workstation was installed,
  enabled,
  masked,
  loaded,
  removed,
  mounted or decrypted;
  no `sudo` was run;
  no service manager was started or asked anything;
  no call went to any provider's API.
- `git status --short` names nothing but this run's files.
- The four sources in the scratch folder,
  and the briefs files beside them,
  are untouched:
  `sha256sum` of each source is the value the `sha256sum` and `diff` log gives before the replacements.
- The run's `keep/` holds this report,
  the searches,
  the `sha256sum` and `diff` log,
  the quotation check and its answer,
  each lint run's whole output,
  the linter probe,
  the listing of the scopes the run started and that none stands,
  and the renders of each file this run wrote,
  one for every version of a page that was read.
