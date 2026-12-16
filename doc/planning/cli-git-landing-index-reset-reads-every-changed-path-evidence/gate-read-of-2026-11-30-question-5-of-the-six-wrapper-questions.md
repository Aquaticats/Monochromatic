Second pass (same vendor),
not an independent review

# Gate read of six saved questions about the Git wrapper

Unapproved and non-final.
Written 2026-11-30 at about 19:50 (-05:00) by a Claude Sonnet reader,
who changed nothing in the repository
or on this workstation and ran no build and no test.

## The commit read at

- `origin/main` was `0945ffbb47da5a87cb3f13eeb1d6a9a00545bee8` (2026-11-30T19:28:21-05:00) when this read began.
- Re-fetched at the end it is `f2dc27537341091c3f79f512f84246edfcf98ac5` (2026-11-30T19:41:52-05:00),
  and the checkout this read used follows `main`,
  so it moved between the two while files were read.
- `git diff --name-only 0945ffbb47 f2dc275373` over `package/git-policy`,
  `package/pi-shared`,
  `doc/decision`,
  `doc/planning` and `doc/handover` names seven paths:
  `doc/handover/cli-git-rust-implementation.md`,
  `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  and five `*_tests.rs` files of `account_companion`,
  `source_guard` and `worktree_copying`.
  No file cited below is among them (the first was only searched,
  for a section that is not in it),
  so every line number below holds at both commits.
- The merges the questions come from are all ancestors of `origin/main`:
  `ea0a741cd1`,
  `6f31a14a77`,
  `81a9f7c437` and `c245963e4e`.
- The ledger `state-of-each-saved-question.txt` is inside `questions/`,
  not beside it.
  It does not list `refused-commit-summary-two-questions.txt`;
  its source is the report of the round merged as `6f31a14a77`,
  found by search.

## Verdicts

None of the six is an ASK AS WRITTEN or an ASK WITH THESE CHANGES,
so no question is written out in this file.

- Question 1 (the forced act refuses an effective user of 0):
  TAKE THE DEFAULT,
  leave the refusal out.
  The owner's answers say two forces pass "every refusal the removal has" but eleven named ones,
  and kill the holders "whenever --force is specified";
  a refusal on the caller's account is none of the eleven.
- Question 2 (the manager-started guard decided with the never-end set):
  TAKE THE DEFAULT,
  keep it as its own read.
  It is one of the eleven refusals the owner kept "each named with its reason so the owner can lift any one by name",
  and how the code arranges it has no visible difference to choose between.
- Question 3 (should Git's own summary stop printing when the service refuses the commit):
  TAKE THE DEFAULT,
  no.
  The owner's "never append --quiet;
  letting native git emit whatever it wants to is expected" decides it.
- Question 4 (which remedy a refusal names):
  DO NOT ASK.
  The second option cannot be built as posed:
  the client is told a code and never a reference number.
- Question 5 (what a landing writes for a path the commit staged):
  DO NOT ASK yet.
  The Recommended option rests on a premise the page itself says is open,
  and that premise is measurable.
- Question 6 (SWEEP-ORPHAN):
  TAKE THE DEFAULT,
  because the owner already answered it at about 14:36 today.
  The ranking reason the saved text gives was already found not to hold by the record that holds the answer.

## Question 1: whether the forced act refuses an effective user of 0: TAKE THE DEFAULT (leave the refusal out)

The default is to leave the refusal out,
recorded as an adoption with the owner's veto open.

### What the question says and where it comes from

The saved text is the section "Questions for the owner" of the round's report,
first bullet
(identical to the report's lines 283 to 301 after whitespace normalisation,
compared with `cmp`;
the same was done for every saved file below,
and each is identical to its source):
`~/temp/agent/git-policy-cli-alpha-58-read-the-forced-act-ends-only-a-process-shown-to-hold-the-clone-and-spares-what-the-design-never-ends-scratch/keep/report.md`
lines 281 to 293.
The read it answers is
`~/temp/agent/git-policy-cli-alpha-58-release-read-of-the-forced-removals-act-2026-11-30/keep/review.md`
lines 112 to 118.

### Facts checked

- Holds:
  the read's mend for its Finding 1 has four steps,
  read the set,
  delete `_unit_spared`,
  "refuse an effective user of 0" and add a control,
  with "Or say in `SPEC.md` and `README.md` what is built" as the other way (`review.md:112-118`).
- Holds:
  this round added no such refusal.
  `rg geteuid` over `worktree_clone_forced_removal`,
  `worktree_clone_removal_proof_and_plan`,
  `clone_holder_scan` and `mount_namespace_scan` (tests excluded) finds `the_weighing_the_act_makes.rs:376`
  (to recognise the account's own manager unit) and `removal_staging_folder.rs:108` (the staging folder),
  and no refusal.
- Holds:
  the cost it states for leaving the refusal out.
  The table row for another account's task ends it by ending its blockers
  (`package/git-policy/cli/src/native/worktree_clone_forced_removal/holder_endings.rs:314-319`,
  kind chosen by account at `the_weighing_the_act_makes.rs:392-431`),
  and the signal is the wrapper's own call,
  so for an unprivileged caller "the kernel answers `EPERM`" (`package/git-policy/cli/SPEC.md:7017-7027`).
  Under root that refusal is absent.
- Misquoted:
  the owner's words are "Two force does everything."
  and "One force - you pick."
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:306-307`).
  The question says "force does everything",
  which drops the count the owner gave;
  the record treats one force separately (`:346-362`).
- Left out of the cost:
  every arm of the forced act's guest driver runs as root
  (`package/git-policy/cli/e2e/README.md:3502-3508`,
  "Every arm here ran as `root` in the guest,
  as every arm of this driver does"),
  and a committed typed two-force run that ended a holder,
  arm 15,
  did so as root (`e2e/README.md:3434`,
  `exit=0`,
  `clone-after=gone`;
  other committed runs were not searched for).
  A refusal at an effective user of 0 would refuse all of them.
- The text is not a question:
  "the read",
  "the act",
  "the never-end set",
  "its mend for Finding 1" and "this round" are labels of the round's own report,
  and it gives no options,
  no ranking and no example.

### The records that decide it

- `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:286`:
  "--force overrides anything and delete and destroy no matter what."
- same file `:306-307` "Two force does everything.
  One force - you pick.",
  and `:334`:
  "So `git worktree remove --force --force <slot>` passes every refusal the removal has."
- same file `:1118-1141`,
  "Keep all three (Recommended)":
  two forces pass "every endable holder" "and still refuse at these three",
  and "the question also listed eight states the act cannot read or cannot finish,
  which stay refusals because force has nothing to pass there" (`:1139-1140`).
  The design counts them,
  "so eleven stand" (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:119-127`).
  A refusal on the account the removal runs as is neither a guard nor a state the act cannot read or finish:
  force could pass it,
  and the owner's words say two forces pass every refusal but the eleven.
  The record's own reading of the yes,
  "the three guards and nothing more" (`:1214-1217`),
  is a limit on what that one yes covers and not a closed list of refusals;
  it is cited only to say no yes of the owner's covers a refusal of this kind.
- same file `:1077-1096`,
  "End it too",
  the owner's choice for a system unit's process,
  with what it gives up:
  "a typed flag in one checkout can take down a machine-wide service,
  and the act cannot see what depends on it."
- The owner's earlier answer,
  quoted by the accepted design
  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:40-55`):
  "Kill or otherwise remove or destroy the holders whenever --force is specified,
  auto-cancel if not."
  The design adds:
  "A holder can be another account's process ... and a refusal rule would contradict the answer",
  and it rejects the channel "the account alone with a refusal for what it cannot end" for that reason (`:1755-1759`).
- The owner's threat model for this machine,
  in `doc/decision/cli-git-zfs-staging-under-cache.md:222-236`:
  "We have to assume my machine isn't compromised.
  sudo is passwordless here anyway.",
  and the record's own sentence:
  "the account is trusted,
  and root and the account are not a security boundary here."
  A refusal that keeps a root caller from other accounts' processes would be such a boundary.
- Context,
  not the deciding record:
  `owner-answers-of-2026-11-28-...md:1103-1105` names "the installed root handler" as the way
  another account's holder is ended;
  the record marks that list "Unapproved and non-final beyond what that text said" (`:1116`).
- `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:1595-1630`
  states what the owner accepted for another account's task:
  "What you lose:
  that person's unsaved work,
  ended on the strength of a flag you typed".

### What was weighed the other way

`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:27-43` chose "B:
root handler" as the channel for ending another account's holder ("No second privileged channel is added"),
and `:108-112` lists "the account acting alone" among the channels not chosen.
A root-run wrapper signals from its own process,
so it ends another account's holder without that channel.
That does not decide the question:
the record is about which privileged way the wrapper may use,
and a person who types `sudo git worktree remove --force --force` gives the wrapper root themselves,
so no channel is added.
The handler is not installed here (`doc/planning/cli-git-zfs-two-forces-and-the-holders-an-account-cannot-see.md:89-91`),
so in this build the root-run act is the only way a removal can end another account's holder.
No record names an effective user of 0.
The search,
uncapped:
`rg --ignore-case --files-with-matches` for `euid`,
`effective user`,
`effective uid`,
`user of 0`,
`uid 0`,
`as root`,
`sudo`,
`root removal`,
`root caller`,
`root account`,
`run as root`,
`runs as root` and `running as root` over `doc/decision`,
`doc/planning`,
`package/git-policy/cli/SPEC.md`,
`README.md`,
`package/git-policy/cli/doc` and `doc/handover/questions-for-the-owner.md` gave 394 files,
35 of which also speak of a forced or two-force removal.
The root-term lines of the three that decide (the owner answers of 2026-11-28,
the authority record,
the accepted forced-removal design) were read:
they concern the root helper channel not chosen (`:110`,
`:1761-1762`),
the process tree under `sudo`
(`:741-748`),
the account being trusted (`:1154-1160`) and a `du` (`:778`),
and none speaks to a root-run wrapper's own act.
The owner's words on killing every holder and on the account and root not being a boundary,
with the eleven named refusals,
are therefore the records that bear,
and they point one way.

### What to do

- Adopt unasked,
  veto open:
  a removal run as root is not refused by its act;
  the never-end set still spares the first process,
  the account's manager,
  the requester's own unit and every group above it,
  and every ending still needs four reads that show the process holds the clone.
  A veto would add a refusal to the eleven that no force count passes,
  and would stop the guest arms as they are built.
- `SPEC.md:7017-7027` describes only the unprivileged caller's `EPERM`.
  A sentence saying what a root-run removal does belongs there and in `README.md`:
  the read's own alternative ("say what is built") is still owed,
  and it is a gap in code and records the project controls.
- If the coordinator wants the owner to see it anyway,
  the text needs the changes above:
  the owner's exact words,
  no labels of the report,
  the guest arms' cost,
  two options with how,
  what is stored or changed,
  what each gives up,
  a ranking with the reason for the pair,
  and an example with a real command
  (`sudo git worktree remove --force --force .claude/worktrees/<slot>`) and what the person then reads.
  The ending sentence that exists is `the_acts_shapes_and_endings.rs:293-297`;
  no refusal sentence for an effective user of 0 exists,
  so none may be quoted.

## Question 2: whether the manager-started guard is decided with the never-end set: TAKE THE DEFAULT (keep it as its own read)

Keep the guard as its own read,
as built.

### What the question says

Second bullet of the same report section (`report.md:294-301`),
word for word.
The read it answers is `review.md:489-496` (its Finding 13):
"decide the guard with the never-end set (Finding 1),
and read the control group of the parent too."

### Facts checked

- Holds:
  the parent's control group is read.
  `the_unit_a_two_force_removal_reads.rs:66-87` (the manager's own command word,
  then the parent's group) and `:104-127`
  (`the_parent_sits_in_a_unit_s_own_group`).
- Holds:
  the guard runs before the set.
  `the_act_the_removal_asks_for.rs:153-157` calls `the_units_a_two_force_removal_keeps(...)`,
  which refuses,
  and `:184` builds `TheNeverEndSet::of(...)` after the chain walk.
- Cannot be checked:
  "Deciding the guard from the set would ... refuse a removal a manager started whose own line names
  no unit for a second reason than the answers record gives."
  The folded design is not built or drawn anywhere,
  so there is no source for "a second reason".
  The sentence is the round's inference about code that does not exist.
- The text is not a question:
  it has no options,
  no ranking,
  no example,
  and states nothing a person would read differently.
  My inference,
  from the two code sites above and not from a built alternative:
  the arrangements differ only in
  which sentence prints first when two refusals apply.

### The records that decide it

- `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1118-1141`:
  the guard is the third of three the owner kept:
  "a command whose control group names no unit when the service manager started it",
  and "Each refusal names itself and its reason" (`:1129`).
  The design says each is kept "named with its reason so the owner can lift any one by name"
  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:124-125`).
  A guard folded into the never-end set would stop being a refusal with a reason of its own,
  which is what lifting by name needs;
  and a second reason to refuse is a refusal outside the eleven that stand (`:119-127`).
- `package/git-policy/cli/SPEC.md:6781-6799` and the doc comment of `the_unit_a_two_force_removal_reads.rs:1-20`:
  "The record's words narrow the design's sentence ... and the record wins where the two differ."
- The owner's answer of 2026-11-30 at 17:35,
  "Refuse first (Recommended)"
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4190`),
  moves the refusals the removal can make from reads to before the unmount,
  in a design still owed
  (`doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:318-323`).
  The question's reason,
  "the set is read after the guard in the order the act runs",
  is about an order that answer changes,
  so the arrangement is that design's to settle and not a question to the owner now.

### What to do

Nothing is asked.
Record that the guard stays its own read with the sentence of the third kept refusal,
veto open,
and let the round that moves the refusals before the unmount place it among the other reads.

## Question 3: whether Git's own summary stops printing when the service then refuses the commit: TAKE THE DEFAULT (no)

### What the question says and where it comes from

First of two,
word for word,
from
`~/temp/agent/git-policy-cli-a-refused-commit-never-prints-a-summary-that-reads-as-made-scratch/keep/report.md:78-81`
(the round merged as `6f31a14a77`).

### Facts checked

- Holds:
  for a commit real Git builds,
  Git prints its summary and diffstat while the build runs,
  before the request reaches the service (report `:16-20`;
  `package/git-policy/cli/SPEC.md:21869-21871`).
- Holds:
  the refusal now names the built commit and says what stands (`package/git-policy/cli/src/native/landing/service_messages.rs:341-353`;
  `SPEC.md:21889-21901`),
  so the round's Recommended "no" is the state of `main`.
- Holds:
  "the two decisions of 2026-11-03" are in `SPEC.md`,
  but only the first is the owner's own words:
  `SPEC.md:21819-21822`,
  "No the wrapper should never append --quiet.
  Letting native git emit whatever it wants to is expected.",
  with its time in `doc/planning/cli-git-slow-server-and-inner-quiet.md:11-15` (2026-11-03T04:50:41-05:00).
  The second,
  "Git's output stays untouched" (`SPEC.md:21881`),
  is the specification's prose after the owner's verbatim "Add a wrapper note (Recommended)" (`:21880`).
  The option's own text is recorded nowhere that was searched (`doc/decision`,
  `doc/planning/cli-git-*.md`).
- The text does not stand alone:
  "the two decisions of 2026-11-03 above" points at a paragraph that is not in the question,
  and the report's own line numbers (21534,
  21594 at `b360aa0846`) are stale,
  now 21819 and 21881.

### The record that decides it

`SPEC.md:21818-21826`:
"The wrapper never appends `--quiet` or `-q` to a Git command it builds for the user's command line.
Owner decision (2026-11-03),
verbatim:
'No the wrapper should never append --quiet.
Letting native git emit whatever it wants to is expected.'
... Git's own standard output and standard error reach the user as Git emits them."
Stopping Git's summary for a refused commit needs `--quiet` (the one-line way) or holding Git's output until the service answers,
which the report prices against the same sentence (`report.md:48`).

### What to do

Adopt unasked,
veto open:
Git's own summary still prints for a refused commit,
and the wrapper's refusal after it says what stands.
No question goes to the owner.

## Question 4: which remedy a refusal of a built commit names: DO NOT ASK

### What the question says

Second of two,
word for word,
from `report.md:81`:
the refusal names `git update-ref refs/heads/<the name you want> <name>`,
"the same remedy the wrapper already prints for a commit no reference names",
or should it name "the `refs/cli-git/kept/<seq>` reference a dropped batch leaves (which the client cannot see)".

### Facts checked

- Holds:
  the sentence prints that remedy (`service_messages.rs:346-353`),
  and the sibling sentence prints the same command
  (`package/git-policy/cli/src/native/landing/the_clause_a_commit_no_reference_proves.rs:26-30`).
- Holds,
  and decides it:
  the client cannot be told the reference.
  The failure on the wire is `Failed { id: String, code: FailureCode }`
  (`package/git-policy/cli/src/native/service/service_protocol_messages_and_name_checks.rs:620`),
  and `failure_for` builds the
  client's failure from the code and the request alone (`service/service_client_the_failure_a_person_reads.rs:69-74`).
  No number reaches the client.
- Holds:
  no kept reference is promised either.
  The kept reference is written for a batch that will not land
  (`landing/service_scratch_ref_of_a_dropped_batch.rs:1-25`),
  and the service answers `Unavailable` before any batch exists in at least three places
  (`service/service_server_connection_handling_the_wait_of_a_commit.rs:100`,
  `service_server_landing_one_group.rs:145`,
  `service_server_connection_handling_whose_message_it_is.rs:122`).
- So the second option is not a way to name a remedy;
  it is a protocol change (a field on `Failed`) that the question does not say,
  and it would still name nothing in the refusals that come before a landing.
- Observation,
  not a question:
  the sibling sentence adds why to act,
  "a maintenance that drops what no reference names would take it" (`the_clause_a_commit_no_reference_proves.rs:30`);
  the refusal's sentence (`service_messages.rs:349-352`) does not.
  Whether the refusal should say that too is a wording point for the round that owns issue 6290.

### What has to happen instead

Record the `git update-ref` remedy as the project's pick,
veto open,
with the reason above.
If the owner ever wants the kept reference named,
that is a separate decision about a protocol field,
with its own question.

## Question 5: what a landing writes for a path the commit staged: DO NOT ASK yet

One measurement and a correction to the page come first;
then it may go as ASK WITH THESE CHANGES or as a pick with the veto open.

### What the question says and where it comes from

The saved file quotes the page's "Question 1" word for word and summarises the options as "The full text is in the page".
The page is `doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md`,
section "The questions only the owner can answer" (`:1576-1692`).

### Facts checked, and what holds

- Holds:
  today's proof reads and hashes each written file inside the lock and writes zeros where it cannot vouch
  (`package/git-policy/cli/SPEC.md:21235-21271`;
  `src/native/index/index_reset_worktree_stat_landing.rs:370-395`).
- Holds:
  the cap is 32 MiB for the whole landing (`src/native/worktree/worktree_clean_content.rs:78`,
  `CONTENT_LIMIT: u64 = 32 << 20`;
  charged at `index_reset_worktree_stat_landing.rs:388`),
  and "32 MiB of SHA-1 costs 10 to 20 ms on this host" is `SPEC.md:21304`.
- Holds:
  the journal record carries no stat data and no name of a staging index
  (`src/native/service/service_journal_intent_text_and_parse.rs:47-100`,
  `Intent`).
- Holds:
  a plain `git status` after a wrapped `git commit -a` opens every landed file whether the entries were recorded or zeroed
  (page `:898-910`;
  counts in
  `doc/planning/cli-git-landing-index-reset-reads-every-changed-path-evidence/measured-2026-11-30-status-probe.out`),
  with a control that shows the probe can see a difference (page `:851-854`).
- Holds,
  with a qualification:
  "about 17 microseconds a path and about 69 ms for 4,096 files".
  It is the difference of two single landings of different shapes,
  `reset_ms=101` with `puts=4096` against `32` with `puts=0`
  (and `98` against `28` in the cheap-walk build),
  in `.../evidence/measured-2026-11-30-counters-per-landing.txt`;
  it includes writing the 4,096 entries as well as the proof,
  and has no spread of its own (page `:801-805`).
  `SPEC.md:21274-21276` independently gives 2.9 to 3.1 ms for 200 paths,
  about 15 microseconds a path,
  so the order of magnitude stands.
- Overstated:
  "a separate,
  larger cost in the landing,
  2,340 to 3,890 ms of paired difference ... which is a defect".
  That range is the whole paired difference of the wrapper's commit over native Git (page `:582-584`),
  not the defect.
  The counted walk is 2,517 ms of one landing (`:696`),
  the control build lowers the median difference by 1,689 ms (`:794`),
  and the page says the 392 to 1,672 ms that remain are "not attributed to any step" (`:2156`).
- Not shown,
  and it decides the ranking:
  "Carrying and the proof reach the same clean entries for the wrapper's own next commit".
  The page says "Whether its stat data equals the worktree files' in all nine fields is therefore open,
  and it is the premise the first option rests on" (`:1002-1009`),
  and again at `:2217-2224`.
  The answer to that finding adds "the option's ranking rests on the measured costs above and not on that premise" (`:2224`),
  which does not follow:
  carrying costs one `lstat` a path only for the paths whose staging entry matches the file,
  and writes zeros for the rest,
  which is Option 3 for them.
  If the nine fields rarely match,
  the ranking `carry > proof` reverses.
- The page contradicts itself on which routes carry:
  Option C says "for a commit real Git built it is the scratch index that Git staged into" (`:1195-1196`),
  and the answer to Finding 6 says "The shapes real Git builds keep the read" (`:1860-1861`).
  The question's "for each path the commit staged" does not say which.
- What a person sees is the same under options 1 and 2 (page `:1261-1263`);
  the example of option 1,
  "the next status reads only what the index's own time makes racy",
  is true and says nothing,
  because after a `git commit -a` that is every landed file (page `:891-894`).
- Text defects for any version that is asked:
  "(the section 'What a plain `git status` reads after a landing')" and
  "decided by what follows this question" point at text outside the question;
  "the plan page's line ... from the capture" has no explanation;
  the options are elided in the saved file.

### Does a record decide it

No.
The 2026-11-08 amendment that made the proof the rule is in `doc/planning/cli-git-main-commit-within-native-plus-five.md:316-323`
and cites a handover section that no longer exists (`rg` over `doc/handover` finds no such heading);
the page says "No decision record settles stat-data handling" (`:2390-2391`),
and `rg 'stat data'` over `doc/decision` finds only two clone-rung records about another matter.
The owner's bounds that bear are "commits vs native git should not take 5s longer"
(`doc/planning/cli-git-main-commit-within-native-plus-five.md`,
near its top)
and "Agents should never wait on each other on commits or merges" (`doc/decision/cli-git-concurrent-commits.md`):
the page's own measurement puts the walk,
filed as issue 6744,
and not the proof,
across the first bound (page `:1034-1050`).

### What has to happen instead

1. Measure the premise on both routes,
   in a throwaway repository,
   with the script already kept beside the page
   (`.../evidence/landing-cost-beside-native-git.ts`):
   capture the private index of one wrapped `git commit -a` and the scratch index of one commit real Git builds (an amend or a
   merge) before the service removes them,
   and compare each entry's nine fields with the file's `lstat` after the landing.
   Report how many paths match,
   for each route.
   Positive control:
   edit one file after it was staged;
   its entry must differ.
2. Correct the page:
   the sentence at `:2224`,
   the contradiction between `:1195-1196` and `:1860-1861`,
   and the "2,340 to 3,890 ms" wording.
3. Then either ask with these changes or pick with the veto open (the options differ in lock-hold time of tens of milliseconds
   and in a protocol change;
   what the person sees is the same):
   put the three options in full in the question;
   say first that what `git status` prints afterwards does not change between options 1 and 2;
   state the measured share of paths that carry,
   per route,
   in place of "reach the same clean entries";
   say the 69 ms is two single landings' difference and what it contains;
   replace the pointers to other sections with their content (the three situations that keep today's proof,
   adopted with the veto open);
   explain "plan page" and "the capture" or drop them;
   and keep the walk (issue 6744) apart in one honest sentence:
   about 2.5 s of one landing,
   and the rest unattributed.

## Question 6: SWEEP-ORPHAN, whether the sweep also clears a scratch folder whose launcher never reached its end: TAKE THE DEFAULT (already answered)

The owner answered it today,
so it is not asked.

### What the question says and where it comes from

`doc/handover/briefs-written-by-rounds-2026-11-30/picks-of-the-questions-file-lines-2701-to-13083-checked-against-their-records/picks.md:471-564`
(the heading `SWEEP-ORPHAN`,
at `:476`),
saved to `~/temp/agent/merge-owner-digest-2026-11-29/stretch-ten/questions/sweep-orphan-question.txt` at 07:54.
The ledger's row for it was written at 14:2x,
before the answer,
and its later additions do not mention the answer.

### The record that decides it

`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:3650-3682`,
section "The owner confirms the two picks:
the documented link step,
and the expiry for a killed launcher's scratch:
2026-11-30 at about 14:36":
"The options were 'Let the expiry take it (Recommended)' and 'The sweep clears it too'.
The owner chose:
> Let the expiry take it (Recommended) whose text read:
> 'nothing is built.
> A folder a killed launcher left goes when the 24-hour rule reaches its files.'"
The section before it (`:3631-3648`) records why the saved text's ranking reason does not hold:
"a `keep/` the sweep leaves is taken a day after its last change all the same.
> What the sweep would buy is the folder's disk some hours earlier,
> at the price of a second owner of one folder."
The owner's earlier words agree:
> `doc/decision/scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md`
("The coordinator has the responsibility of organizing/rewriting reports,
> logs,
> and measurements that are sorta permanent into the main repo").

### Facts in the saved text that do not hold

- "the sweep keeps a killed run's `keep/` for a reader while the expiry keeps nothing of it":
  false.
  The expiry takes `keep/` a day after its last write whichever option runs
  (`doc/decision/scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md:17-22`).
- The README citations are stale:
  `README.md:1298` and `:1744` of `package/pi-shared/subagent-driver` say nothing about scratch folders.
  What they meant is `:1873-1888` ("The launcher clears it,
  and not `remove-finished-worktrees`" and "waits for the owner")
  and `:2378` ("A run's scratch folder is not this command's to remove or to make").
- "reads every fact the clearing needs ... which are the readings that command already makes":
  not shown.
  The sweep's process check covers only the worktree,
  the run's attempt folders and a review's folder
  (`src/finished-worktrees.ts`,
  `ownFoldersOf`;
  `src/remove-finished-worktrees.ts:336-350`),
  and neither file names a scratch folder;
  `clearScratchFolderOfARun` takes its own `unitEnded`,
  `ownWorkStillRuns`,
  a newer-attempt read and a process read of the scratch folder
  (`src/scratch-folder-of-a-run.ts:350-420`).
- `AGENTS.md` rule `NLK` is about concurrency,
  "one owner per item" as a lock-free technique;
  it is cited as if it fixed who owns a folder.
- "346 folders" is real (`src/finish-a-run.ts:346`,
  `README.md:1877`);
  it is a count from before the launcher cleared folders.

### What to do

Nothing is asked.
The README sentence "what is to become of a folder whose launcher was killed ... waits for the owner" (`:1885`) is stale:
the owner chose,
and it should say so.

## Observations outside the six questions

### The expiry the owner relied on is not taking old scratch here, cause unknown

Question 6's answer rests on "the 24-hour rule reaches its files".
Read at about 19:35 (counts,
not a cause):

- `/etc/tmpfiles.d/` holds no `temp.conf`,
  where the records say it is
  (`doc/decision/scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md:14`,
  and the answers record `:3636`,
  written today).
  The account's own `~/.config/user-tmpfiles.d/temp.conf` (file time 2026-11-26 18:37) holds `e %h/temp - - - 24h -`,
  and `systemd-tmpfiles --user --cat-config` lists it.
- Of 912 folders named `*-scratch` under `~/temp/agent`,
  190 hold an entry besides `keep/`;
  162 of those 190 have a top-level folder time older than 24 hours,
  the oldest 313 hours.
  The oldest one holds a file whose access,
  modification and change times are 2026-11-13,
  2026-11-13 and 2026-11-17.
- The user clean unit's journal for 2026-11-29 on shows "Starting ..." and "Finished ..." and nothing else.
  Its last run ended 05:24 today.
- I did not run `systemd-tmpfiles`,
  and I do not know why those files stand
  (the answers record of 2026-11-28 shows `systemd-tmpfiles` skipping a folder AppArmor refused it a lock on,
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:2272-2301`,
  which is one possible cause and not shown here).

If the expiry does not reach these folders,
"let the expiry take it" is the owner's choice resting on a rule that is not working,
which is a defect we control,
to be found and fixed,
and not a new question.

### Records that quote the old rule

The two decision records quote `/etc/tmpfiles.d/temp.conf` and a `d` line for the home folder's `temp` with age `24h`
(the home written out in full there,
`~` here).
The rule that exists is the account's own `e` line above.
A note with the current value and the date is owed in each (the repository's rule on moved identifiers in a historical record).

## Not verified

- Issues 6744,
  6788,
  6290,
  6566 and 6618:
  no network call was made,
  so whether each exists and what it says is taken from the repository's
  own text (`doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md:1-60`,
  `doc/handover/questions-for-the-owner.md:1240-1262`,
  `package/pi-shared/subagent-driver/README.md:1877`).
- Whether the staging index's stat data equals the files' on either route:
  it needs a run and a capture,
  and this read ran nothing.
- Whether the 2026-11-08 amendment of the stat-data rule was the owner's:
  the handover section it cites is gone;
  no record in `doc/decision` shows an owner answer.
- Question 2's "second reason":
  the folded design is not built,
  so it cannot be read.
- Whether the gate container,
  which also reads a command's whole line as `0::/`,
  runs the forced-act controls as root:
  only the guest arms' statement (`e2e/README.md:3505`) was read.
- The cause of the old scratch folders standing.
- The text of the two gate reads of the landing page,
  and the whole of `doc/handover/questions-for-the-owner.md`:
  only the page's answers to the reads and the entries found by search were read.
- Only plain `git` reading verbs,
  `rg`,
  `sed`,
  `stat` and read-only `systemctl --user` and `journalctl --user` were run.
  One `systemctl --user status` printed this machine's host name to the reader's terminal;
  it is not copied into this file.
