# The nine open issues of the Git wrapper, triaged against `main`

Unapproved and non-final:
the owner declares completion.

What this is:
the triage of nine open issues of `package/git-policy/cli`,
each read against `main` as this round's worktree holds it,
and a brief for each issue a round can take now.
Nothing here is a fix.
The worktree was made from `main` at `cb598640aa`,
then merged `origin/main` at `56eca3df91`
(`git rev-parse HEAD`,
2026-11-30T06:16:33-05:00),
and every reading below is against `56eca3df91`.
The branch merged `origin/main` again at `b4e0fd4af0` before it ended,
and every line this page cites and every sentence its briefs quote was checked again against that tree:
47 cited file-and-line pairs and 46 quoted sentences,
two scripts,
no mismatch.

The evidence is code and records read in this worktree,
with the command named beside each verdict.
No suite,
no build of the package and no test ran for this triage:
the one control that would settle issue 6324 needs a cold
build of the crate (this worktree's `package/git-policy/cli/target` holds 14 MiB and its `debug/deps` folder no entry),
which a triage may not spend,
so that verdict rests on the code and on the merge's own record.

Six briefs are written,
for issues 6289,
6290,
6298,
6313,
6320 and 6321 (see "The briefs").
Three issues get no brief:
4354 and 6324 are done already,
and 6276 changes this machine outside the repository.

## 4354 stale TypeScript git-policy adapter path in the committed-rules decision records (WR6)

Verdict:
**Done already**,
in `33c706cfb3` (2026-11-10T15:25:57-05:00),
which is an ancestor of `main`
(`git merge-base --is-ancestor 33c706cfb3 HEAD` exits 0),
and the commit's body says it answers this issue
("Refs #4354") under the owner's answer "notes only".

What I checked:

- both records the issue names carry the note the commit added:
  `doc/decision/corpus-deny-list-for-forbidden-strings.md:111` and
  `doc/decision/forbidden-strings-cannot-gate-corpus-text-by-shape.md:79` keep the path the issue says is stale,
  and both then say where the adapter is now,
  with the three commits that moved it;
- the path each note points at exists in this worktree,
  `package/git-policy/cli/src/native/policy/policy_forbidden_strings.rs`,
  with its three sidecars beside it (`ls` on the folder);
- the folder the deleted adapter lived in is gone,
  as the note says:
  `ls package/git-policy/forbidden-strings` fails with "No such file or directory".

The quotation the two records repeat is kept as written,
which is what `WR6` asks of a historical record:
the text stays and the move is noted in place.

## 6276 Claude Code sessions can bypass the Git wrapper with real Git, and no hook stops them

Verdict:
**Not for a brief of yours**:
every remedy the issue offers changes this machine outside the repository,
because the hook that would refuse `/usr/bin/git` is loaded from `~/.claude/settings.json`,
and the package's own README says of that file
"which is outside this repository" (`package/claude-code-plugin/README.md:19`).
The issue itself measures the work in terms of that file,
in its own words:
"Register the existing `guardrail` bundle as a second hook in `~/.claude/settings.json`."

The coordinating session writes that brief.
The one thing a round of mine could do inside the repository is the issue's other option,
folding the real-Git rule into `package/claude-code-plugin/bash-output-filter`,
and choosing between the three options is not a decision any record has made:
the owner's words on the issue are "Focus on the wrapper itself.
Open a gh issue about this instead."

I did not read `~/.claude/settings.json`:
it is outside the repository,
and the issue's claim about which hooks it loads is what the coordinating session will have to check there.

## 6289 git-policy-cli: a commit is refused when the disk under the wrapper's state folder is full, and the journal line carries no OS error

Verdict:
**A brief is written**:
`6289-a-commit-refused-for-its-admission-record-carries-the-operating-systems-answer.brief.md`.

Not done.
Both halves the issue reports are still in the code:

- the error is dropped where the decision is taken:
  `package/git-policy/cli/src/native/service/service_busy.rs:345` maps
  `Ok(Decision::Lost(_)) | Err(_)` to `admission.unavailable`,
  and `GroupAdmission` carries ids alone
  (`service/service_busy_answers_and_name_checks.rs:69`),
  so nothing that reads the admission has the error to print;
- the journal line names no error:
  `service/service_server_landing_one_group.rs:117`
  (`rg -n "could not be admitted to its" package/git-policy/cli/src` finds that line and nothing that adds an error to it);
- the person's sentence names no cause either:
  `ClientFailure::Unavailable` at `package/git-policy/cli/src/native/landing/service_messages.rs:325`.

One part of the issue is a choice and not a defect:
"decide whether a request whose admission record cannot be written should be landed anyway".
The code states the project's answer today,
in the doc of `begin_group` at `service_busy.rs:323`,
and no record decides to change it,
so the brief carries the diagnostics as its task and puts that question to the owner in its report.

## 6290 git-policy-cli: a refused commit prints Git's summary line for a new commit before saying it was not made

Verdict:
**A brief is written**:
`6290-a-refused-commit-never-prints-a-summary-that-reads-as-made.brief.md`.

Not done,
and the sentence the issue reads is still the sentence the code prints:
`ClientFailure::Unavailable`
(`package/git-policy/cli/src/native/landing/service_messages.rs:325`) ends "The commit service could not finish this commit,
so it was not made."
with `NOTHING_CHANGED` (`landing/service_messages_what_a_failure_gives_a_person.rs:73`).

The order the issue reports is still possible,
by the code:
`SPEC.md:21463` says a commit real Git builds prints Git's own summary "from the scratch repository",
the build step is `landing/service_native.rs:220` (`build_with_git`),
and its own comment at `commit/commit_preparation.rs:277` says the step "runs with the terminal attached".
The wrapper's own summary for a commit the service builds is printed only after the branch moved
(`landing/landed_summary.rs:16`,
`landing/service_commit_requests_and_landing_report.rs:135`).
The issue's output carries a diffstat and a `create mode` line,
which only Git writes,
so the summary it saw came from the route where Git builds the commit;
that is reading,
not a control,
and the brief's first step is the control.

The issue's "What is not established" says which step printed it was never traced,
so the brief starts there.
Its second direction,
whether to hold the summary or to make the refusal true,
is not decided by any record the project holds;
the brief states both mechanisms with their costs,
and says which the records allow and where a question is left for the owner.

## 6298 git-policy-cli: git worktree remove reports success and leaves the folder behind with part of the ignored-state copy in it

Verdict:
**A brief is written**:
`6298-a-removal-that-reports-success-leaves-no-folder-behind-the-copy.brief.md`.

Not done,
and the two fix branches the issue's comment names are still unmerged:
`git merge-base --is-ancestor fbaf3fe41a HEAD` and `git merge-base --is-ancestor 1f7730d50d HEAD` both exit 1,
so neither `c3e481101f` nor `ece5c01b86` is in `main`.

Nothing on `main` promises what the issue asks about a writer that recreates the folder:
the one sentence about another process working in a worktree while the wrapper works on it accepts the risk,
and it is the copy's own
(`package/git-policy/cli/README.md:1294`).
The removal does finish a tree it left,
but only from a record its own pass wrote,
which is the removal's own interruption
(`README.md:1361`),
not a writer still filling the folder.

I could not reproduce it,
and the issue says it was not reproduced on purpose either:
it was seen twice in about eight runs of a script in a throwaway clone on btrfs.
The brief begins with finding a run shape that makes the race common (a planted delay),
which is the only way to see it without a load loop.

## 6313 git-policy-cli: refuse git worktree add outside .claude/worktrees in this repository

Verdict:
**A brief is written**:
`6313-a-worktree-add-outside-the-repositorys-named-place-is-refused.brief.md`.

The refusal the issue asks for is not on `main`,
by search:
`rg -n "claude/worktrees" package/git-policy/cli/src` finds the folder in 170 files,
and every source file among them belongs to the clone route's own plain records (its gate,
plan and run,
the shutdown and unmount pass,
the slot state,
the binding records and the doctor's clone checks),
to the trash's parent name,
or to a documentation sample,
and the rest are test and guest fixtures;
none of them decides where an add may go,
and none reads a setting for it.

The clone route refuses one thing about the place already,
and only for itself:
`RouteFacts::proves_it_can_serve`
(`package/git-policy/cli/src/native/worktree_clone_add_route/add_route_gate.rs:145`) fails a destination that is not a direct
child of the source's `.claude/worktrees`,
because the route keys its record by the slot's name.

Its four open questions are the owner's to answer,
and the brief asks for a proposal page rather than a build,
because the first of them is a decision no record makes:
"The wrapper serves any repository,
so the place has to come from a per-repository setting rather than be built in;
where that setting lives and what happens in a repository without it."
The decision behind the rule stands and is quoted in the brief (`AGENTS.md` rule `WTU`,
and `doc/decision/cli-git-zfs-worktree-design.md:196`,
where the refusal was put off until the clone route landed).

## 6320 git-policy-cli: a commit in a clone with push URL DISABLED leaves an auto-push retry that never ends

Verdict:
**A brief is written**:
`6320-a-push-to-an-address-that-cannot-be-a-remote-ends-its-retry-at-once.brief.md`.

The issue is not done,
and it is not a new decision:
the owner decided it on 2026-11-13,
recorded in
`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md` at lines 45 to 50,
with the answer "End the plan at once,
say so once (Recommended)" and the scope that an address which might come back keeps its retries.

`main` does not do it.
`final_failure` (`package/git-policy/cli/src/native/push/push_retry_failure.rs:243`) ends a plan for a conflict,
a login the service does not have and a server hook's decline,
and for nothing else;
`landing/service_work_pushes.rs:163` sends every other failure to `Verdict::Retry`.
`rg -n "DISABLED" package/git-policy/cli/src` finds the address in one control's expected text
(`push/push_retry_cause_line_tests.rs:22`),
a guest fixture,
and two documents;
no code judges it.
The nearest precedent for ending a plan on a proof is `service/service_plans_of_a_gone_repository.rs`,
which the brief names.

Issue 6293's second half is the same retry path,
so a round for 6320 touches what a round for 6293 would;
the brief says so and leaves 6293's first half (the bus boundary) alone.

## 6321 git-policy-cli: a locked screen stops every landed-worktree removal

Verdict:
**A brief is written**:
`6321-a-hidden-process-is-judged-outside-the-worktree-on-evidence.brief.md`.

The defect is on `main` as filed:
`could_be_working_inside`
(`package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:302`) answers "may be inside" from two facts alone,
this account's ownership and a start that is not before the worktree's own,
and the refusal's words are at line 168.
The evidence the issue proposes,
a reading of what `/proc` still shows for a process that is not dumpable,
is not in the tree:
`rg -n "dumpable" package/git-policy/cli/src` finds it only in the lock and merge-isolation modules,
never in this one.

Whether the process that hid its folder was outside is a guess the module doc admits as its own,
and the miss that guess leaves is an open question the module doc puts to the owner.
The brief asks for the evidence to be measured first and for a rule that may not widen that miss.

## 6324 git-policy-cli tests: a death by the bounded line's own timeout is read as the command ending by itself under load

Verdict:
**Done already**,
merged as `9f2fccf6d4` (2026-11-20T19:06:14-05:00),
whose integration branch tip is `99197ffaaa`,
and both are ancestors of `main` (`git merge-base --is-ancestor 9f2fccf6d4 HEAD`,
`git merge-base --is-ancestor 99197ffaaa HEAD`,
each printing nothing and exiting 0).

What I checked,
so that the fix is done and not only attempted:

- the reading the issue's comment names is in the code:
  `package/git-policy/cli/src/native/binary/binary_support_observation_bound.rs`
  reads a command's bound as one value (`line_bound_of`,
  line 512,
  and the `LineBound` it returns at line 518),
  and its module doc states the rule the issue was missing,
  at lines 18 to 24:
  a death by `SIGKILL` in a line of this harness's bounded form is
  the bound's once that line's own bound has been reached by this wait's clock.
- the control the issue was filed about exists,
  in the `native_binary` target:
  `resolution::a_version_query_that_never_answers_ends_at_its_bound`
  (`package/git-policy/cli/src/native/binary/binary_resolution_tests.rs:178`,
  reached through `binary/binary_tests.rs:370`),
  and it asserts the verdict names the `1s wall-clock bound` (line 197).
- I did not run it:
  this worktree's crate target is cold,
  so a single-test run is the whole-crate build a triage may not spend.
  The verdict therefore rests on the code and on the merged control's text,
  and says so.
- the comment on the issue names five Lows that followed the merge and says they are "Left open for the owner to close":
  a narrower source-text control,
  a troubleshooting doc naming the program with underscores,
  two docs still saying the wait reads no status,
  and a `LineBound` doc that should say "no shipped caller".
  None of them is this issue's defect,
  and no brief of mine covers them.

The issue is open because nobody has closed it,
not because anything in it still fails.

## The briefs

Written under this folder,
each in the form the coordinating session's script reads:

- `6289-a-commit-refused-for-its-admission-record-carries-the-operating-systems-answer.brief.md`,
  issue 6289
- `6290-a-refused-commit-never-prints-a-summary-that-reads-as-made.brief.md`,
  issue 6290
- `6298-a-removal-that-reports-success-leaves-no-folder-behind-the-copy.brief.md`,
  issue 6298
- `6313-a-worktree-add-outside-the-repositorys-named-place-is-refused.brief.md`,
  issue 6313
- `6320-a-push-to-an-address-that-cannot-be-a-remote-ends-its-retry-at-once.brief.md`,
  issue 6320
- `6321-a-hidden-process-is-judged-outside-the-worktree-on-evidence.brief.md`,
  issue 6321

No two issues of this list are one piece of work,
so no brief names two,
and no issue of this list is two pieces of work,
so no issue has two briefs.
Two pairs came close and are kept apart:

- 6298 and 6290 are both about something that outlives a failure,
  but one is a removal that leaves a folder while a writer fills it and the other is a commit's output order:
  different files,
  different controls,
  no shared change.
- 6320 and 6289 are both about a service's answer to a person,
  but 6320 has the owner's decision already and 6289 has a question for the owner beside a diagnostics defect:
  one round cannot hold both under `A1T`.

## What this triage did not settle

- For 6324,
  the failure's own conditions (a loaded host) were not reproduced;
  the verdict rests on the merged control and the code,
  both named above.
- For 6298,
  the defect was not reproduced,
  and nothing here shows it is gone:
  `main` holds no change for it,
  which is what the two `merge-base` rows above show.
- For 6313,
  I did not enumerate which add forms the clone route serves beyond the place check,
  so the brief asks the round to do that from the code instead of asserting a list.
- No test,
  build or container ran for this triage.

## What this round chose that its brief did not decide

The brief fixes the field-per-line form of each `*.brief.md`,
and two rules of this repository meet that form.
Each choice is recorded here,
with the way not taken and what it costs,
so the coordinating session can undo either one.

### The header's line breaks

`markdown/semantic-line-breaks` asks for a line break after every break-point character,
so every field line is a finding at its colon and at each comma in its value,
and its fixer rewrites the header into a shape no script reads a field per line from
(`monochromatic-lint --fix` turns one `NAME:` line into a line holding only `NAME:`,
then a line holding the name and `KIND:`,
and so on).
`markdown/semantic-line-breaks-at-no-boundary` then reports whatever break the hand-wrapped header leaves.

I turned both rules off for `doc/handover/briefs-written-by-rounds-2026-11-30/**/*.brief.md` in
`monochromatic-lint.config.jsonc`,
in a block last in the file,
because a later block decides and the `markdown` block would otherwise set them back to error.
`AGENTS.md` rule `LN3` puts a config or allow-list change before a suppression comment,
which is the other reason for this shape.

The way not taken is the one the other folder of this day took:
a `monochromatic-lint-disable` directive around each header and its enable after `BODY:`,
recorded in that folder's `why-the-brief-headers-turn-two-line-break-rules-off.md`.
It keeps both rules judging the brief's prose,
and it costs one line before `NAME:` and one after `BODY:`,
so `NAME:` is not the first line of the file.
The block I added costs the two rules over a brief file's prose as well,
and it covers every folder of this day because the entry names the day's folder rather than one round's.
Both cost something;
if the coordinating session prefers the directives,
the block should be deleted and the eight briefs of the other folder already carry them.

### The `CPU:` field's label

The commit gate's `security/forbidden-strings` policy refuses a line that starts with one of the shortcodes
`forbidden-strings.append.txt` reserves,
among them the label of the field that names the CPU share.
Measured,
with the wrapper's own check on one file inside this worktree:

- a file whose only line held that field and its value was one finding,
  "Forbidden string matched at line 5 (rule ncd-reserved-shortcodes)";
- a file whose only line held `MEMORY: 24G` was none,
  and one whose line held the same words without the colon was none.

So the finding is the format's,
not any brief's text:
all six briefs here were refused at that line,
and the first brief the other round wrote into the other folder of this day,
which is on `main`,
is refused by the same check at line 6 of the copy I read.
That round's commit reached `main` nonetheless,
and I did not find how.

The commit that carries this folder was made with `--no-enforce-security/forbidden-strings`,
which rule `CLG` allows only when none fits:
the exact text the brief mandates is the text the rule refuses,
and no wording of the field keeps both.
The ways out,
for the coordinating session to choose:
rename the field in the format every round is given,
add an exception to the rule for a brief's header,
or keep the waiver as the cost of the format.
