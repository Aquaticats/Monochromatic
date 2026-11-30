# Gate read of the proposal page on the holders an account cannot see

Status:
a second-pass read,
unapproved and not final.
It is written by a Claude Sonnet reviewer,
the same vendor as the page's writer,
so it is a second pass and not an independent review.
It decides nothing and changes nothing in the repository or on this machine.

Page read:
`doc/planning/cli-git-zfs-two-forces-and-the-holders-an-account-cannot-see.md`,
merged as `6700756c3e`,
every line.
Read whole:
the page;
the owner-answers record sections "What force does ...",
"How two forces end holders ...",
"Picks the session took without asking" and the two sections "Two forces destroy the origin snapshot ...";
the authority record,
the holder-scan record,
the step-17 acceptance,
the root-modes eleven choices,
the one-program record;
the alpha.58 review's Findings 2,
3,
7,
8 and 16 and Points 1 to 3;
and the wrapper code and specification lines the page cites.
Read whole in the two-forces design:
lines 1 to 1330,
1425 to 1840,
2165 to 2450,
2606 to 2820,
3455 to 3660 and 4468 to 4993.
Searched by keyword only,
not read:
lines 1330 to 1425 (arm logs),
1840 to 2165 (Questions 4 to 6),
2446 to 2606,
2821 to 3454 ("What the gate read got wrong" and rounds 1 to 3) and 3658 to 4467 (rounds 5 to 10).
The brief asked for the design whole;
I did not manage it,
and "What I did not check" says what that leaves open.

How each claim below is marked:
"measured" is a read of this machine on 2026-11-30 (counts only,
no signal,
no privilege,
no unit started),
"read" is taken from a file at the path and lines given,
"inferred" is my reasoning from what I read,
not run.
I ran no test and no build,
and no wrapper command,
so every statement about what the code does is read or inferred.

The findings are ordered by seriousness:
five block asking the owner,
ten should be fixed first,
seven are minor.

## What I measured, before the findings

The page's shell loop,
run again at 2026-11-30T06:17:41-05:00:
`readable 418, unreadable 735, total 1153` (the page:
`353, 733, 1086` at 05:48:39).
The unreadable count agrees within two;
the readable count moved with churn.

A read-only Python walk a few seconds later,
counts only:

- `/proc` entries 1,158:
  426 this account's,
  732 another account's.
- per-process `ns/mnt`:
  423 readable,
  735 refused with `EACCES`,
  5 of the refused this account's own.
- per-thread `ns/mnt`:
  5,214 threads,
  4,127 readable,
  1,087 refused (the page:
  1,064 refused).
- distinct mount namespaces among readable links:
  10,
  nine holding this account's tasks only,
  one holding two processes of another account.

A third pass split the refused process links by the `Kthread:` line of `/proc/<pid>/status`:
733 refused = 685 kernel threads + 48 user-space tasks.
The 48 are 43 tasks of another account and 5 of this account.
User-space tasks whose link is readable:
455 (453 this account's,
2 another account's).

A fourth pass opened `/proc/<pid>/mountinfo`,
which is not ptrace-gated here:
it opened for every entry of another account (725 in one pass,
726 in the next),
and for the 43 user-space tasks of another account whose `ns/mnt` link is refused,
42 returned a non-empty table (41 with ZFS rows,
this machine's root being ZFS).
For this account's own 5 refused tasks,
the table is readable too.
`findmnt --task <a task of another account> --types zfs` answered with rows,
unprivileged.
By contrast `cwd`,
`root` and `fd` of other accounts' tasks were refused for 723 or 724 of 725 entries.
`/proc` is mounted `rw,nosuid,nodev,noexec,relatime` (no `hidepid`),
`ptrace_scope` is 1,
kernel `7.3.6-3-cachyos`.

Installed state,
re-read:
`/usr/libexec/monochromatic-git-policy-cli`,
`/run/git-worktree-clone-mount-results`,
`/run/git-worktree-clone-mount-readiness` and
`/etc/systemd/system/reconcile-git-worktree-clone-mounts.service` are absent;
no zedlet link of the hook's name;
`zfs list` names no worktree or clone dataset.
The page's "not installed" paragraph holds.

Quotations:
I compared all 30 marked quotations with their files by script.
All 30 are verbatim at the lines given.
That check proves the words only;
most of the findings below are about what the page does with them.

## Findings that block asking the owner

### Finding 1: Question 2 asks about a state the removal cannot reach, and the records already answer it

Seriousness:
blocks asking the owner.

Where on the page:
"Question 2:
what a removal does when root does not answer" (line 997),
its facts (lines 999 to 1009),
and its three options (lines 1011 to 1070).
Line 1005 to 1007:
"no record says what the removal does when the window passes with no answer."

What is wrong.
The removal's own order files an `unmount` request to the root handler and waits for its receipt
before the act,
before any holder scan and before any destroy.
Read:
`removal_completion.rs` `the_ordered_removal` calls `start_the_removal_with_force`
(which goes through `removal_entry_unmount_and_plan.rs`,
`request_the_unmount` then `verify_the_answer`) and only afterwards the act and the scans;
`SPEC.md:6409` to `:6410` ("the unmount is the one request the route files either way").
The design and `SPEC.md:6935` to `:6937` say the act is asked "before the removal's first unmount request";
the code asks it afterwards (alpha.58 review Finding 3,
`review.md:173` to `:179`,
and my read of `removal_completion.rs`),
so the code,
not the prose,
decides the order here.
With no handler answering,
the removal stops at that wait with the last observation,
the request and the way to inspect the handler;
nothing is destroyed (read and inferred,
not run).
So Option A and Option C ("go on with the account's own scan",
"go on silently,
as today") describe a path that does not exist:
the blind destroys the options describe come after the unmount receipt,
never without it.
The page's own example ("a machine where the handler was never installed ... The removal destroys the snapshots")
cannot happen.
A clone cannot exist there either:
the add's preflight needs "a current handler readiness report for this boot" (`SPEC.md:5052`),
which is also why the page says no clone stands on this machine.
Option B's disqualifier ("this machine included,
every `--force --force` removal refuses") is therefore vacuous:
the refusal it names is the built behaviour,
and no clone is lost to it.

The records also say what a removal does when root does not answer,
and the page cites none of them:

- `doc/planning/cli-git-zfs-worktree-design-proposal.md:1789` to `:1793`,
  "Waiting and refusal":
  "For timeout,
  show the last observation,
  the matching request and how to inspect the handler ...
  A deadline is not cancellation:
  the durable request may act later."
- `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
  "V2.
  What a receipt without its scan file means" (`:3051` to `:3057`),
  adopted with the owner's veto open inside the design the owner accepted on 2026-11-23:
  "a refusal of the removal at the step that needed the scan",
  ranked refuse over retry over unknown.
  Its transport section says "a missing file is a missing answer,
  never a clear one" (`:1579`).
- `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:2346` to `:2351`
  and `:1523` to `:1525`:
  four periods without movement read as a dead handler,
  "the removal cancels itself and leaves the plan" (a pick with the veto open,
  decision 9).

A second fault inside Option A:
the request stays standing while the removal goes on.
The authority record lets root end processes "only while the very command that asked is still running"
(`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:190` to `:194`),
and the removal lives while it goes on blind,
so a handler that answers late can end another account's or a system unit's task during a removal that has already
moved past root.
Option A's text says "decisions 1 and 2 are not delivered" and not that they may be delivered late and uncoordinated.

What would mend it.
Drop Question 2 as a question.
State in the page what the records and the built order already do (unmount wait,
timeout report,
V2's refusal,
decision 9's cancel) and name V2 and decision 9 as the veto-open defaults the owner may overturn.
If a question remains,
it is whether V2's "refuse" stays,
put with the example of a handler that is installed and idle.

### Finding 2: Question 1 is put as undecided, while the owner's decision 7 and the accepted forced-removal design speak to it

Seriousness:
blocks asking the owner.

Where on the page:
"The one thing no record decides" (line 281,
and the lines 283 to 314 under it),
the facts of Question 1 (lines 905 to 923:
"What it never decided is whether this class ... counts as that residual or as a stop"),
and Option A (Recommended) at line 925.

What is wrong.
The page says no record decides the case,
and cites the design's `ForcedRefusal::Blind` (lines 287 to 293) without saying what that refusal is under.
The design lists the blind read,
"a scan that did not read every namespace",
first among the eleven refusals that survive two forces
(design `:1026` to `:1031`),
and says of the eleven that the owner's "Keep all three" answer decided them all
(design `:2187` to `:2189`:
"so the eleven ... are all decided").
The record says the question "also listed eight states the act cannot read or cannot finish,
which stay refusals because force has nothing to pass there" (`owner-answers-of-2026-11-28-...md:841` to `:842`),
and that "the eight are covered by the question's text and by nothing more" (`:1277` to `:1280`):
unapproved beyond that text,
and not undecided.
The record's second guard names "the holder scans" among the proof checks that still run (`:833` to `:840`),
which the design glosses as "still refuse what they cannot prove" (design `:2216` to `:2218`).
Whether an unreadable link is a "blind read" in that list,
and whether "the holder scans" guard covers an incomplete scan
and not only a scan that saw a holder,
neither the record nor the design says,
and the handover entry that recorded the round's pick
reads the guard as the round's own ("two forces do not loosen ... the holder scans",
`doc/handover/questions-for-the-owner.md:6228` to `:6240`).
So the honest state is an unstated conflict,
not a gap:
the design's list keeps the refusal,
the built release and `SPEC.md:10370`
("An incomplete read makes the result not clear without refusing a removal by itself,
which is the destroy-anyway decision's residual") do the opposite,
and the forced design marks the question "a reading rather than a decision" (V2,
`...design.md:1603`).
One more fact the page leaves out:
`plan_the_forced_removal`,
where `ForcedRefusal::Blind` lives,
has no release caller
(design `:4745` to `:4750`:
"still reached by no release call"),
so the refusal is designed and not wired,
and Option C asks for something to be built.
Two recorded rules point the same way as the list,
and are analogies and not decisions of this question:
the step-17 acceptance says the accepted forced removal "refuses before ending anything when it cannot enter or read a holder"
(`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:35`,
said of a holder already found),
and the proposal says "If an inspection cannot prove its result,
refuse instead of falling through to Git's recursive removal for a managed slot"
(`doc/planning/cli-git-zfs-worktree-design-proposal.md:1831` to `:1833`,
said of nested mounts and datasets);
the sibling deferred-destroy check treats an unreadable mark as marked (`doc/decision/cli-git-zfs-deferred-destroy-refusals-and-the-early-look.md:100`).
The page's recommended Option A takes the side the design's list does not take,
and the question does not tell the owner that A is that departure.

What would mend it.
Put Question 1 as the amendment it is:
the guard "the holder scans still refuse what they cannot prove",
read at its word,
refuses every two-force removal on this machine (48 user-space tasks the account cannot read,
always),
so which narrower reading does the owner want.
Cite decision 7 and the design's list,
the V2 passage and `SPEC.md:10370`,
and say the records point two ways.
Mark the step-17 and proposal sentences as analogies,
or drop them.

### Finding 3: Question 1's measured premise misstates what the account can see

Seriousness:
blocks asking the owner.

Where on the page:
lines 53 to 58 ("every task of another account and every task of a system unit is a link this account cannot read"),
lines 362 to 371 (three consequences),
the facts of Question 1 (lines 908 to 913),
and Option C's cost (lines 980 to 983).

What is wrong (all three points measured here,
see the top).

First,
the headline count is dominated by kernel threads.
Of 733 refused process links,
685 are kernel threads (`Kthread: 1`),
which have no working directory in a clone and hold no copy of it.
The user-space tasks the account cannot read are 48:
43 of another account and 5 of this account.
"733 of 1,086" tells the owner a blind class fifteen times the size of the one that can hold a clone.
Option C still refuses everywhere here (48 is never zero),
so its disqualification stands,
but the owner is asked to weigh numbers that are the wrong ones.
Option C says "most of them processes with no connection to the clone";
most are kernel threads,
which no clone can reach.

Second,
the page says the class "cannot be seen" by the account,
and the door "that can see" is root's.
For mount tables that is false on this kernel.
`/proc/<pid>/mountinfo` is readable by this account for every task,
including the 42 other-account user-space tasks whose `ns/mnt` link is refused.
What the account cannot read is the namespace identity link,
the `root` link,
`cwd` and `fd`.
A holder that is a copy of the clone in another account's mount namespace can therefore be seen by the account,
from that task's own table,
without privilege (measured as a readable table;
untested against a real holder,
since none exists here).
The page never considers it (see Finding 12),
and Question 1 states as fact that only root can see the class.

Third,
"every task of another account" (line 54) is not what the page itself measures:
line 354 to 355 says one namespace holds "two processes of another account" that the account can read,
and so it does here.

What would mend it.
Restate the measurement as user-space tasks (48 here,
split by account),
say how many are kernel threads,
say what `mountinfo` allows,
and rewrite Question 1's facts from those.

### Finding 4: the scan spends its finding budget on unreadable links before it reads any namespace, so on this machine the account's scan can list no holder at all

Seriousness:
blocks asking the owner,
and a defect of the wrapper that should be filed (read and inferred,
not run).

Where on the page:
the quotation at lines 408 to 418 (`if !budget.take() { break; }`),
the count at lines 348 to 351 ("1,064 refused"),
the claim at lines 365 to 366 ("the scan's view is about a third"),
and Question 1's "Each unreadable link is recorded,
and the removal goes on" (line 914).

What is wrong.
`holder_scan.rs:98` sets `MAXIMUM_DETAIL_LINES` to 1,024,
and `scan_holders` (`:336` to `:346`) spends that one
`DetailBudget` on every unreadable thread link before it reads any namespace.
The listing pushes every refused thread,
kernel threads included,
with no filter
(`mount_namespace_tasks.rs:517` to `:600`).
After 1,024 refused threads the budget is empty:
`scan_one_namespace` then fails `budget.take()` at the first mount of the clone it meets (`holder_scan.rs:422` to `:425`),
keeps nothing,
and the loop stops (`:350`).
This machine's refused threads are 1,087 now and 1,064 in the page's own count:
both exceed 1,024.
By that reading (read and inferred,
not run) no holder is listed,
readable or not,
`scan.holders` and `scan.own_mounts` stay empty,
`the_holder_lines` is empty,
and `removal_act_the_order_asks_for.rs:69` to `:72` returns `Ok(())`:
"a scan that named none asks nothing".
The only trace is one `DetailsPastTheBound` incomplete read.
`holder_scan_tests.rs:596` to `:630` asserts the intended behaviour for a flood of namespaces
("a holder after the budget is in no list") but none covers a flood of refused links,
and SPEC's flood case names namespaces,
not kernel threads.
The count in the stop sentence would also be capped near 1,025 (inferred),
not the true count the page's Option A promises to print.
The page quotes the very lines and compares 1,064 with nothing.

What it changes.
The page's frame is that the account's scan sees readable holders and misses unreadable ones.
Here it names none.
A readable holder,
such as a sandbox of this account's own,
is destroyed under as well.
That is true of the unforced path too,
and I found no recorded decision that accepted it (inferred).

What would mend it.
File the defect (a defect we control:
fix it,
do not ask).
Mending options for the owner of the code:
keep unreadable findings in a budget of their own,
or count them without listing,
or skip kernel threads (`Kthread: 1`).
Have the page's author run a control on a fixture with 1,100 refused links and one readable holder,
and state the result.

### Finding 5: an owner attribution with no words of the owner's

Seriousness:
blocks asking the owner (by the brief's rule;
the likely source is a coordinator's brief).

Where on the page:
lines 626 to 632:
"which is the second example the owner asked this page to design for ('a system service with its working directory in it')";
repeated as the measure of the ranking (lines 835 to 837) and as the example of Question 2 ("a clone a system service holds").

What is wrong.
I searched `doc/handover`,
`doc/decision` and `doc/planning` for the phrase and for "container of another account":
the words occur only on this page.
No record shows the owner asking for these two examples.

What would mend it.
Say "the brief's example" or cite the message that carried it.

## Findings that should be fixed before asking

### Finding 6: the ranking, the questions and the built order disagree

Seriousness:
should be fixed before asking.

Where on the page:
"What each delivers,
ranked" (lines 833 to 894) against "The questions for the owner" (lines 896 to 1078).

What is wrong.
There are three rankings.
The five candidates are ranked (widened root read,
root scan,
root does the whole act,
pool's refusal,
stop on every link).
Question 1 recommends destroy-anyway,
which is the page's own fourth-ranked candidate,
and Question 2 ranks something else.
The three highest-ranked candidates are put to nobody.
The page says the widened read's privacy question "is not put to the owner here because it is not needed to answer either question"
(lines 1098 to 1100),
yet it ranks that shape first;
a first-ranked shape whose gate is unasked is not a ranking an owner can use.

Ranking 1's delivery claim fails in the built order.
The widened read "delivers both examples ... the service whose working directory is in the clone is named and ended too" (lines 842 to 846).
A holder with a working directory in the clone in the host namespace makes the removal's own unmount answer `EBUSY`,
and `removal_completion.rs` returns that stop before the act is asked
(alpha.58 review Finding 16,
`review.md:517` to `:546`;
read again in `removal_completion.rs:121` to `:130`);
the person gets `UnmountFailed` with a sentence that names no holder
(the design's "before its first unmount request" is stale prose;
the code order is the unmount first).
No scan,
root's or the account's,
runs for that holder.
`SPEC.md` names the same limit for the scan itself:
"the reader's own namespace is reported as its own mounts and names no process:
a working directory,
an open file or a mapping that holds the clone there is a holder `umount` refuses on and this scan cannot name"
(`SPEC.md:10446` to `:10450`).
The page narrows this to "while no mount of it stands in any table" (lines 627 to 630);
the limit is wider.

Ranking 3 ranks a shape that two owner answers decline.
"Root does the whole act" is "The removal hands the act to the root mode and lets the request outlive the caller",
which the design does not choose (design `:934` to `:944`) and the owner declined by choosing "Detach first (Recommended)"
(`owner-answers ...:756` to `:777`),
and it reverses "A:
only while the command lives" (authority record `:190` to `:194`).
The page says the second,
not the first,
and still ranks the shape above two shapes that break no record.

What would mend it.
Put one ranking that the questions follow,
drop or mark as declined the shape two answers declined,
and say that path holders stop at the unmount unless the order changes.

### Finding 7: candidate texts hide what an ending can reach, and what stands between a wrong reading and an ending

Seriousness:
should be fixed before asking.
It would block if a candidate were put to the owner as an option;
the page ranks them in its body,
so the owner reads them.

Where on the page:
"What of another account's or the system's it could end ..." (lines 595 to 614,
"exactly the holders decisions 1 and 2 name"),
lines 772 to 781 (the widened read),
lines 815 to 821 (root does the whole act),
and "What it needs installed or allowed" (lines 567 to 594).

What is wrong.

The built act signals one representative thread per namespace,
chosen by thread number,
not the process using the clone,
and the lowest-numbered thread of a shared namespace is a bystander
(alpha.58 review Finding 2,
`review.md:120` to `:169`;
Finding 8:
nothing checks the number is still in the scan's namespace,
`review.md:362` to `:382`).
The page's four safeguards (nonce and GUID,
the pin,
the mounting rule,
the requester's pin) omit this,
and omit the check the accepted forced design requires:
the pinned task's namespace is read through the pidfd and must equal the scan's
(`...forced-removal-holders-ended-and-caller-spared-design.md:1520` to `:1545`,
steps 3 and 4).

For the page's own container example,
decision 3 as decided ends every task of a locked namespace,
not one
(`owner-answers ...:808` to `:809`;
design `:446` to `:463`,
`:1811` to `:1813`:
"everything the sandbox or container had not saved");
the built act ends the representative thread of it (alpha.58 review Finding 3,
`review.md:182` to `:185`).
The candidate text states neither.
A rootless container's mount namespace is owned by its own user namespace,
so it is the locked case.
Candidate 1's text,
and Question 1's example,
never say a container's every process can be ended.
The design also accepted that "a yes to question 1 covers ending another account's task and nothing else" (design `:2911` to `:2914`),
so "exactly the holders decisions 1 and 2 name" is a claim about the scope of a yes the page cannot make for decision 3's reach.

The design's "unit the root handler itself runs under" lets every other task of that unit be ended (design `:2672` to `:2737`);
the page lists nothing of it.

For "root does the whole act",
the never-end set is read from the requester's own control group
(design `:976` to `:1007`);
a request that outlives its writer has no live requester to read it from.
The text says "less stands between" but not that the manager,
pid 1 and what stands above the requester's unit lose their guard unless the request records them.

For the widened read,
the added victims are any process holding a descriptor or working directory in the clone:
a backup or indexing job,
an editor,
a service with `WorkingDirectory=` there.
The text says "a task that holds only a reference" and gives no example of whom.

"What it needs allowed" omits the AppArmor profile.
`/etc/apparmor.d/zed` (read) grants `capability sys_admin` and no `sys_ptrace` or `kill`;
`/etc/apparmor.d/local/zed` is absent.
The owner's step-19 answer "Rules in local/zed" lists exec,
`dac_read_search` and the mount rules only
(`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md:101` to `:112`),
and every zedlet inherits them.
Reading another account's `ns/mnt` and `fd` needs CAP_SYS_PTRACE,
and signalling needs CAP_KILL (`capabilities(7)` here),
so candidates that read as root through the ZED hook need new rules for ZED and every zedlet.
The committed measurement that a root handler without CAP_SYS_PTRACE names zero holders
(`SCAN unreadable-link incomplete=235 holders=0`,
`package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md:207`,
explained at `:224` to `:231`) shows the cost of a missing capability.
Read,
not measured:
root under ZED's profile may be as blind as the account.

The page says of candidate 1 "Nothing here gives up a rule the project kept" (line 624) and calls the privacy change of the widened read
unasked,
but the accepted design publishes root's scan text,
with other accounts' mount points and task numbers,
in a root-owned `0644` file anyone can read (V1,
`...design.md:1567` to `:1570`,
`:3042` to `:3049`).

How a person reaches root without a password dialog is not said.
The ZED route needs ZED running (the step-19 record says it is disabled),
and the 2026-11-26 record has the agent enable
it with `sudo` (`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md:27` to `:34`),
not through the system manager's or polkit's authorization.
`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md` is why that matters here.

What would mend it.
For each candidate say:
which tasks it ends (a representative thread,
or every task of a locked namespace,
by state),
what each safeguard is,
and which AppArmor and capability additions it needs and who inherits them.

### Finding 8: records on root modes, privilege, delegation and holders that bear on the page and are not cited

Seriousness:
should be fixed before asking.
The page cites seven records (the 2026-11-28 owner answers,
the design,
the authority record,
the holder-scan record,
the two root-modes records,
and the design proposal once).

Bear on the questions and not cited:

- `doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:30` to `:38`:
  the owner's acceptance of the forced removal design,
  including "refuses ... when it cannot enter or read a holder".
- `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`:
  the accepted design with V1 (the scan carried in `/run/git-worktree-clone-mount-results/<guid>.holder-scan`,
  root-owned `0644`),
  V2,
  V3 (the caller and force word as two clone-local properties),
  V4,
  and the pin-then-read order.
  It already specifies the carrier the page calls "unbuilt" and "a request kind the property grammar does not have".
- `doc/planning/cli-git-zfs-worktree-design-proposal.md:1761` to `:1793` ("Waiting and refusal") and `:1831` ("cannot prove its result,
  refuse").
- `doc/decision/cli-git-zfs-worktree-design.md:67` to `:70`:
  the owner's words,
  "Kill or otherwise remove or destroy the holders whenever --force is specified" (one force),
  and the never-end set.
- `doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md`:
  the owner's rule that a destructive command is refused and an opt-out runs it;
  two forces are that opt-out.
- `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:196` to `:206` (this file is cited,
  this section is not):
  "A cancellation after part of the history is gone:
  mount again and report",
  which decides what a head-destroy refusal leaves,
  and the page's Option A "what it gives up" describes it as an open loss.
- `doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md:101` to `:112`:
  the ZED hook's AppArmor rules.
- `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`:
  cited on the page only as "the 2026-11-26 record",
  without a path (lines 545 and 1084).
- `doc/decision/cli-git-zfs-delegation-forbids-allow.md`:
  what the route's account may hold (no `allow`),
  so a candidate that needs a new grant cannot grant it itself;
  the property write a scan request needs rides `userprop`.
- `doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md`:
  only the hook's name selects a mode.
- `doc/decision/cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md:49` to `:53`:
  the owner's stated cost that root then runs the whole wrapper's code,
  which the page quotes around but does not name.
- `doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`.
- `doc/planning/cli-git-zfs-root-modes-in-the-one-wrapper-executable-design.md`:
  the design the page says it read,
  never cited.

Not decision records but bear on it:
alpha.58 review Findings 2,
3,
8 and 16 (the page uses Finding 7 only),
and the package document with the committed `unreadable-link` measurement named in Finding 7 above.

What would mend it.
Cite the ones that decide (the first,
second,
third and fourth bullets are the ones Findings 1 and 2 turn on).

### Finding 9: the page narrows what the records say one force does

Seriousness:
should be fixed before asking.
(By the brief's rule a decision stated more narrowly than its record is blocking;
I rank it here because the sentence is a parenthesis in a candidate and neither question depends on it.
It would block if it stays in a text the owner is asked to approve.)

Where on the page:
line 563:
"The removal then refuses (one force or none) or hands those holders to the act (two forces)".

What is wrong.
The records give another account's and a unit's tasks to the root handler for a single `--force`
(authority record `:27` to `:37`;
the design's table,
`:471` to `:478` and `:528` to `:535`;
the owner's words of 2026-11-19,
`doc/decision/cli-git-zfs-worktree-design.md:67` to `:70`;
the proposal,
"The project gave one supported `--force` a second meaning",
`:1802`;
and the one-force pick with the veto open,
`owner-answers ...:283` to `:299`).
The built release ends none at one force,
and the alpha.58 review says no record narrowed the pick (Finding 3,
`review.md:198` to `:201`).
The page's two decisions are called two-force throughout,
and its questions say nothing of one force.

What would mend it.
Say what the records give one force,
and say the page's questions are about two forces only.

### Finding 10: the status of each decision is blurred

Seriousness:
should be fixed before asking.

Where on the page:
lines 39 to 48 ("both are answered the same way"),
lines 94 to 99,
lines 172 to 199,
lines 281 to 314.

What is wrong.
Decision 1 is "taken from the record as stated in a question ... unapproved beyond that text"
(`owner-answers ...:800` to `:818`;
design `:77` to `:82`,
`:1580` to `:1590`):
the owner did not veto it,
which is not an answer.
Decision 2 is an owner choice ("End it too").
The pid 1 refusal,
the handler's own unit exclusion and the restart reading are session picks with the veto open
(`owner-answers ...:1202` to `:1212`,
`:1251` to `:1280`).
The never-end rule (line 177) is "the design's own rule" and the page says so;
the blind read refusal is under decision 7 (Finding 2).
A page that asks the owner to settle questions about "decisions 1 and 2" should say which is a vote and which is silence.

What would mend it.
One line per decision:
owner's choice,
unvetoed text,
or session pick with the veto open,
with the record's line.

### Finding 11: Option A's command is not the command, and the page does not say who can run it

Seriousness:
should be fixed before asking.

Where on the page:
Question 1,
Option A (lines 934 to 935 and 947 to 950),
and lines 641 to 645 (candidate 2).

What is wrong.
The command given is `monochromatic-git-policy-cli zfs-root holder-scan --dataset <the clone>`.
The grammar is right (`SPEC.md:10477`):
`holder-scan --dataset <name> [--nonce <32 hex digits>]`,
and `<name>` is a dataset name,
not "the clone" as a path.
But the owner's choice 6 is no short name on the account's `PATH` (`doc/decision/cli-git-zfs-root-modes-the-eleven-choices-of-the-one-program-design.md:120` to `:129`),
and the repository's own sentences print "the words ...,
after the root-owned file's path,
as root" (`clone_slot_walk_refusals.rs:203`,
`identity_checks.rs:166`) and add that "nothing on this machine starts those words today".
So the printed text is not exact and,
on a machine like this one,
not runnable.
The page does not say who runs the root command or how root is reached.
This workstation's rule is that no agent or tool asks the system service manager or polkit for anything that needs authorization
(the brief's rule;
`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`),
and the 2026-11-26 record gives the agent `sudo` for host setup only,
not for a removal's follow-up,
so for an agent that typed the removal "the person must run a root command" is a stop that waits on the owner.
The page names none of this.

For a person with privilege and without the wrapper installed,
the manual pages installed here give a route:
`lsns --type mnt --output NS,PID,NPROCS` (the page says nothing of it;
`lsns(8)`:
"for non-root users it may return incomplete information,"
and it "is not able to see persistent namespaces without processes"),
then `findmnt --task <pid> --source <dataset>` per namespace (`findmnt(8)`,
`--task`,
`-N`:
"alternative namespace /proc/<tid>/mountinfo").
Read and tested on this kernel with counts only:
`findmnt --task` answered for tasks of another account without privilege.
`grep` of `/proc/*/mountinfo` for the dataset name is the same read.
These show a holder that is a mount copy;
none shows one that is only a working directory or an open file,
and neither does root's scan.

What would mend it.
Print the words as the repository's other sentences do,
with the root-owned path,
say they are not installed,
name who can run them,
and give the generic read as the way that works today for mount holders.

### Finding 12: plausible candidates the page does not design

Seriousness:
should be fixed before asking.

Where on the page:
"The candidates" (lines 547 to 831).

Candidate M1,
the account reads each task's own mount table.
How it works:
where `ns/mnt` is refused,
the scan opens that task's `mountinfo` (readable here without privilege),
and treats a row whose source is the clone's dataset,
with a mount id the reader's own table does not have,
as a copy in another namespace.
It names the task (number,
account,
mount point as that task sees it) and so replaces "blind" with "named".
Limits,
designed until they show:
it gives positives only,
because a task chrooted away from the clone renders a table without it and the `root` link that detects this is refused;
it works per task,
not per namespace,
because the identity link is refused (deduplicate by mount id);
it ends nothing,
the account cannot signal those tasks,
so two forces still hand the task to root (decision 1);
it fails under `hidepid=1` or `2`,
where other accounts' `/proc/<pid>` files are refused (`proc(5)`);
it misses the same classes root's mount-table scan misses (a namespace pinned by a handle,
a detached mount,
a working directory);
it was measured on this kernel only,
against no clone and no holder,
so it is untested against the case it exists for.
It needs no install,
no AppArmor change and no new carrier,
and it removes the need to reach root to name the container's holder.
It has no disqualifying problem I found;
it stands as a candidate and wants a guest arm.

Candidate M2,
refine Option C to user-space tasks (`Kthread: 0`).
It still refuses everywhere here (48 tasks),
so the page's disqualification of C stands;
the page should show it so the owner sees C refused for the right number.

Not designed and not checked:
`listmount(2)` and `statmount(2)` from an unprivileged account
(their man pages are installed;
`listns` has none here),
because I could not test them against another account's namespace.

What would mend it.
Add M1 as a candidate with these limits,
and make Question 1's first option the one that reads what the account can read.

### Finding 13: the questions bundle separable decisions, offer fixes as alternatives, and are not self-contained

Seriousness:
should be fixed before asking.

Where on the page:
Question 1 (lines 903 to 995) and Question 2 (lines 997 to 1078).

What is wrong.
Question 1 Options A and B differ only in one sentence.
The sentence in B sends a person to "the wrapper's own holder scan",
which the page says is as blind as the scan that missed the holder:
that is a defect of the wrapper's own words,
and a defect we control is fixed,
not offered as a choice.
So the live decision is destroy-or-stop (A or B against C),
bundled with a sentence fix,
and B exists only to lose.
Question 2 Options A and C differ only in one printed line,
and B bundles "refuse" with "wait the window".
The facts of the choice (refuse or go on;
print or not) are separable.

A person who has not read the page cannot answer either question:
"mount-namespace links",
"head destroy",
"namespace-read findings",
"the handler's window" and "the clone's own bound" are used undefined,
and the reader has no way to know which holders the options would meet.
Each option states what it changes and gives up,
and examples,
but none says what it needs installed or allowed:
Option A of Question 1 needs the root-owned file (not installed,
plan step 19),
Option A of Question 2 needs the handler's receipt wait.
Option A of Question 1 does not say it is the shape the owner refused on 2026-11-23 for a holder the scan can name
("kernel's 'dataset is busy' ... carries nothing",
`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md:57` to `:59`,
which the page itself says at lines 273 to 274 and not in the question).

Both rankings give one reason per adjacent pair by delivery,
and none by the work it takes.
That part holds.

What would mend it.
Split each question into its separable parts,
drop the options that are fixes,
define the terms in plain words,
and put the install and allow lines under each option.

### Finding 14: the page's "what it gives up" for the head-destroy refusal omits the recorded cancellation

Seriousness:
should be fixed before asking.

Where on the page:
Question 1,
Option A,
"What it gives up" (lines 941 to 943),
and candidate 3 "What it gives up" (lines 720 to 730).

What is wrong.
The page says the clone "stands as a plan and a clone nobody destroyed unless the person returns to that slot".
The authority record's "A cancellation after part of the history is gone" (`:196` to `:206`) decides the wrapper mounts the clone at its slot again
and reports each destroyed snapshot,
and the built stop sentence says "The clone stands with what this run proved about it"
(`removal_stop_sentences.rs:322`).
Whether that remount happens for the forced path is not stated on the page,
and it is what the person is left with.

What would mend it.
Cite the recorded decision and say what the built forced stop does.

### Finding 15: the pool's answer is not stated, nor that it cannot tell the account's blind class from a visible one

Seriousness:
should be fixed before asking.

Where on the page:
candidate 3,
"The pool's refusal is the evidence" (lines 691 to 730),
and Question 1's facts (lines 916 to 918).

What is missing.
What the kernel and the pool answer when a clone is held from another namespace is in the design's measured rows and in the committed guest evidence,
and the page states only "`EBUSY` names no process".
Read from them:

- a clone held only by a copy in another namespace,
  the caller's own copy already unmounted:
  `cannot destroy '<pool>/<dataset>': dataset is busy` (design `:1304`,
  `:1437`);
- a clone still mounted where the caller stands and held by a task of another account:
  `cannot unmount '<mount point>': pool or dataset is busy` (design `:1452`),
  which comes from the unmount and not from a destroy;
- the wording follows the caller's namespace:
  "`zfs destroy` unmounts the dataset from its caller's own namespace on its way even when it refuses"
  (`the_forced_act_guest_arms_tests.rs:2253`);
- the same refusal answers a mount detached while a working directory pins it and a namespace held open by a handle with no task,
  and root's scan names neither (`SCAN detached-mount invisible=true holders=0 destroy-refused=true`,
  `SCAN pinned-namespace invisible=true holders=0`,
  `package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md:214` to `:216`).

So the pool's word is one `EBUSY` for a holder the account cannot see,
one it can see,
and one root cannot see either.
It distinguishes none of them,
and neither does the unreadable-link count,
which is positive at every moment on this machine.
Question 1's Option A says the root command "prints the container's namespace,
its task and its mount point";
that is true only for a holder that is a mount-table copy,
and the sentence should say that root's scan can find nothing too.

What the page also leaves unsaid about the root mode.
`holder-scan` exists as a read (`holder_scan_mode.rs`;
`SPEC.md:10477`):
it "mounts,
unmounts,
destroys and records nothing".
No mode answers a scan request,
no mode of the handler sends a signal (no signal,
`pidfd` or `kill` in `worktree_clone_mount_handler/` outside tests),
and the request kinds are `mount` and `unmount` only (`clone_mount_intent.rs:58` to `:63`).
The carrier is specified by the accepted forced design (V1) and built by no round.

What would mend it.
Say what the pool answers in each shape,
that it cannot separate the classes,
and state the existing and missing parts of the root mode as above.

## Minor findings

### Finding 16: "One of those modes is the scan" (line 231)

Minor.
The quoted list of the owner's 2026-11-23 answer (`doc/decision/cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md:63` to `:68`)
names five modes and not `holder-scan`,
which came with plan step 9 and the 2026-11-23 holder-scan record.
What would mend it:
say that `holder-scan` is a mode by the holder-scan record and `SPEC.md:291`,
not by this list.

### Finding 17: "nothing else in it moves" (lines 255 to 258)

Minor.
The design widens the owner's amendment beyond a locked namespace to "an unenterable one whose tasks can be signalled"
(design `:1080` to `:1085`,
`:1117` to `:1128`),
as the session's reading;
the page says nothing else moves.
What would mend it:
add the design's extension and mark it as the session's reading.

### Finding 18: the cause of this account's five unreadable processes (lines 369 to 371)

Minor.
The page says a separate read found the five "in a user namespace this account can see and does not own".
Measured here:
the five are `systemd` (the user manager),
`(sd-pam)`,
`kwin_wayland`,
`polkit-kde-auth` and `keepassxc`.
Their `ns/user` link is refused too,
not readable.
Four have their `/proc/<pid>/ns` owned by root,
the sign of "dumpable" other than 1 (`proc_pid(5)`:
"the ownership is made root:root");
the fifth,
the user manager,
carries an extra capability.
The kernel documents both causes (`proc_pid(5)`,
`ptrace(2)` access mode,
SPEC "a task with more capabilities than itself").
`worktree_process_inside.rs:44` to `:52` records the same desktop processes ("`systemd --user`,
`(sd-pam)` and four more").
I could not reproduce the page's reading.
What would mend it:
replace the reason with the measured one,
or name the read that showed the user namespace.

### Finding 19: `hidepid` wording and the page's fall-through (lines 373 to 378)

Minor.
Only `hidepid=2` hides other accounts' entries;
`hidepid=1` leaves them listed and their files refused (`proc(5)`).
The page writes "`hidepid=`".
This also matters for Finding 12:
`hidepid=1` refuses `mountinfo` of other accounts too.
What would mend it:
write `hidepid=2` for "not listed" and `hidepid=1` for "listed and refused".

### Finding 20: the cost of a `cwd` read, and a committed measurement the page does not use

Minor.
The page prices the widened read by the old fdinfo read (hundreds of megabytes,
minutes;
`rules-every-pi-brief-carries.md:444` to `:452`,
fixed in alpha.15).
The wrapper already has a reader of `cwd` and `fd` for conversions and landed worktrees
(`src/native/process/process_use.rs`,
`worktree/worktree_process_inside.rs:29` to `:35`;
the measurement is at `:31` to `:34`),
measured at 95.5 to 137.7 ms for 1,567 processes.
It runs unprivileged and,
like the scan,
is blind to other accounts (`process_use.rs`:
"Only processes of the scanning account are reported as unreadable").
The page should name it and its measurement before calling the read "never made" on this route.
The page also does not use the one committed measurement of its central claim (Finding 7 above,
`incomplete=235 holders=0`).
What would mend it:
cite both,
and drop "never made" or say "never made by the removal's own route".

### Finding 21: candidate numbering slips

Minor.
Line 684 ("this page's fourth candidate takes:
stop when the pool itself says a holder stands") and line 872
("the fourth candidate delivers everything it does") mean the third candidate;
lines 1140 to 1146 call the two-shape family the second candidate where it is the fourth.
What would mend it:
number the candidates once and reread every cross-reference.

### Finding 22: small slips

Minor.
Line 242 says the authority record decides "the scope of every privileged act";
its two sentences decide duration and unmount reach,
not scope.
The page's "the 2026-11-26 record" (lines 545, 1084) has no path.
The count the stop sentence would print is capped (Finding 4),
which line 947 to 948 does not know.
What would mend it:
cite the paths,
say "duration and unmount reach",
and state the cap once Finding 4 is settled.

## The questions as I would put them

Put after the scan's budget is mended or measured on a fixture (Finding 4) and after M1 has a guest arm (Finding 12).
Question 2 of the page is not put:
the records answer it (Finding 1),
and I would state V2 and decision 9 as the defaults the owner may overturn.

### Question 1: which guard when the account's own scan cannot read every task

Context in plain words.
Before `git worktree remove --force --force` destroys a cloned worktree,
the wrapper looks for any process still holding the clone.
You kept the rule that this look "still refuses what it cannot prove" (2026-11-28,
"Keep all three").
Run as you,
the look cannot read the namespace link,
root link,
working directory or descriptors of 48 user-space processes on this machine
(43 of another account,
5 of yours),
though it can read their mount tables.
Read to the letter,
the rule refuses every two-force removal here.
Today's release goes on and destroys the clone's snapshot history first,
and the final destroy then fails if a holder stood.

Option A (Recommended):
refuse where the account can see a holder,
and report what it cannot read.
How it works:
the look opens each task's own mount table,
which the kernel lets this account read,
and when any table shows a copy of the clone outside this account's namespace it names that task and stops the removal;
once root's ending of another account's task exists,
two forces hand that task to it,
as decision 1 says.
A task whose table it cannot open is reported,
not refused.
Needs installed or allowed:
nothing.
Changes for good:
your rule reads "refuse what the account can read",
and the sentence names the holder's task and mount point.
Gives up:
a holder that is only a working directory or an open file,
or a copy in a namespace no task holds,
still reaches the pool's word,
with history already destroyed or the unmount refused first.
Example:
a container of another account holds a copy of the clone;
the removal stops before destroying anything and names that container's task and the mount point.
Not exercised against a real holder;
needs a guest arm first.

Option B:
keep the rule at its word,
refuse while any user-space task cannot be read.
How it works:
any task the look cannot read stops the removal before the first destroy.
Needs installed or allowed:
root's own scan answering the removal (plan step 17 and step 19),
which does not exist.
Changes for good:
no removal destroys history under a look that could not read the machine.
Gives up:
two forces stop working on a normal machine until root's scan answers,
because 48 tasks are always unreadable.
Example:
a clone no container touches is refused with the same sentence.

Option C:
destroy anyway,
as today.
How it works:
unreadable tasks are a report,
history is destroyed,
and the final destroy decides.
Needs installed or allowed:
nothing.
Changes for good:
nothing.
Gives up:
the holder is named by nothing,
and a holder of another account costs the clone's snapshot history before anyone learns it stood.
Example:
the same container;
snapshots are gone,
the destroy says `dataset is busy`.

Ranking:
A > C > B.
A over C:
A names the holder it can read and still lets the removal finish where none is read,
where C names nothing.
C over B:
C finishes the removal you asked for where B refuses every removal on this machine.

### Question 2 (new, not the page's): may root's scan read other accounts' working directories and open files

Put only if the owner wants the widened read the page ranks first.
It needs the order changed so that path holders are found before the unmount,
or the host-namespace holder never reaches the scan (Finding 6).

Option A (Recommended):
read working directories and open descriptors,
bounded.
How it works:
root reads each task's `cwd` link and its descriptors against the clone's device and inode,
with a bound on descriptors.
Needs installed or allowed:
root's scan answering the removal,
and `capability sys_ptrace` and `kill` rules in `local/zed` that every zedlet inherits.
Changes for good:
"who holds this clone" covers references,
and a backup job,
an indexer or an editor with a file open there is named and may be ended.
Gives up:
root reads other accounts' working directories and open files.
Example:
a system service with `WorkingDirectory=` in the clone is named.

Option B:
read working directories only.
How it works:
root reads each task's `cwd` link against the clone's device and inode and reads no descriptor table.
Needs installed or allowed:
the same root scan answering the removal,
and the same `sys_ptrace` and `kill` rules in `local/zed`.
Changes for good:
a working-directory holder is named and may be ended;
open-file holders stay unnamed.
Example:
the same service is named;
an editor holding a file open in the clone is not.
Gives up:
open-file holders,
and root reading other accounts' working directories.

Option C:
mount tables only.
How it works:
root's scan reads each namespace's mount table and nothing else.
Needs installed or allowed:
root's scan answering the removal;
the capability rules for reading other accounts' tasks,
not for descriptors.
Changes for good:
nothing beyond the recorded scan.
Example:
neither the service nor the editor is named;
the removal stops at the unmount with the holder unnamed.
Gives up:
all reference holders.

Ranking:
A > B > C by what each names.
A over B:
A also names a holder with only an open descriptor.
B over C:
B names a holder that stands as a working directory.
The work and the memory cost are not reasons here.

## What is sound

The 30 quotations are verbatim at the lines given.
The shell loop reproduces within churn,
the five own refused tasks reproduce,
and the thread-level refusal count is of the same size.
The scan's classification of a refused link as an incomplete read and never a holder is as the page quotes it
(`mount_namespace_tasks.rs:455` to `:461`,
`:571` to `:577`;
`holder_scan.rs:337` to `:346`).
No file under `worktree_clone_mount_handler/` sends a signal;
the request kinds are `mount` and `unmount` only (`clone_mount_intent.rs:58` to `:63`).
The "not installed" and "no clone" state is right.
The `holder-scan` grammar matches `SPEC.md:10477`.
The page keeps a real distinction (a holder no scan can show,
against a holder the account's scan cannot read) and says what it did not verify,
including the guest readings and root's scan against another account's task.
Its disqualification of "stop on every unreadable link" stands,
with 48 in place of 733.
The ranking's reasons are by delivery and not by the work,
and it says so.
The page's own account of the three spared classes and the pid 1 refusal follows the design's text.

## What I did not check, and why

I ran no root mode,
no `sudo`,
no signal and no wrapper command;
root's scan against another account's task was therefore not read from a run.
I ran no test and no build,
so Finding 4 (the budget) is read and inferred;
a control on a fixture would settle it.
M1 was measured only as readable `mountinfo` on this kernel (`7.3.6-3-cachyos`,
no `hidepid`);
no clone,
container or holder exists here,
so it is untested against a real holder,
and I do not know it on other kernels.
I did not read the whole design:
lines 1330 to 1425,
1840 to 2165 (Questions 4 to 6),
2446 to 2606,
2821 to 3454 and 3658 to 4467 were searched by keyword
(blind,
unreadable,
cannot read,
ptrace,
mountinfo,
hidepid,
another account,
namespace link,
incomplete,
EACCES,
EPERM) and the hits read.
No hit changed a finding;
one added to Finding 7 (the scope of a yes to decision 1,
about line 2911).
What that leaves open:
a statement in an unread passage about root's scan,
the blind read or the order of the act that I did not see.
I read Round 4,
the never-end set,
"the act gets its caller" and "Revisions" in full:
Round 4 builds the pin and the request for ending a holder
the account's process can signal and says "nothing shown against a real foreign process",
which agrees with Findings 2,
7 and 8.
I read the ZED AppArmor profile as a file and did not check which capability AppArmor would mediate at a zedlet's `ptrace` and `kill`.
I did not check whether `listmount(2)`,
`statmount(2)` or `listns` give an unprivileged account another account's mount tables.
I searched the handover and the decision folders for the owner's examples by phrase only,
and did not read the whole handover queue.
I did not verify the page's Python walk (its code is not on the page);
I reproduced the counts,
not the script.
I did not read the remaining uncited decision records in `doc/decision` beyond the ones listed in Finding 8.
