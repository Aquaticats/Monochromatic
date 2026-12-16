Second pass (same vendor),
not an independent review

Written by a Claude Sonnet reviewer,
the same vendor as the page's writer and as the read of the second revision.
It decides nothing and changes nothing in the repository or on this machine.

Commit read:
`3415f98367631b67393a2be1c4f03e143d59110f` (`git rev-parse HEAD` at the last check).
Time of the last check:
2026-11-30T16:51:42-05:00 (`date --iso-8601=seconds`).
I began at `f75a0b0b1751a8fbce7a8b584d6969dab2e1c71e` at 2026-11-30T16:20:20-05:00.
`HEAD` moved twice while I read (other sessions merged:
`17957a596c` at 16:41,
`3415f98367` at 16:51).
`git diff --stat` from `f75a0b0b17` to `17957a596c` over the page,
its evidence folder,
the wrapper's `clone_holder_scan`,
`worktree_clone_removal_proof_and_plan`,
`worktree_clone_removal_cancel` and `worktree_clone_forced_removal` sources,
`SPEC.md`,
`doc/decision/`,
the three designs the page cites and the 6793 record answered nothing.
From `17957a596c` to `3415f98367` the same paths changed in one file,
`package/git-policy/cli/SPEC.md`,
by 21 inserted lines at about lines 20990 and 25539 (a service's stop sweep),
which is past every `SPEC.md` line I cite (all under 10700),
so no cited line moved.
The page and its evidence folder are as the merge `92b56f3864` (2026-11-30T16:10:13-05:00) left them:
no later commit touches either.

How a claim is marked below:
"read" is a file at the path and lines given,
at the commit above;
"measured" is a read-only count of this machine at the moment named;
"inferred" is my reasoning,
not run.

## Verdict for the question

**TAKE THE DEFAULT.**
The default is Option A,
which is what the release does today:
a two-force removal does not refuse because a scan could not read every namespace,
it refuses where the scan names a holder,
and it reports the unread reads.
The question need not go to the project now.
The page's premise,
that two decisions of the project collide,
is not shown by the records (K1),
and the question as written also states four things that are false against the page's own body and the source (K2 to K5) and ranks on a build state (K6).
The sentences that decide,
and the strongest case against my verdict,
are under "Why the default decides it".
If the coordinator asks anyway,
"ASK WITH THESE CHANGES" is reachable and the pasteable replacements are under "If the question is put anyway".

What to do with the page under this verdict:
the page already adopts the default with the veto open,
in its section "When the namespace exclusion cannot be shown,
the removal destroys anyway" (page lines 544 to 560:
"a read that cannot show the exclusion does not refuse the removal by itself ... A veto would make an incomplete read a refusal,
which is the question this page puts at its end").
So the last section,
"The one question left",
should become one more entry in that adoption list ("under two forces an incomplete scan is reported and does not refuse,
adopted with the veto open"),
with what a veto would change,
and the remainder (whether to add a refusal for a blind read once root's scan is carried to the wrapper) belongs in `doc/handover/questions-for-the-owner.md` beside the carrier's design.
The owner's stated priority is guests on OVHcloud,
so the rule on held questions applies (see `QWP` under "The repository's rules,
held against the question").

## What the copy is, and the diff

`diff` of the copy (`~/temp/agent/merge-owner-digest-2026-11-29/stretch-ten/questions/holders-page-third-revision-question.txt`,
50 lines) against the page's own question section (page lines 856 to 994,
from the heading "Question:
under two forces,
does a scan that could not read every namespace refuse the removal,
or does the removal destroy anyway" to the end of the ranking,
139 lines):
**they do not match.**
`diff` prints 190 lines of difference,
and `diff --brief` says the files differ.
What differs:

- The copy's first line,
  "The question that remains,
  written out whole",
  is not on the page,
  and the copy's second and third lines quote a heading and a question line instead of being the question.
- The copy drops the whole preamble the page wrote "for a person who has not read the rest of this page":
  what a two-force removal is,
  what the scan is,
  what it cannot read.
- The copy turns each option into third-person prose ("Its how-it-works is ...",
  "Its example is ..."),
  drops the "Needs installed or allowed" line of Option A,
  and shortens "What stands between a wrong reading and an ending".
- The copy adds a pointer the page's question section does not have:
  "root's unbuilt scan (V1's second root-owned file,
  `SPEC.md:10666-10669`)".
- The copy ends with a paragraph about the second revision's question 2 and an empty heading,
  "What I chose that the brief did not decide".

So the copy is a digest of the question,
not the question as the page has it.
I held both to the rules.
The copy fails the "a person who has not read the page can answer" test outright (no term is defined,
and it points at "V1" and a `SPEC.md` line);
the page's own section passes it in part (F-b).
Neither is "as it will be put" in the sense of the rules unless one of them is chosen and the other discarded.

## Why the default decides it

The question is:
under two forces,
does a scan that could not read every namespace refuse the removal,
or does the removal destroy anyway.
The page says the project has answered it twice,
in opposite ways,
so only the project can say which stands.
I checked that against the records,
and it does not hold.

What the project chose,
in its own words:

- "Destroy anyway",
  decided 2026-11-19,
  `doc/planning/cli-git-zfs-worktree-design-proposal.md:2868-2873`:
  "Removal when the namespace exclusion cannot be shown.
  Decided:
  "Destroy anyway (Recommended)":
  the scan that refuses the holders it sees stays,
  then the clone's snapshots and the head are destroyed."
- The built release does that today at every force count.
  `package/git-policy/cli/SPEC.md:10493-10497`:
  "An incomplete read makes the result not clear without refusing a removal by itself,
  which is the destroy-anyway decision's residual and not a second rule here."
  Code,
  read:
  `removal_completion_holder_scan.rs` `refuse_the_holders` refuses only when `the_holder_lines(&scan)` is non-empty and otherwise returns the count of incomplete reads;
  `removal_act_the_order_asks_for.rs:77-83` returns `Ok(())` when the first scan names no holder,
  at two forces too.
- The owner's own words on force,
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`:
  `:286` "--force overrides anything and delete and destroy no matter what.";
  `:306-307` "Two force does everything.
  One force - you pick.";
  `:334` "So `git worktree remove --force --force <slot>` passes every refusal the removal has."
  (The record lists what "everything" was offered as,
  at `:309-332`,
  and an incomplete read is not on that list.
  So these words favour A by their direction,
  not by their letter.)
- The text the owner chose on which refusals survive,
  `:1123-1128`:
  "two forces pass a person's lock,
  an unreadable plan whose clone still stands,
  an unprovable clone,
  a changed worktree and every endable holder,
  and still refuse at these three."
  The three are a plan that cannot be read while the pool no longer has the clone,
  the four proof checks,
  and a control group that names no unit (`:1131-1138`).
  An incomplete read is none of them.

What the page puts on the other side,
and what the records say about it:

- The page rests B on `:1793-1796`:
  "The eight are covered by the question's text and by nothing more."
  The same record reads its own answer differently,
  in the section that carries the round's choices,
  at `:1214-1217`:
  "The question the round left on question 7 is answered by this record,
  which reads the answer as covering the three guards and nothing more".
  The page does not cite `:1214-1217` (`rg` for "1214",
  "covering the three",
  "nothing more" over the page finds only the `:1793-1796` quote at page line 808).
- `:1214-1217` answers a handover entry that the questions file carried until 2026-11-30 (`git show 2eda433bb4^:doc/handover/questions-for-the-owner.md`,
  lines 10406-10414):
  "If the coordinating session reads the answer as covering only the three,
  the other eight are the design's proposal and need an owner's yes."
  No record I could find (`rg` over `doc/decision`,
  `doc/handover`,
  `doc/planning` for "eight further",
  "eight states the act",
  "the other eight") shows that yes.
- So the page's sentence "two records the project made say different things about it,
  and neither is a design's gloss" (page lines 796-797) is not shown.
  The later side is the question's text,
  which the record does not keep,
  as the page itself says (lines 838-839),
  and which the record's own coordinating reading treats as the design's proposal.
  The design's list is the design's:
  "A blind read ... a read the preflight could not make,
  or a scan that did not read every namespace" (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:1026-1031`).
- The refusals "that survive two forces" are refusals a removal has that force would otherwise pass.
  An incomplete read is not one the removal has (the `SPEC.md` sentence above),
  so there is nothing for "survive" to apply to.
  Item 1 of the design's list is a refusal the design adds in its forced arm (`ForcedRefusal::Blind`,
  `holder_preflight.rs:111-113`,
  "a scan that did not read every namespace it meant to"),
  wired to nothing.

The fourth earlier answer the brief names,
the owner's acceptance of the forced-removal design,
is explicit and later than "Destroy anyway",
so it is the one that could overturn the default.
I read it and the accepted design around it (acceptance record `:12-62`;
design `:1440-1530`,
`:1585-1610`,
`:2205-2225`,
`:2812-2830`,
`:2976-3000`).
The acceptance's question text says the forced removal "refuses before ending anything when it cannot enter or read a holder,
a mount sits under the copy,
or the holder's copy is locked by a user namespace of its own" (`:35-37`),
and the answer is "Accept it (Recommended)" (`:43-44`).
It does not cover a scan that could not read every namespace,
for four reasons:

- The accepted design's blind-spot passage (`:1493-1499`:
  "A read the handler cannot make is a blind spot (a refusal with `EACCES` or `EPERM` ...),
  and at the preflight a blind spot refuses the removal before any act") follows the paragraph on the handler's own walk of a task's working directory,
  descriptors,
  executable,
  mapped files,
  root,
  threads and sockets (`:1463-1492`).
  The design restates it as "A holder the scan cannot see:
  a path holder in another account,
  a socket or a thread whose read the handler could not make,
  is a named blind spot and refuses the removal at the preflight" (`:2979-2982`),
  and defines `holder-blind` as "a read the preflight could not make (`EACCES` or `EPERM`)" (`:2820-2822`).
  These are reads of candidate holders.
- For the scan's own incomplete reads the same accepted design says the opposite.
  `:1594-1603`:
  "The wrapper keeps three answers apart:
  `clear` (no holder,
  no incomplete read),
  `holders` ...,
  and `unknown` (an incomplete read).
  ... `unknown` is reported,
  and the proposal reads such a report as not refusing by itself (line 739),
  which V2 marks as a reading rather than a decision."
  `:2996-2999`:
  "An incomplete read is reported and never read as clear;
  a holder the scan sees stops the destruction;
  a scan file that never arrived refuses at the step that needed it (V2)."
  (V2 is a missing scan file,
  `:3051-3057`,
  which is not an incomplete one.)
- The words that widen the blind refusal to "a scan that did not read every namespace" are not in the accepted design (`rg` over it for "did not read every" and "it meant to" finds nothing).
  They entered the code's doc in `add61d06d6` (2026-11-25T14:39:53-05:00) and the two-forces design in `06cf14219a` (2026-11-28T08:57:35-05:00),
  both after the acceptance of 2026-11-23,
  so the acceptance cannot have covered them.
- The acceptance's "cannot enter or read a holder" names a holder,
  a thing already identified,
  and the design's two refusals that carry it are `Unenterable` (a namespace the act cannot enter) and `Blind` (a read of a candidate holder refused),
  `holder_preflight.rs:111-122`.

So the acceptance supports a refusal on a candidate holder the root handler could not read,
and says an incomplete scan is reported.
I did not read the accepted design whole (see the last section),
so a passage elsewhere that applies the blind spot to the scan's own links would change this.

Does the default rest on 6793's way two,
which calls the unwired preflight a departure?
No.
A is not a statement about the preflight's place:
it is what the account's scan and the removal do with an incomplete read,
and the accepted design itself keeps incomplete reads as `unknown` (above).
Way one builds the preflight and,
with it,
`Blind`,
and would have to say there whether `reads.blind` includes the scan's incomplete reads;
the accepted design does not say so,
the code's doc (`:111-112`) does,
and that is a choice for the repair to put to the owner.
Way two leaves the preflight unbuilt or strikes it,
and A stands as it is.

So what the repository shows is one explicit decision (destroy anyway),
the owner's words for force that point the same way,
a chosen option text that lists three refusals none of which is this one,
an acceptance whose refusals name candidate holders and whose own text keeps an incomplete scan as `unknown`,
and a design proposal,
not yet given an owner's yes,
to add a fourth kind.
The default for an unasked proposal to add a refusal is that it is not in force.
That is the repository's own rule for a settled decision that determines one answer:
adopt it and record it with the veto open (`AGENTS.md`,
rule `QGR`).

The strongest case against my verdict,
so the coordinator can weigh it:

- The design's own question 7 as it stood before the owner answered named the state.
  `git log -S"a blind read,"` finds `61d8405240` (2026-11-28T09:25:08-05:00) as the commit that put the bullet in;
  at HEAD it is `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:2198-2200`:
  "a blind read,
  an unendable holder and a task that outlives `SIGKILL` are states where the act does not know what stands or could not finish what it started".
  The answer was given at about 16:47 the same day.
  If the question the owner saw carried that bullet,
  he answered "Keep all three" with "a blind read stays refused" in front of him,
  and the record's phrase "states the act cannot read or cannot finish" echoes it.
  I could not read the question the owner saw,
  so this is circumstantial,
  and the page does not cite this text either.
- If it was in front of him,
  the owner's yes is the unvetoed-question-text kind the page calls decision 1's status (page lines 125-139),
  which the record itself marks "Unapproved and non-final beyond what that text said" (`:1116`).
  That status is weaker than an explicit choice,
  and the explicit choices all point to A.

I rejected "ASK WITH THESE CHANGES" as the verdict because:
the rewrite the question needs is not a repair of wording,
it changes what is asked (from "which of two answers stands" to "add a refusal or not"),
and doing it well needs a measurement the page does not have (K6);
nothing waits on the answer,
since the release does A,
B cannot be built before the carrier that brings root's scan to the wrapper exists,
and the owner's priority is elsewhere;
and the corrected question would need its own gate read.
I rejected "DO NOT ASK" as less useful than TAKE THE DEFAULT,
because the default is named and the records show it.

## Does the question rest on either answer of issue 6793

The record is `doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first.md` (read whole).
It finds that the build unmounts first (`removal_entry_unmount_and_plan.rs:149-184`,
then `removal_completion.rs:185-191` asks the act) while the accepted design reads first (design `:1708-1710`,
`:2132-2134`),
and it ranks "way one" (build the read first) above "way two" (amend the design to the build's order).
Which is taken is undecided.

My answer:
**the question's logic does not rest on either,
but three of its sentences read differently under the two,
and the answer to the question feeds one of them.**

- Not resting:
  neither option says where the read sits relative to the unmount,
  and A's stop points are the built ones (named holder:
  `removal_completion_holder_scan.rs`;
  head destroy:
  `removal_completion_head_present.rs:203-217`),
  which hold under both.
- Resting,
  one:
  the ranking's measure is "what is left when it does not [finish]" (page lines 983-985).
  What is left after B's stop differs by repair.
  Way one:
  the read comes first,
  nothing has moved,
  the worktree still stands mounted at its slot.
  Way two,
  as built:
  the clone has already been unmounted and a destruction plan written (record lines 474-496),
  and it is put back only if the stop goes through the cancellation or the plan's resume.
  B's text says "it refuses and destroys nothing" (page line 973) and never says which.
  A's refusals already go through the cancellation,
  so A is not affected.
- Resting,
  two:
  the page's summary of the record,
  "the build departs from the accepted design,
  with no decision of the project standing behind the departure" (page lines 1044-1046),
  is the record's headline,
  but the record narrows it at lines 380-409:
  the act's position after the plan was answered by the project ("Detach first",
  `owner-answers...:1054-1076`),
  and only the preflight's place was not.
  The page leaves the narrowing out.
- The answer feeds way one:
  way one builds the preflight,
  and the preflight is where the design's blind-read refusal lives (design `:1493-1499`).
  If the owner answers A,
  way one's preflight loses that refusal for unread namespaces,
  so the repair's content depends on this answer.
  Neither text says so.
  A sentence for B and one for the page body are in the replacements (R8).

## Findings

### Findings that block asking (as the question is written)

K1.
**The premise,
two project decisions in collision,
is not shown.**
Where:
page lines 796-802 ("The question is the owner's because two records the project made say different things about it,
and neither is a design's gloss ... The later one is the answer of 2026-11-28,
whose question's text named eight states that stay refusals under two forces."),
and the quote at lines 804-808.
Wrong:
the page cites `:1793-1796` and omits `:1214-1217`,
the handover conditional,
the chosen option text at `:1123-1128`,
the owner's free text at `:286`,
`:306-307`,
`:334`,
and the accepted forced design's own treatment of an incomplete scan as `unknown`,
reported and not refused (`:1594-1603`,
`:2996-2999`),
which is the fourth earlier answer the brief names.
The statement "neither is a design's gloss" is contradicted by the page's own next paragraph (lines 825-836),
which says the design's reading is the design's.
Source:
the lines named above,
all read.
Mend:
replace the paragraph (R9),
and take the default.

K2.
**"It can open their mount tables and does" is false.**
Where:
page lines 882-883,
in "What it cannot read":
"It can open their mount tables and does,
and where it finds a row that is the clone it names the namespace and the mount point."
Wrong:
the scan reads no table through a thread whose namespace link is refused.
Source:
`holder_scan.rs:397-413` (a refused link is counted and listed) and `:415-421` (only `listing.namespaces`,
the threads grouped by a readable link,
are read);
issue 6791's own body ("Where the kernel refuses that link the scan spends a finding on the refusal and reads no table for that thread");
and the page's own defect section (lines 705-710,
"the scan reads no table through that thread").
The sentence adds a fact its source lacks (rule `QNF`) and tells the owner the scan already finds copies in the namespaces it is refused,
which is the opposite of what B's refusal and A's risk rest on.
Mend:
R1.

K3.
**Option B names "a namespace no task holds" as an incomplete read,
which the scan cannot report.**
Where:
page lines 937-944 (and the copy,
"a namespace no task holds").
Wrong:
the question's own "What it cannot read" says such a namespace "it cannot see at all" (lines 884-886),
and the source agrees:
`incomplete_reads.rs:24-28` ("A pinned namespace with no live member is not here:
no file the scan reads names it,
so the scan cannot say it exists and never reports it as clear either");
the committed guest reading `package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md:56` and `:216` (`SCAN pinned-namespace invisible=true holders=0 incomplete=0`).
What the scan does report is `NoLiveMember`,
a namespace listed and then left with no live thread,
which is another thing.
The design lists the taskless namespace as its own refusal,
on a kernel without `listns` (two-forces design `:1047-1048`,
item 7),
apart from the blind read (`:1026-1030`,
item 1).
Mend:
R5.

K4.
**Option A's "Needs installed or allowed:
nothing" and the ranking's "finishes every ordinary removal on this machine" contradict the page's own front matter.**
Where:
page lines 905-906 and 988-989.
Wrong:
the page says at lines 88-91 "The handler that would answer a removal is not installed,
so no state this page is about can be reached here yet",
and measures its install paths absent (I re-took the five `test -e` reads at 2026-11-30T16:27:49-05:00:
all absent).
Every removal's first act waits on the root handler's receipt (`unmount_request.rs`,
`wait_for_answer` with `PROVISIONAL_MOUNT_REQUEST_DEADLINE`),
and the cancellation A depends on writes a `mount` request the handler answers
(`the_self_cancelling_answer.rs:3` "one `mount` request";
the printed line at `the_cancelled_removal.rs:223` "the handler answered it").
So A needs the install too,
and the page lists the install as B's need only.
It also tilts the comparison.
Mend:
R2,
R7.

K5.
**A's "so no reading of a table can end another person's process" is false,
and the stage it names cannot stand where it says.**
Where:
page lines 920-925 ("What stands between a wrong reading and an ending:
the kernel's own refusal of the destroy at the head,
which is a fact about the dataset and not about a process,
so no reading of a table can end another person's process");
the copy has the shorter "What stands between a wrong reading and an ending is the kernel's own refusal of the destroy."
Wrong,
twice.
First,
at two forces the act ends the holders a scan names,
and the scan names a task from a table's row:
the wrapper's own opening line says "a scan names one task per mount namespace that keeps a copy,
the lowest-numbered task of that namespace this account may read,
which can be any task of the account and not the one using the clone,
so what that task had not saved is lost" (`worktree_removal_said_before_it_runs.rs:139`),
and the page says the same at lines 1073-1081.
Second,
the act runs before every destroy (`removal_completion.rs:185-191`,
then `the_head_present_path`),
so the head destroy's refusal cannot stand between a reading and an ending that already happened.
What A risks is snapshot history,
not a process,
and the page's body says it;
the question's sentence says the opposite of what the body does.
Mend:
R4.

K6.
**The option set bundles the interim with the finished state,
and B's deciding reason is a build state.**
Where:
B's "Gives up" (page lines 962-970),
the ranking (lines 981-994).
Wrong:
B is evaluated on the scan run as the person,
which is the interim:
it is refused 1,108 thread links here and so "no count can pass it".
Both of the project's records the page sets against each other are about the root all-namespace scan:
the design proposal that carries "Destroy anyway" requires "fresh root all-namespace verification before the first snapshot delete" (`doc/planning/cli-git-zfs-worktree-design-proposal.md:2030-2031`) and says "the namespace scan act[s] on what root can observe" (`:1719`),
and the forced design's preflight is the handler's.
The design plans to bring that root scan to the wrapper as a second root-owned file (forced design `:3042-3048`,
V1),
and it is unbuilt.
The one committed reading of that scan,
in a guest,
answered no unread read at baseline (`holder-scan-across-mount-namespaces-2026-11-22.md:51` and `:202`,
`incomplete=0`);
I read around it:
the baseline is the handler's own namespace on a small fixture (212 to 412 tasks,
`:55` and `:213`),
with the capability,
because the same document's `unreadable-link incomplete=235` arm is "the same scan through `setpriv --bounding-set=-sys_ptrace`" (`:224-225`).
So it shows that root's scan with its capability is not refused links on a small guest,
not how often it leaves a namespace unread on a machine like this one.
So in the finished state B refuses only on what root's scan leaves unread,
and the ranking's reason ("B refuses on every removal on this machine until root's unbuilt scan answers",
page lines 990-992) is true only until the carrier exists.
The rules:
`RBE` says "effort to build,
raw system calls or a new code path are costs to state,
never reasons to rank an option lower",
and a reason that holds only until a component is built is that kind;
`QSP` says "Never bundle separable decisions into one option set or offer complements as alternatives;
'both,
in this order' must be reachable",
and "refuse only where root's scan could not read,
destroy anyway until then" is not reachable from A and B.
The real finished-state difference is narrow and measurable:
an account can make more namespaces than the scan's bound at will (`holder_scan.rs:82-85`:
"An account can make more namespaces than this at will,
which the integration pass measured (1,112 live namespaces from 1,100 processes)"),
so under B an account can make the scan incomplete and with it another person's two-force removal stop,
and under A it cannot (derived from the bound's own doc and B's definition;
not run).
Mend:
R6,
R7;
and if the question is ever asked,
ask it about the finished state with a measurement (a root scan in a guest on a machine like this one) in the text.
I did not write a third option,
because no record designs it (BRQ:
own ideas are suggestions).

### Findings to fix before asking

F-a.
**The copy is not the question section.**
See the diff above.
Also the copy's pointer "V1's second root-owned file,
`SPEC.md:10666-10669`" is wrong where it stands:
those `SPEC.md` lines say "How root's finding reaches the account's wrapper is step 17's and unbuilt" and promise "a scan that names every holder it can read";
they do not say "a second root-owned file".
That is V1 in the forced design (`...holders-ended-and-caller-spared-design.md:3042-3048`,
"Adopted:
the scan's own text in a second root-owned file beside the receipt",
a "writer's choice the design adopts" marked for the project's veto).
The page's question section carries the same wrong citation at line 952,
though its answer to F16 says "The question no longer cites a line".

F-b.
**Terms a person who has not read the page cannot resolve.**
In the page's section:
"the head destroy" (lines 897,
921,
930),
"the pool's word" (914,
932),
"the design" (945,
946),
"the design's first surviving refusal" (945),
"a receipt" and "second root-owned file beside the receipt" (951),
"the install the design's step 19 names" (953),
"the ending stage" (917),
"the cancellation's own records" (924),
"root's scan" (950).
None is defined in the question.
In the copy none of its terms is defined at all.
The rules:
a question for a person must make sense alone (`QRX`:
"re-explain each item's context in plain words;
never rely on the user recalling earlier messages").
Mend:
R3,
R6,
R11 define the ones the replacements use;
the rest need a sentence each.

F-c.
**The options' visible results are not quoted,
and B's example is abstract.**
Rules `ODM` ("Option examples use concrete inputs,
relevant constraints,
and each option's visible result;
abstract labels aren't examples") and `PVQ` (a preview quotes real text).
A's example (page lines 926-932) says "the sentence names the pool's word and lists what no longer exists" but quotes no sentence,
although two exist:
`removal_report.rs:202` ("N namespace read(s) of the fresh scans could not be completed;
the destroy-anyway decision accepts that residual,
and a scan that saw no holder never proves there is none.")
and the cancellation's `the_cancelled_removal.rs:216-238`.
B's example (lines 977-979) is a general sentence,
and no sentence of this release says B's refusal,
because `plan_the_forced_removal` has no caller;
the page should say that rather than imply a sentence.
Mend:
R10.

F-d.
**The ranking leaves out the owner's own words and understates what A's loss is.**
The question says "the count the owner's words call 'Two force'" and quotes none of what the owner wrote ("Two force does everything",
`:306-307`;
`:286`).
It presents B as "the design's first surviving refusal,
and the design reads the owner's 2026-11-28 answer as having decided it" without the chosen option's own text,
"still refuse at these three" (`:1123-1128`).
That is one-sided.
A's "Gives up" says history "can be destroyed,
before anyone learns that something outside the scan's reach held it";
it should say the snapshots are history of the very clone the person asked to delete with two forces,
and what is lost beyond that is the chance to change one's mind on learning of the holder.
Mend:
R7.

F-e.
**Issue 6793.**
See the section above.
B's text says "destroys nothing" and "nothing needs to [stand between a reading and an ending],
because there is no ending and no destroy" with no word on where the clone is left.
It also says B ends no process.
That holds only if the refusal comes at the first scan,
which is made before the act is asked (`removal_act_the_order_asks_for.rs:77-83`);
if it comes at the scan before each destroy (`removal_completion_holder_scan.rs`),
the act has already ended the holders a first scan named.
Where the refusal sits is the same undecided order.
And the page's two-line summary of the record omits the record's own narrowing (`:380-409`).
Mend:
R8.

F-f.
**Counts and units in B.**
Page line 965:
"46 to 50 user-space tasks of another account are unreadable at every moment measured,
and none of them is a holder".
Measured,
from the page's output file (`measure-what-the-account-can-read-2026-11-30-15-38.txt`,
detail lines of the four passes at 15:38:19 to 15:38:26):
of the refused user-space tasks of another account (48,
46,
50,
47),
5,
3,
7 and 4 had ended before their mount table was read (`mountinfo` answered `No such file or directory`);
what is left is 43 in each pass.
So "46 to 50" counts short-lived tasks;
"43 in every pass" is the stable figure,
and the page's own unit changes in the same paragraph (threads at 1,108,
tasks at 46 to 50).
"None of them is a holder" is true here only because no clone stands,
and kernel threads (683 of the refused thread links) are refused too and,
by the package's own record,
can hold what the scan looks for (`release-pass-findings-2026-11-27.md:4566-4570`).
Mend:
R6.

F-g.
**A:
"If the pool refuses it,
a holder no scan saw has surfaced:
the removal cancels itself" is only one branch.**
`removal_completion_head_present.rs:203-217`:
the cancellation is taken only when the pool refuses with busy and the clone's own snapshot list is empty;
any other refusal returns `TheHeadDestroyWasRefused { errno, names }`,
and a cancellation that cannot be made returns `TheRemovalCouldNotCancelItself` (`removal_self_cancelling_step.rs:75-95`).
"The one thing that can happen to a person is the recorded cancellation" (page line 909) is therefore too strong.
Mend:
R3.

F-h.
**B's reading of "did not read every namespace" is the page's,
and the reason it gives is cited to the wrong place.**
The code's own doc says the blind refusal is for "a scan that did not read every namespace it meant to" (`holder_preflight.rs:111-112`),
and which unread causes count is not decided anywhere I read.
B bundles that separable decision (every refused link counts) into one refusal (rule `QSP`).
The page says building the mount-table read "does not lift this ... that is read from the design's words and not run" (lines 968-970);
the real basis is in the specification and the issue it filed:
`SPEC.md:10553-10556` ("it is a thread whose namespace is unknown") and issue 6791 ("What it does not get,
and the fix must say so rather than report clear:
... a negative,
because a task chrooted away from the clone renders a table without it").
Mend:
R6.

F-i.
**Unmarked citations on the page are wrong,
and the page says every citation is checked.**
The page says (lines 1190-1191 and the F16 answer,
lines 1585-1593) that every line number is checked by `check-the-quotations.py`.
That program checks only the 23 marked quotations (I ran it at HEAD:
`quotations checked: 23, mismatched: 0`).
The unmarked ones I opened (67 path-and-line citations,
each printed with its text at that place):

- page line 116,
  `cli-git-zfs-forced-removal-authority-and-reach.md:3-4`:
  those lines are the heading and a blank line;
  "Accepted 2026-11-22 in the question tool" is at `:5`.
- page line 128,
  `owner-answers...:1108-1110` for "decision 1 covers another account's task ... answered without a veto":
  the sentence is at `:1100-1101` and decision 1's own bullet at `:1103-1105`;
  `:1108-1110` is decision 4's and 6's bullets.
- page lines 133-135:
  the labels are swapped against the ranges:
  "End it too" is at `:1077-1096`,
  "Detach first" at `:1054-1076`,
  "Keep all three" at `:1118-1141` (the page writes the first two in the other order).
- page line 138,
  `owner-answers...:844-853` and `:1251-1280`,
  for "the other decisions have decision 1's status":
  at `:844-853` is the typed memory number on a cloud,
  at `:1251-1280` the cleanup service.
  The right places are `:1098-1116` (decisions 1,
  3,
  4, 6) and `:1219-1227` (decisions 8 to 10,
  "Not asked ... the session's picks with the veto open").
  The record did not change between the page's merge and HEAD,
  so these were wrong when written.
- Because of the second,
  the heading's claim that the ten decisions carry three statuses and that "the other decisions have decision 1's status" is wrong for decisions 8 to 10,
  which were not asked.

Mend:
re-take these five and say what the checker covers.

F-j.
**The F12 answer says four records are "cited where they bear";
two are not cited in the body.**
`rg` over the page finds the ZED hook record (line 1069) and the polkit planning record (line 957) in the body.
The worktree design's never-end set and the one-program design are named only in the answer (lines 1532 and 1535),
with no path.

### Minor findings

M-a.
Page lines 673-675:
"`SIGTERM` and `SIGKILL` are the ending stage's under every shape and every force count" contradicts line 171 ("At one force or at none nothing is ended").
M-b.
Issue 6791's body still says mount numbers are "per namespace" ("Deduplication across two tasks of one namespace has to be by mount number,
which is per namespace"),
which the page itself corrected (lines 478-495) after the earlier read's F15.
The page is mended and the issue is not;
a comment on the issue would fix it.
M-c.
The page's answer to F9 says the 95.5 to 137.7 ms measurement "is cited as what the account's own walk costs at another place";
the number is not in the body,
only in the answer (line 1495).
The option it belonged to is gone,
so nothing is wrong in the question,
but the claim is false.
M-d.
Page line 1137 points at "the second revision's first question" by number;
it refers to another document's item,
so it is not the ordinal pointer `M4` meant,
but a name would be clearer.
M-e.
A's text:
"the scan's unread links are counted and reported" is right (`removal_report.rs:202`),
but the printed sentence also says "the destroy-anyway decision accepts that residual",
which a person reading A should be told they will see (R10 does).

## The repository's rules, held against the question

I read both sections whole in `AGENTS.md` itself (`AGENTS.md:313` to `:522`),
and held the question to them;
every rule I cite stands there with the text I quote.
Two more rules from those sections bear on my own verdict:
`QAB` ("saying current behavior already matches a request,
from reading code is inference"):
what I say the release does today (A) is read from source and not run,
as the page's own is;
the wrapper was not run,
as briefed.
`OPT` ("Score capability for the target workload,
never fidelity to incumbents"):
the ranking in R7 therefore gives the owner's own words as the measure of the workload,
not "A is what the release does".

- `QF1`,
  `QJ1`:
  measure.
  The page measured what it could;
  the finished-state frequency of root's unread reads is unmeasured and measurable in a guest (the page says no guest was rented).
  It is the one measurement the decision would turn on (K6).
- `ASK`:
  non-measurable facts are asked.
  Whether the owner meant the eight to stand is such a fact,
  and the record's own reading is that the answer covers three.
- `QGR`:
  "Settled decisions determining one answer:
  adopt + record unasked."
  Applies (K1,
  "Why the default decides it").
- `QWP`:
  "While the owner has set a priority,
  owner questions off its path wait in `doc/handover/questions-for-the-owner.md` until its work is moving,
  then go to the owner that turn;
  say they wait."
  The handover says the owner's priority is guests on OVHcloud (`doc/handover/questions-for-the-owner.md:35`,
  recorded 2026-11-29T18:57:46-05:00) and that the late-evening forced-removal questions of 2026-11-28 "wait here until asked through the question tool" because none is on that path (`:889-890`).
  This question is of the same kind.
  I did not check whether the priority's work is moving today;
  that is the coordinator's to know.
  The standing instruction at the top of that file also applies:
  the owner asked the session to make non-destructive options it expects he would pick,
  so only destructive or unclear choices go to him.
  A destroys snapshots,
  but it is what the release already does and what he chose.
- `QSP` (K6,
  F-h),
  `RBE` (K6),
  `OPT` (one adjacent pair,
  A over B,
  with a reason:
  present),
  `OPA` (best first,
  marked Recommended:
  present),
  `ODM` and `PVQ` (F-c),
  `OHW` (mechanism,
  what changes for good,
  what it gives up:
  present for both;
  the mechanism of B is wrong in one clause,
  K3),
  `QNF` (K2),
  `YSC` (an owner's yes covers only what the option's text stated:
  A's and B's texts state their scope,
  but B's cannot be taken as stated until K3 and K6 are mended),
  `QRX` (F-b).
- `QCS`:
  options differing only in price are not user questions.
  Not applicable.
- `YKZ`:
  widen to plausible alternatives before ranking.
  The alternative the finished state invites,
  "A until root's scan is carried,
  then B",
  is not in the set (K6).

Whether a person who has not read the page can answer from its text:
the page's own section,
in part (F-b);
the copy,
no.

## If the question is put anyway: pasteable replacements

Each replacement rests on a source I opened.
They are written to the page's own style and prose rules (no dashes,
line breaks at semantic boundaries,
no pointing by position).
Where I add a number it is the measured one;
where a source is a record,
it is named.
I did not write a new third option (K6).

R1.
Replace page lines 875-886 ("What it cannot read.")
with:

```markdown
What it cannot read.
The kernel shows a task's namespace identity only to a caller that may trace that task.
Run as you,
the scan is refused 1,108 thread links on this machine at `2026-11-30T15:38:33-05:00`,
683 of them kernel threads and 425 user-space threads,
so it cannot say which namespace those threads stand in,
and it can never claim it read every namespace.
You may open the mount table of nearly every task on this machine
(1,311 of the 1,317 entries of `/proc` at `2026-11-30T15:38:37-05:00`),
but the scan does not read them today:
where it is refused a link it reads no table through that thread,
so a copy of the clone that only such a task's namespace holds is named by no line
(GitHub issue 6791 asks for that read).
A namespace with no task in it,
and a mount detached from every namespace,
it cannot see at all,
and it reports no gap for either.
```

R2.
Replace page lines 905-906 ("Needs installed or allowed:
nothing.")
with:

```markdown
Needs installed or allowed:
the root handler that every removal's unmount and every cancellation's `mount` request wait on,
which is absent on this machine at `2026-11-30T16:27:49-05:00`
(`/usr/libexec/monochromatic-git-policy-cli` is not there),
so no removal can finish here yet under either answer;
nothing further.
```

R3a.
Replace page lines 898-904 (the end of A's "How it works",
from "If the pool refuses it,")
with:

```markdown
If the pool refuses the head destroy as busy with none of the clone's own snapshots left,
a holder no scan saw has surfaced:
the removal cancels itself,
attaches the clone at its slot again,
and reports each snapshot that was destroyed.
Any other refusal of the head destroy stops the removal with the pool's errno and the names of any snapshots that remain,
and a cancellation that cannot be made stops it with what it left.
This is what the release does today,
and it is the answer the project recorded as "Destroy anyway".
```

R3b.
Replace page lines 907-910 (A's "Changes for good") with:

```markdown
Changes for good:
two forces keep finishing on a machine where some links are always refused.
What can happen to a person at the end is one of three:
the recorded cancellation,
with the clone back at its slot and the lost snapshot names listed;
a stop that says what a failed cancellation left;
or a stop that names the pool's errno.
```

R4.
Replace page lines 915-925 ("Ends what the person did not name" and "What stands between a wrong reading and an ending") with:

```markdown
Ends what the person did not name:
no process beyond the ones the scan names.
An unread namespace names none,
so nothing in it is ended.
The ones the scan does name are ended at two forces,
and the task a line names is the lowest-numbered one of that namespace this account may read,
which the wrapper's own opening line says can be any task of the account and not the one using the clone.
What this answer risks is the clone's snapshot history and not a process:
the kernel's refusal of the head destroy stands between a holder no scan saw and the loss of the clone itself,
and the cancellation puts the clone back and lists the snapshots that were destroyed.
```

R5.
Replace page lines 937-944 (B's "How it works") with:

```markdown
How it works:
an unread link,
an unreadable table,
a namespace past the scan's bound,
and a namespace whose threads all ended before it was read
make the scan's answer incomplete,
and under two forces an incomplete answer stops the removal before its first destroy,
naming each read that was refused or missing.
A namespace no task holds is not among them:
the scan cannot see it and reports no gap for it.
```

R6.
Replace page lines 947-970 (B's "Needs installed or allowed" and "Gives up") with:

```markdown
Needs installed or allowed:
the same root handler as the other answer,
and, for a two-force removal ever to pass,
a scan run by root that reads every thread link,
which the design plans to bring to the wrapper as a second file written by root beside the handler's receipt;
neither is built.
Changes for good:
no removal ever destroys history under a scan that could not read the machine,
and that state cannot arise silently.
Gives up:
two forces on every machine where the scan run as the person is refused a link,
this one included:
1,108 thread links refused at `2026-11-30T15:38:33-05:00`,
and 43 user-space tasks of another account refused in each of four passes in eight seconds
(46 to 50 counting tasks that ended before their table was read; counted from the detail lines of the page's output file).
No clone stands here,
so none of them holds one;
kernel threads are refused too,
and a record of the package says they can hold what the scan looks for.
Reading the refused tasks' mount tables,
as issue 6791 asks,
does not lift this:
the issue says a table without a row must be reported as not clear,
because a task chrooted away from the clone shows a table without it.
In the finished state,
with a scan run by root,
this answer stops a removal only where root's scan leaves a namespace unread,
and an account can make more namespaces than the scan's bound at will
(1,112 live namespaces from 1,100 processes were measured),
so under this answer an account can make the scan incomplete,
and with it another person's two-force removal stop
(derived from the scan's own note on its bound and from this answer's definition, not run).
```

R7.
Replace page lines 981-994 (the ranking) with:

```markdown
Ranking:
A > B.
The measure is the owner's own for two forces ("Two force does everything"),
read as what a person at the command gets and keeps:
whether the removal finishes,
and what is left when it does not.
The record lists what "everything" was offered as,
and an incomplete read is not on that list,
so this is the direction of the owner's words and not their letter.
A over B:
A finishes every removal where nothing outside the scan's reach holds the clone,
and where something does hold it the person keeps the clone itself and is told which snapshots went,
which are history of a clone the person asked to remove.
B keeps every snapshot wherever the scan is blind,
and in return stops a person who typed two forces on every machine whose scan run as the person is refused a link,
which is this one,
and, once root's scan is carried to the wrapper,
lets an account make that scan incomplete by making more namespaces than its bound
(derived from the scan's own note on its bound, not run).
The one thing B gives that A does not is that no snapshot is destroyed under a scan that could not read the machine.
```

R8.
Add after B's "What stands between a wrong reading and an ending" (page lines 974-976),
and replace "it refuses and destroys nothing" (lines 971-973) with:

```markdown
Ends what the person did not name:
no process if the refusal comes at the first scan,
which is made before the act is asked;
if it comes at the scan before each destroy,
the act has already ended the holders a first scan named.
What is left when it stops depends on where the removal reads,
which the record on the forced removal's order (issue 6793) leaves undecided:
if the read comes before the unmount,
nothing has moved and the worktree stands at its slot;
if it comes after,
as built,
the clone has left its slot and a plan stands until the cancellation or the plan's resume puts it back.
This question does not decide that,
and an answer to it is an input to that repair,
because the design's refusal for a blind read is part of the read the repair would build first.
```

And replace page lines 1049-1051 ("This page builds no argument on either answer ...") with:

```markdown
This page rests no argument on which repair is taken,
except that what is left when a removal stops under the second answer of its question differs between them,
and that the answer to the question is an input to the repair that builds the read first.
The record's headline says no decision of the project stands behind the departure,
and the record narrows it:
the act's position after the plan was answered by the project ("Detach first"),
and only the preflight's place was not.
```

R9.
Replace page lines 796-802 and add the record's own reading after the quoted block at lines 804-808:

```markdown
The question is the owner's only if the answer of 2026-11-28 decided it,
and the records do not show that it did.
Two things bear on it.
The decision of 2026-11-19 named "Destroy anyway" is adopted in this page's section on the namespace exclusion that cannot be shown.
The answer of 2026-11-28 is "Keep all three",
whose chosen text says two forces pass "every endable holder" and "still refuse at these three",
and the record reads its own answer as covering the three guards and nothing more:

<!-- quote: doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1214-1217 -->
> The question the round left on question 7 is answered by this record,
> which reads the answer as covering the three guards and nothing more:
> "The question also listed eight states the act cannot read or cannot finish,
> which stay refusals because force has nothing to pass there."

The same record says of the eight that they are "covered by the question's text and by nothing more",
and the question's text is not kept.
The design's own question 7 names "a blind read" among them
(`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:2198-2200`),
but that is the design's list,
and the handover entry that carried the question said that if the answer covers only the three,
"the other eight are the design's proposal and need an owner's yes"
(`doc/handover/questions-for-the-owner.md` before commit `2eda433bb4`).
The owner's acceptance of the forced-removal design on 2026-11-23 says the forced removal
"refuses before ending anything when it cannot enter or read a holder",
which names a candidate holder,
and that same design keeps an incomplete scan as a report that is "never read as clear" and not a refusal
(`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1594-1603`, `:2996-2999`).
```

R10.
Replace A's "One concrete example" (page lines 926-932) with:

```markdown
One concrete example:
another account's rootless container holds a copy of the clone in a namespace the scan cannot name.
The command destroys the clone's snapshots,
the pool refuses the head destroy as busy,
and the person reads:
"removal of `<slot>` cancelled itself: the head destroy was refused `dataset is busy` with the clone's own snapshot list empty,
so snapshots were destroyed and cannot be restored.
The clone is mounted at its slot."
followed by "This removal destroyed N snapshot(s), which no cancellation restores,"
and the list of their names.
Had the removal finished instead,
the report would carry:
"N namespace read(s) of the fresh scans could not be completed;
the destroy-anyway decision accepts that residual,
and a scan that saw no holder never proves there is none."
```

and replace B's example (lines 977-979) with:

```markdown
One concrete example:
a clone no container touches meets the same refusal as one a container holds.
No sentence of this release says that refusal,
because the code that would refuse (`plan_the_forced_removal`) is called by nothing,
so the person's text would be the design's:
"a removal that stops with a sentence naming the state and,
where a command helps,
the command".
```

R11.
In the copy only:
delete the last paragraph (the one about the second revision's question 2) and the empty heading,
and replace "(V1's second root-owned file,
`SPEC.md:10666-10669`)" with "(a scan run by root and carried to the wrapper in a file,
which the design plans and which is unbuilt)".

## What I ran

Reads only.
`git`,
plain and never by an absolute path to a Git binary,
and only the verbs the brief lists:
`log`,
`show`,
`diff`,
`rev-parse` (`git log -S`,
`git log -1`,
`git show <rev>:<path>`,
`git diff --stat`);
no `grep` verb (I used `rg`);
no configuration listed.
`rg` with a path every time,
`awk`,
`sed` and `cut` to print line ranges,
`diff` and `diff --brief` of the copy against the page's section,
`wc -l`,
`date --iso-8601=seconds`,
`test -e` for the five install paths,
`man` (section 5) for the four man pages,
`ls`,
`tr`.
`python3 -I` over the page's `check-the-quotations.py` (read first:
it writes nothing),
and an inline script that printed the text at each of the page's path-and-line citations (read-only,
writes nothing).
`gh issue view 6791 --json title,state,createdAt,body`:
a network read of one public issue;
nothing posted.
`mkdir --parents` and `chmod 700` for this folder.
No `systemctl`,
no `sudo`,
no signal,
no wrapper command,
no build,
no test,
no environment dump.
Short flags I used,
either because the tool has no long form or because I did not expand them:
`sed -n`,
`cut -c`,
`wc -l`,
`head -N`,
`ls -la`,
`python3 -I`,
`rg -v`,
`rg -i`,
`col -b`,
`git log -S`,
`git log -1`,
`git log -3`,
`git log -8`.

Scratch files I made and removed:
two,
both inside this review's folder and not under `keep/`:
a copy of the page's question section (made for the diff,
removed at once) and a copy of the design at `c5e2a13d0d` (made to read question 7 as it stood before the answer,
removed after).
Each was deleted with a literal `rm` of its own path;
the folder now holds only `keep/review.md`.

## What each finding of the read of the second revision became

"Made" means the page or the question does what the finding asked,
as I checked it at the commit above.

- B1 (the defect was mended on `main`):
  **made.**
  The defect section is gone,
  the mended behaviour is stated from `holder_scan.rs:98-122` and `:385-424`,
  `SPEC.md:10553-10556` and `:10584-10585`,
  the controls at `holder_scan_tests.rs:695`,
  `:722`,
  `:774` (read:
  the three tests stand at those lines),
  and the commits `0cf1066a06`,
  `52a87b823a`,
  `967ac03535` exist with the stated dates.
- B2 (the project's earlier answers decide most of Question 1;
  Option C described as refused):
  **made,
  with a new premise that is not shown.**
  The four decisions are cited,
  quoted and adopted (all quotes verified by the checker);
  "what the project refused" is gone;
  the cancellation is stated.
  But the page then sets them against a later answer it has not shown decides the matter (K1).
- B3 (A and B complements,
  A promised by the records):
  **made for the read,
  not for the option set.**
  The mount-table read is a defect with issue 6791 (read;
  open);
  the option set is still not one decision (K6,
  F-h).
- B4 (A's stop point was neither the built one nor the design's):
  **made.**
  The page states both orders as facts (`removal_completion.rs:141-154`,
  `removal_entry_unmount_and_plan.rs:118-120`,
  design `:1708-1710`,
  `:2132-2134`).
  B's text still does not say what is left (F-e).
- B5 (quoted words the record does not carry):
  **made.**
  The record is quoted,
  the design's gloss is marked as the design's (`...two-forces-...-design.md:1069-1071`).
- B6 (omitted records):
  **made,
  except the two that matter most** (`:1214-1217` and the owner's free text at `:286`,
  K1).
- B7 ("never been asked" was false):
  **made.**
  The walk is adopted with the veto open from the design's `:1463-1474`,
  `:1268-1274` and the acceptance record's `:28-44`,
  and the privacy-cost gap is stated.
- B8 (the headline benefit unreachable under the built order;
  "no record has decided" false):
  **made**,
  but the page's summary of the 6793 record omits its narrowing (F-e).
- B9 (the "needs" lines misstate what separates the options):
  **made.**
  The man pages and the installed profile say what the page says (I read `proc_pid_cwd(5)`,
  `proc_pid_fd(5)`,
  `proc_pid_mountinfo(5)`,
  `proc(5)`,
  and `/etc/apparmor.d/zed`).
  One residue at page line 674 (M-a).
- F1 ("what is built ends no process under any count"):
  **made in the body,
  regressed in the question** (K5).
- F2 (the page contradicted itself on a root command):
  **made.**
  The page's question section prints no root command (`rg` for "as root",
  "sudo",
  "pkexec" over lines 786 to 994 finds none).
- F3 (the recorded cancellation missing from the option):
  **made in A**,
  with an overclaim ("the one thing that can happen",
  F-g).
- F4 (a person who has not read the page cannot answer):
  **partly made.**
  The preamble defines mount namespace,
  scan and two forces;
  F-b lists what stays undefined;
  the copy defines nothing.
- F5 (option order did not follow the ranking):
  **made.**
- F6 (a copy conflated with a reference):
  **made.**
  `SPEC.md:10613-10617` says what the page says.
- F7 (B was the page's narrowing;
  kernel threads):
  **made.**
  The narrowing is dropped and the records' reading is cited;
  F-f notes the residue in B's counts.
- F8 (counts and moments):
  **made for the moments** (every count carries one and matches the output file);
  residue in the range (F-f).
- F9 (a cost listed under "Gives up"):
  **moot,
  and the answer's claim is false** (M-c).
- F10 (the ranking left out the question's own criterion):
  **made for the criterion's statement,
  not for its content.**
  The measure is named,
  but the ranking omits the owner's own words and rests on a build state (K6,
  F-d).
- F11 (the measurement the second question cited had no committed source):
  **made.**
  `measure-another-accounts-references.py` is beside the page and its output reports 728 of 728 refused for `cwd`,
  `root`,
  `fd` and `ns/user` at 15:38:41 and 15:38:42.
- F12 (the claim that every record is cited where it bears):
  **partly made** (F-j).
- F13 (A was Recommended while its delivery claim was unobserved):
  **made,
  moot.**
  The mount-table read is no longer ranked;
  the new A rests on built behaviour,
  which I read.
- F14 (a wrong citation and an unsupported one):
  **made.**
  V1 at `:3042-3048` and V2 at `:3051-3057` are right,
  and the delegation record is no longer cited for what it does not decide.
- F15 ("mount numbers are per namespace"):
  **made on the page** (15 pairs of 6 namespaces,
  none shared,
  in the output file;
  the man page quote stands),
  **not made in issue 6791's body** (M-b).
- F16 (line citations had moved):
  **not made.**
  Marked quotations are right (23 of 23),
  unmarked citations are wrong in at least four places,
  the page overstates what its checker covers,
  and the question still cites a `SPEC.md` line (F-i,
  F-a).
- M1 (the adjacent-pair reason):
  **made.**
- M2 (evidence inside one text file):
  **made.**
  The six `.py` files are beside the outputs.
- M3 (the question promised the account's name):
  **made.**
  The line names the namespace and the mount point (`fresh_holder_scan.rs:122-140`).
- M4 (ordinal pointers):
  **made**,
  with two references by number to another document's questions (M-d).
- M5 (a cost the question could cite):
  **made in the body** (0.33 ms,
  from the package record,
  lines 173-174);
  the question no longer needs it.

## Claims I checked and found true

- The wrapper's live scan runs as the person:
  `fresh_holder_scan.rs` `TheLiveHolderScan` calls `scan_holders` on `/proc` with its own namespace and root.
- The scan counts every refused link and lists up to a bound,
  and a flood no longer hides a holder (`holder_scan.rs:385-424`).
- A named holder stops the destruction at every force count;
  at two forces the act is asked first and a fresh scan then stops the removal if the holder is still there (`removal_completion_holder_scan.rs`,
  `removal_act_the_order_asks_for.rs:77-135`).
- `plan_the_forced_removal` has no non-test caller (`rg` over `src/` outside `*_tests.rs`:
  only its definition at `holder_preflight.rs:445` and the re-export at `mod.rs:473` and a source-guard listing).
- Counts:
  1,108 refused thread links,
  683 kernel,
  425 user-space,
  at 15:38:33,
  in both passes of the output file;
  728 of 728 another-account tasks refuse `cwd`,
  `root`,
  `fd`,
  `ns/user`;
  15 pairs of 6 namespaces share no mount number;
  1,311 of 1,317 tables opened.
- The five install paths the page says are absent are absent (re-read at 2026-11-30T16:27:49-05:00);
  `/etc/apparmor.d/zed` grants `capability sys_admin` and has no `ptrace` or `signal` rule;
  `/etc/apparmor.d/local/zed` is absent.
- The man-page words the page quotes stand (`proc_pid_cwd(5)`:
  "governed by a ptrace access mode PTRACE_MODE_READ_FSCREDS check";
  `proc_pid_mountinfo(5)`:
  "a unique ID for the mount (may be reused after umount(2))").
- The two quoted owner texts the question gives to the project,
  "Two force" and "Destroy anyway",
  stand in their records as quoted (`:306-307`,
  `:2868-2873`).
- All 23 marked quotations match their sources at HEAD.
- The 6793 record exists on `main` at `3ca71bb7bc` (2026-11-30T16:02:33-05:00),
  is marked unapproved and non-final,
  and files issue 6793 as the page says.
- The page uses no em-dash or en-dash (`rg` over the page and the copy:
  none).

## What I did not verify, and why

- **The question the owner saw on 2026-11-28.**
  The repository does not keep it,
  and the transcript of the question tool is not in the repository.
  Everything in "Why the default decides it" about what the owner was shown is therefore from the records' own readings and the design text of the day,
  and the strongest counter is stated.
- **Whether the owner's priority work is moving today.**
  The handover names a priority from 2026-11-29;
  I did not look for a later word.
- **A root scan's frequency of unread reads on a machine like this one.**
  Running it needs root and a guest;
  I read the one committed guest reading (`incomplete=0` at baseline,
  on a fixture of 212 to 412 tasks) and the bound's own doc,
  and measured nothing new.
  This is the one measurement the finished-state decision would turn on.
- **When the code's doc gained the words "it meant to".**
  I took the date from `git log -S` (`add61d06d6`,
  2026-11-25T14:39:53-05:00 for the code;
  `06cf14219a`,
  2026-11-28T08:57:35-05:00 for the two-forces design);
  I did not read those commits' diffs.
- **The derived sentences in the replacements.**
  Three carry an inference and say so:
  that an account can make a root scan incomplete and so stop another person's removal (R6,
  R7,
  derived from the bound's note),
  that B ends no process only if its refusal comes at the first scan (R8,
  read from the call order),
  and the count of 43 tasks (subtraction over the output file's detail lines;
  I read the summary lines of all four passes and the detail lines of the first three in full and of the fourth as far as its ended tasks).
- **Any run of the wrapper,
  any build or test.**
  None,
  as briefed.
  The cancellation's behaviour,
  the head destroy's refusal paths,
  the handler's wait and the claim that the release does A at two forces are read from source,
  which `QAB` calls inference.
- **The handler's answer to a `mount` request after a refused destroy.**
  Read from the self-cancelling answer's docs and printed lines;
  not run (the handler is not installed).
- **`hidepid`,
  `listmount(2)` and `statmount(2)`.**
  The page does not claim a measurement for them and I did not probe them.
- **Whole files.**
  I read whole:
  the page,
  the copy,
  the read of the second revision,
  the 6793 record,
  the two sections of `AGENTS.md`,
  the acceptance record from `:12` to `:62`,
  the two forces design's lists and question 7,
  the owner-answers record from `:236` to `:380` and `:1040` to `:1300` and `:1780` to `:1800`,
  the scan's `holder_scan.rs` from the top to `:140` and `:330` to the end,
  `removal_completion.rs` from `:60`,
  `removal_completion_holder_scan.rs`,
  `removal_act_the_order_asks_for.rs` `:60` to `:135`,
  `unmount_request.rs` `:1` to `:100`,
  the guest reading `:40` to `:60` and `:190` to `:232`,
  and the passages named.
  I did not read all of `SPEC.md`,
  the forced design,
  the owner-answers record or the worktree design proposal;
  a passage elsewhere that settles K1 the other way would change the verdict.
  In particular the accepted forced design is `5,136` lines and I read its blind-spot,
  unknown,
  incomplete-read and choices passages (`:1440-1610`,
  `:2205-2225`,
  `:2812-2830`,
  `:2976-3000`,
  `:3030-3060`) and searched it for the scan-incomplete wording,
  not the whole.
- **Every one of the page's 67 path-and-line citations.**
  I printed the text at each and judged the ones that bear on the question and on the page's account of the project's decisions;
  the checker covers the marked ones.
- **The page's remaining sections** ("What this page does not settle",
  "What was not verified",
  the answers to the read of the first revision) beyond what the findings above cite.
