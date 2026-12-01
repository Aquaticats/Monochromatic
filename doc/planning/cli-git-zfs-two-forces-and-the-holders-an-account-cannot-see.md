# Two forces and the holders the account cannot see: what the scan names, and what the records decide

Status:
a proposal page written by an agent,
**unapproved and non-final**.
This is the fourth revision,
made on 2026-11-30 from the gate read of the third revision,
which is copied beside this page as `gate-read-of-the-2026-11-30-third-revision.md`.
It changes no code and asks nothing.
The third revision put one question to the owner.
The project's own record of it found that the records already decide the question,
and this revision adopts that answer with the records' own words and the veto open.
Every adoption the page makes is marked open to a veto,
and the veto is the only door out of any of them.
The owner declares this page complete.

What this revision changed,
in one list,
and each item is answered in full under "Answering the gate read of the third revision".

- the one question is gone,
  and a section states what is decided,
  by which record,
  and what a veto would change (K1);
- the premise that two decisions of the project collide is replaced by the records that decide it,
  including the record's own reading of its answer (K1);
- four sentences the source contradicts are corrected,
  each with the place it is read at (K2,
  K3,
  K4 and K5);
- the option set is gone,
  and with it a decision it bundled and a ranking that rested on a build state (K6);
- no copy of the question is kept,
  because the question is not put (F-a);
- the section that replaces the question defines every term it uses (F-b);
- the two sentences a person reads are quoted from the source that prints them (F-c);
- the owner's own words on force stand beside the chosen option's text (F-d);
- the record's own narrowing is stated,
  and the order of a two-force removal is stated as decided since 2026-11-30 (F-e);
- the count of another account's tasks is the stable one,
  taken from the output file (F-f);
- the four outcomes of a refused head destroy are stated (F-g);
- the blind refusal's own wording,
  and which unread reads would count,
  stand as the open thing they are (F-h);
- the wrong citations the read names are re-taken at this branch's `main`,
  and the page says what its quotation checker covers (F-i);
- the records an earlier answer named without a path are named with one,
  or the claim goes (F-j);
- the sentence on `SIGTERM` and `SIGKILL` no longer contradicts "at one force or at none nothing is ended" (M-a);
- issue 6791's stale clause is named where the page corrects it,
  and no comment on the issue is posted,
  because this round changes the page and its evidence and nothing else (M-b);
- an answer no longer says a measurement stands where it does not (M-c);
- the earlier question is named rather than pointed at by its number (M-d);
- the sentence a person reads under the adopted answer is quoted where that answer is described (M-e).

What it rests on:

- the owner's answers of 2026-11-27,
  2026-11-28 and 2026-11-29 and the designs they bind,
  the forced removal's authority record of 2026-11-22,
  the forced removal design the owner accepted on 2026-11-23,
  the holder-scan record of 2026-11-23,
  the two-forces design,
  the design proposal,
  and the owner-answers records of 2026-11-28 and 2026-11-29,
  all read in this worktree,
  the last of them for its sections "Two questions that are not asked" and
  "The order of a two-force removal (issue 6793)";
- the code of `package/git-policy/cli` at this worktree's `main`,
  read and never run:
  no wrapper command and no build or test of that package ran this round;
- a read of this machine on 2026-11-30 from `15:38:19` to `15:38:48 -05:00`,
  with the programs and their outputs beside this page,
  with no signal sent,
  no ZFS or `zpool` verb,
  no mount,
  no `sudo`,
  no unit started or stopped and no privilege used;
- a read of this machine at `2026-11-30T17:48:42-05:00` of the five install paths below;
- the gate reads of 2026-11-30 of the second and the third revisions,
  both Claude Sonnet passes,
  which are second passes by the same vendor as this page's writer,
  and not independent reviews.

Nothing here is exercised against a real clone,
a real container or a real system service.
The handler that would answer a removal is not installed,
so no state this page is about can be reached here yet,
and a removal's unmount and a cancellation's `mount` request both wait on that handler.
Measured at `2026-11-30T17:48:42-05:00` with `test -e`:
`/usr/libexec/monochromatic-git-policy-cli`,
`/run/git-worktree-clone-mount-results`,
`/run/git-worktree-clone-mount-readiness`,
`/etc/systemd/system/reconcile-git-worktree-clone-mounts.service`,
and `/etc/apparmor.d/local/zed` are all absent.
The second revision's read of `zfs list -H -o name` at
`2026-11-30T07:31:17-05:00` named no dataset that holds `worktree` or `clone`.
This round did not repeat it,
because its brief forbids a command that opens `/dev/zfs`,
and nothing on this page rests on it.

## The owner's words, and who decided what

The owner's words for two forces are the ones this page stands on,
in the owner-answers record of 2026-11-28:

<!-- quote: doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:306-307 -->
> > Two force does everything.
> > One force - you pick.

The repository's records call the person who answers in the question tool "the project",
and this page does the same.
The authority record's status reads "Accepted 2026-11-22 in the question tool"
(`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:5-6`).
So "the project" here means the answers given in the question tool,
recorded in the records named beside each one,
and never an inference from a design's own words.

The design those answers bind is
`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
and its ten decisions were answered in three ways,
which the record counts itself
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1050-1052`):

- the decisions the question's text stated:
  numbers 1,
  3,
  4 and 6,
  whose text was stated in a question the owner answered without a veto,
  as the record says in its own words
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1100-1116`),
  and each is marked "Unapproved and non-final beyond what that text said" (`:1116`);
- the decisions the owner answered as questions:
  numbers 2,
  5 and 7,
  "End it too" (`:1077-1096`),
  "Detach first" (`:1054-1076`) and "Keep all three" (`:1118-1141`),
  in the record's own words;
- the values not asked:
  numbers 8,
  9 and 10 are the session's picks with the veto open
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1219-1227`).

### What one force does

One `--force` is the session's pick with the veto open,
and it refuses at a person's lock,
at a clone it cannot prove,
at a holder in the caller's own session or among the command's ancestors,
and under the service manager
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:346-362`).
The accepted channel record gives another account's task and a unit's task
to a single `--force` through the root handler
(`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:27-37`).

### What two forces end today

Two forces end the holders a fresh scan names in another mount namespace,
through each holder's own pin,
and the removal's own opening line says so:

<!-- quote-block: package/git-policy/cli/src/native/worktree_copying/worktree_removal_said_before_it_runs.rs:139-139 -->
```text
        "Two forces ask the forced removal to end the holders a fresh all-namespace scan saw, through each holder's own pin; a scan names one task per mount namespace that keeps a copy, the lowest-numbered task of that namespace this account may read, which can be any task of the account and not the one using the clone, so what that task had not saved is lost. A holder that is this command's own session leader or one of its ancestors is ended by a child of the command's own session, and a holder that takes the clone after that act stops the destroy. A process of this command's own mount namespace that holds the clone through its working directory or an open file is named by no read of this release and is ended by no count: leaving that folder is what frees it."
```

The act is `SIGTERM` to every blocker,
a wait,
and `SIGKILL` to the survivors,
with the caller's own liveness checked before the kill
(`package/git-policy/cli/src/native/worktree_clone_forced_removal/blocker_end.rs:1-6`).
The call is made only when the count is two
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs:185-191`).
At one force or at none nothing is ended.
What is unbuilt is the root handler's ending of another account's task and of a unit's task,
because the handler is not installed here.

The second revision said "What is built ends no process under any count".
That was wrong and is retracted:
what is unbuilt is the named channel,
not the ending of every holder under every count.
Where the second revision's own sentences are quoted on this page,
they are at its last commit,
`2e37d4bf2e` of `2026-11-30T07:32:40-05:00`.

## What the scan names today, from the source at `main`

The second revision stated a defect of the scan and built its first question on it.
The defect was real and was mended on `main` before the second revision was written:

- red at `0cf1066a06`,
  `2026-11-30T06:58:54-05:00`,
  "a control shows a flood of refused links hides a holder the scan can read";
- the mending commit at `52a87b823a`,
  `2026-11-30T07:27:07-05:00`,
  "the holder scan reads every namespace it can however many refused links",
  and it counts them truly;
- on `main` by the merge `967ac03535` at `2026-11-30T11:06:32-05:00`.

What the code does now:

- the detail budget is spent only on the findings of the namespaces the scan reads,
  which the constant's own doc says
  (`package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:98-104`):

<!-- quote-block: package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:98-104 -->
```text
///  The findings this bounds are the ones read from a namespace's mount table,
///  one per namespace cause and one per mount of the clone,
///  and never a thread's refused namespace link:
///  those are counted and listed under `MAXIMUM_REFUSED_LINKS_LISTED`,
///  because a machine refuses thousands of them,
///  and they say nothing about the namespaces the scan may read.
pub const MAXIMUM_DETAIL_LINES: usize = 1024;
```

- a refused link has a bound of its own,
  which is `MAXIMUM_REFUSED_LINKS_LISTED`,
  and the constant says why the number of links is never bounded while their lines are
  (`package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:106-122`);
- the loop counts every refused link,
  lists at most the bound,
  and adds one `RefusedLinksPastTheBound` that names the true count,
  so the count is never cut
  (`package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:385-414`):

<!-- quote-block: package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:395-414 -->
```text
    let mut listed: DetailBudget = DetailBudget::new(MAXIMUM_REFUSED_LINKS_LISTED);
    let mut refused: usize = 0;
    for link in &listing.unreadable {
        refused += 1;
        if !listed.take() {
            continue;
        }
        scan.incomplete
            .push(IncompleteRead::NamespaceLinkUnreadable {
                thread: link.thread.clone(),
                reason: bounded_reason(link.reason.as_str()),
            });
    }
    if listed.exceeded {
        scan.incomplete
            .push(IncompleteRead::RefusedLinksPastTheBound {
                counted: refused,
                bound: MAXIMUM_REFUSED_LINKS_LISTED,
            });
    }
```

- the namespaces are then read from the detail budget,
  which no refused link spends
  (`package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:415-424`).

The specification states the same two facts in its own words:

<!-- quote: package/git-policy/cli/SPEC.md:10553-10556 -->
> A refused thread link is not a finding of a namespace:
> it is a thread whose namespace is unknown,
> it is never a namespace,
> and it spends neither the finding bound nor the reading of a namespace.

<!-- quote: package/git-policy/cli/SPEC.md:10584-10585 -->
> So a holder standing behind a flood of refused links is in the result exactly as it is without one,
> and a scan on a machine whose account is refused thousands of links still reads every namespace it may read.

The controls the second revision said did not exist do exist,
in `package/git-policy/cli/src/native/clone_holder_scan/holder_scan_tests.rs`:

- `a_flood_of_refused_links_does_not_hide_a_holder_that_stands_after_it`,
  at `package/git-policy/cli/src/native/clone_holder_scan/holder_scan_tests.rs:695`;
- `a_flood_of_refused_links_is_counted_in_full_and_listed_to_its_bound`,
  at `package/git-policy/cli/src/native/clone_holder_scan/holder_scan_tests.rs:722`;
- `a_holder_behind_a_flood_of_refused_links_is_the_one_without_it`,
  at `package/git-policy/cli/src/native/clone_holder_scan/holder_scan_tests.rs:774`.

The count a sentence prints is the count of reads and not of lines,
which the mending round's own record lists sentence by sentence
(`package/git-policy/cli/doc/release-pass-findings-2026-11-27.md:4573-4603`).

So what the scan names today is this.
It names every namespace it may group through a thread whose link it can read,
and every mount of the clone's dataset in those namespaces,
and for the account's own namespace its own mounts.
It does not claim to have read a namespace whose threads' links were all refused,
because it has no way to know which namespace such a thread stands in,
and that is the one thing left to decide about below.

The second revision also said the mending branch held no commit of its own.
That sentence is not repeated:
this round may not run `git reflog`,
so it cannot say what that branch ref held at `07:31:17`,
and it can say only that both commits are dated before that moment and both are on `main` now.

### Kernel threads are not a class to leave out

The second revision wrote that a kernel thread has no working directory,
and no descriptor into a clone,
and so could be told apart from a holder.
Two records on `main` say otherwise,
and the page takes theirs:

<!-- quote: package/git-policy/cli/SPEC.md:10586-10595 -->
> A kernel thread is not left out of that set:
> the kernel creates one with no namespace of its own,
> so it shares the namespace of the task that created it,
> and an `io_uring` worker is created from the submitting task itself with
> `CLONE_FS | CLONE_FILES | CLONE_VM` and no namespace flag,
> which `kernel/fork.c` writes in `create_io_thread`,
> so such a worker is in its submitter's mount namespace,
> with its submitter's working directory and open files.
> Which of those threads a scan's rights reach is therefore settled by the capability set alone,
> and not by the kind of task.

<!-- quote: package/git-policy/cli/doc/release-pass-findings-2026-11-27.md:4566-4569 -->
> So a kernel thread can hold what the scan looks for:
> one made by `kthreadd` holds the init task's namespace,
> and one made by `create_io_thread` holds its submitter's namespace,
> working directory and open files.

The record's next sentence is the rule this page follows,
"a `Kthread: 1` line therefore settles nothing about who holds a clone" (`:4570`).
The record's io_uring example is not visible on this kernel:
a walk of every `/proc/<pid>/comm` at `2026-11-30T15:38:48-05:00` found no `iou-*` task at all.
The second revision's own reader measured eleven of them showing `Kthread: 0`.
So a `Kthread: 1` thread's own file-system state is its creator's,
and whether a refused link of such a thread counts as a namespace it did not read is open,
in the terms the record leaves it.

## What this account can and cannot read, measured

Two reads are measured here,
and they are different questions:

- which tasks' mount-namespace identity link this account may read,
  which is what the built scan needs before it reads a namespace's table;
- which tasks' mount table this account may open,
  which is what a reader needs to see a copy of the clone in it.

The programs are files beside this page,
and each count below comes from the output of one of them.

All of them are in the file `measure-what-the-account-can-read-2026-11-30-15-38.txt`,
which the round wrote and the programs filled:

- `measure-what-the-account-can-read.py` with four passes;
- `measure-thread-links.py` with two passes;
- `measure-mount-table-candidate.py` with two passes;
- `measure-another-accounts-references.py` with two passes;
- `measure-mount-ids-across-namespaces.py` with one pass;
- `measure-own-refused-tasks.py` with one pass.

The earlier read of the same day,
from `06:50:23` to `07:10:00 -05:00`,
is the other output file beside this page,
and it prints the three programs that produced its sections.

### The identity links

One pass over `/proc`,
each task's `/proc/<pid>/ns/mnt` read,
and each refusal split by the `Kthread:` line of `/proc/<pid>/status`
and by the account that owns `/proc/<pid>`,
took 44 milliseconds at `2026-11-30T15:38:19-05:00`.
It answered:

- 1,317 `/proc` entries;
- 578 process links readable and 739 refused;
- 686 of the 739 refusals are kernel threads;
- 53 are user-space tasks,
  of which 5 are this account's own and 48 are another account's.

Four passes inside eight seconds answered 1,317,
1,308,
1,310 and 1,308 entries,
and refused 739,
737,
741 and 738 links.
686 of those refusals were kernel threads every time,
and 5 were this account's own every time,
with 48,
46,
50 and 47 of another account's.
The machine churns by a few tasks between passes,
so each count carries its own moment.

The same walk counted the threads rather than the processes,
because the built scan reads a link per thread.
At `2026-11-30T15:38:33-05:00` it refused 1,108 thread links,
683 of them kernel threads and 425 user-space threads,
and a second pass of the same shape answered the same.

### The tables

`/proc/<pid>/mountinfo` is a different file from the link,
and this account may open it for nearly every task on this machine.
At `2026-11-30T15:38:37-05:00` the pass answered:

- 1,317 `/proc` entries and 1,311 tables opened;
- the six it could not open answered `No such file or directory`,
  which is a task that ended between the listing and the read;
- 555 tables carry exactly the mount numbers this account's own table carries,
  which is how a table of this account's own namespace is told from a table of another one;
- 756 carry a different set,
  46 of them this account's own tasks and 710 another account's;
- 44 of those 756 name one of this account's own ZFS datasets,
  at a mount number this account's table does not have.

This machine has no clone on its route,
so those 44 are the ordinary ZFS mounts of datasets this home reaches,
and none of them is a copy of a cloned worktree.
What they show is the shape of the read:
a table of another namespace,
opened by this account without privilege,
and a row in it whose source is one of this account's datasets at a mount number of its own.

### Another account's working directory, root, descriptors and user namespace

The second revision said `cwd`,
`root` and `fd` were refused for every task of another account tried,
and cited a moment whose program read none of them.
A program that reads them is beside this page,
and at `2026-11-30T15:38:41-05:00` and again at `15:38:42-05:00` it answered:

- 728 tasks of another account tried;
- `cwd`,
  `root`,
  `fd` and `ns/user` refused with `EACCES` for all 728 of them,
  every time.

That is the split the rest of this page turns on:
the account can open a task's mount table,
and cannot read where that task is working,
what it has open,
or which user namespace it is in.

Why is stated by the man pages and not by this machine.
`proc_pid_cwd(5)` and `proc_pid_fd(5)` both say that permission to read them is
"governed by a ptrace access mode PTRACE_MODE_READ_FSCREDS check",
and the scan's own specification says the same of `ns/mnt`
(`package/git-policy/cli/SPEC.md:10508-10516`).

### This account's own five refused tasks

Five tasks of this account have their identity link refused,
and the reason is documented rather than mysterious.
At `2026-11-30T15:38:48-05:00` the reasons were these:

- `systemd --user` keeps its own `ns` folder (`1000:1000`),
  answers `ns/user` refused,
  and carries one capability in `CapEff` (`0000000800000000`);
- `(sd-pam)`,
  `polkit-kde-auth` and `keepassxc` have their `ns` folder owned by `0:0`,
  which `proc_pid(5)` gives as the sign of a task whose `dumpable` value is not 1,
  and carry none;
- `kwin_wayland` has `0:0` too and carries one of its own (`0000000000800000`).

The same pass saw a sixth entry,
a wrapper process of this account whose `ns/user` was readable and whose `cwd` read
answered `No such file or directory`,
which is a task that ended during the read.
The scan's specification names both long-lived causes in one sentence
(`package/git-policy/cli/SPEC.md:10508-10516`).
This page names the five by their program's own word and names no other account's task.

### What the counts mean, and what they do not

- The blind class is not every task of another account:
  of the 48,
  46,
  50 and 47 user-space tasks of another account whose identity link the four passes refused,
  5,
  3,
  7 and 4 ended before their mount table was read,
  and the other 43 answered a table in every pass,
  while most of the 737 to 741 refused process links are kernel threads.
- The account is not blind to other namespaces' mounts.
  It is blind to their identity links,
  to their `root` links,
  to their tasks' working directories and open files,
  and to their user-namespace links.
- The identity of a namespace is not needed to see a copy of the clone in it:
  a table row is the clone when its filesystem type is `zfs`,
  and its source is the clone's dataset name,
  which is the match the scan itself makes
  (`package/git-policy/cli/src/native/mount_namespace_scan/zfs_source_mounts.rs:1-25`).
- A mount's number is unique among the mounts that stand at one moment,
  and the kernel may reuse it after an unmount,
  as `proc_pid_mountinfo(5)` says:
  "a unique ID for the mount (may be reused after umount(2))".
  Two tables can therefore be compared with each other exactly,
  and the package's own record reads it the same way
  (`package/git-policy/cli/doc/what-proc-answers-about-a-process-that-hides-its-working-folder-2026-11-30.md:124-127`):

<!-- quote: package/git-policy/cli/doc/what-proc-answers-about-a-process-that-hides-its-working-folder-2026-11-30.md:124-127 -->
> `proc_pid_mountinfo(5)` gives a mount's number as "a unique ID for the mount (may be reused after `umount(2)`)".
> Two mounts that stand at once therefore never share a number,
> so two processes whose tables share no number stand in different mount namespaces,
> and the folder at a path in one of them is not the folder at that path in the other.

  Measured at `2026-11-30T15:38:42-05:00`:
  of the 6 mount namespaces this account could read,
  15 pairs of tables were compared,
  and 0 pairs shared a mount number.
  No table that differs from this account's own shares a number with it either.
- A `/proc` mounted with `hidepid=1` refuses everything inside another account's `/proc/<pid>`,
  both files and subdirectories,
  so the table read fails there as well as the link,
  and `hidepid=2` hides those entries altogether
  (`proc(5)` under "hidepid=n").
  This machine's `/proc` is mounted `rw,nosuid,nodev,noexec,relatime` with no `hidepid`,
  which `findmnt --output OPTIONS --target /proc` answered at `2026-11-30T15:37:40-05:00`,
  and that shape was not measured here.
- The two readings were not made against a clone.
  No clone stands on this machine,
  so what the 44 rows would be with a clone mounted is not measured.

## What the records decide, and this page adopts

The repository's rule is that a settled decision which determines one answer is adopted
and recorded unasked,
with the veto open (`AGENTS.md` rule `QGR`).
Each adoption below names the record and quotes its own words,
and says what a veto would change.
The page keeps one distinction throughout:
a record's words are the project's,
and a design's sentence about them is the design's,
which is marked wherever it appears.

### A holder the scan sees stops the destruction

<!-- quote: doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:47-59 -->
> Asked:
> the project's earlier answer says "the scan that refuses the holders it sees stays",
> and two designs read that sentence in opposite ways.
> The project chose "A:
> cancel,
> delete nothing (Recommended)":
> the removal stops before any snapshot is deleted,
> attaches the clone at its slot again,
> and reports the holder.
> A removal that would have gone through had the holder left a moment later is cancelled and is run again by the person.
>
> This fixes the reading of the earlier sentence:
> a holder the scan sees stops the destruction.

Adopted here,
open to a veto:
a holder the scan names stops the removal,
and the removal puts the clone back at its slot and reports the holder.
A veto would make a seen holder something a force count passes.

### When the namespace exclusion cannot be shown, the removal destroys anyway

<!-- quote: doc/planning/cli-git-zfs-worktree-design-proposal.md:2868-2873 -->
> - Removal when the namespace exclusion cannot be shown.
>   Decided:
>   "Destroy anyway (Recommended)":
>   the scan that
>   refuses the holders it sees stays,
>   then the clone's snapshots and the head are destroyed.

Adopted here,
open to a veto:
a read that cannot show the exclusion does not refuse the removal by itself,
and the removal destroys the clone's own snapshots and then asks the head destroy.
A veto would make an incomplete read a refusal,
which is the refusal the design proposes and no record grants.
The section "What a two-force removal does with a namespace the scan could not read"
carries the whole of that adoption,
with the later record and with the record's own reading of it.

### A holder that surfaces after part of the history is gone

<!-- quote: doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:198-206 -->
> Asked:
> a holder no scan saw can surface at the head destroy,
> after some of the clone's own snapshots were destroyed,
> and the removal then cancels itself.
> The project chose "A:
> mount again and report (Recommended)":
> the wrapper attaches the clone at its slot again,
> with nobody present,
> and reports each snapshot that was destroyed.

Adopted here,
open to a veto:
what a person is left with after destroying anyway is a clone standing at its slot again,
a sentence naming the pool's word,
and the list of the clone's own snapshots that no longer exist.
The built path is the cancellation,
which the release's command path always hands the removal,
as an answer the removal may or may not have:
the command path builds the removal's inputs with `cancelling: Some(cancelling)`
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs:219`),
the answer is asked at the head destroy
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion_head_present.rs:203-217`),
and a removal with no answer keeps the stop it had
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_self_cancelling_step.rs:10-14`).

### The request's authority ends with the command that asked

<!-- quote: doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:190-194 -->
> The project chose "A:
> only while the command lives (Recommended)":
> the handler ends processes only while the very command that asked is still running,
> checked by its process identity before every signal and every unmount.
> Afterwards the standing request may still cause mount work that ends nothing.

Adopted here,
open to a veto:
a handler that answers after the command stopped may unmount,
and it ends nobody.
No file under `package/git-policy/cli/src/native/worktree_clone_mount_handler/` sends a signal,
and the protocol's two request kinds are `mount` and `unmount`
(`package/git-policy/cli/src/native/worktree_clone_mount_protocol/clone_mount_intent.rs:55-63`).

### Two forces end the holders a scan names, so a read changes who gets named

Adopted here,
open to a veto:
at two forces the removal already ends the holders a fresh scan names in another mount namespace,
which is the sentence quoted under "What two forces end today",
and the ending stage is decided.
So a read's question is who the sentence names and what the person learns,
and never whether anything is ended.

### Root's scan reads mount tables, and the handler's own walk reads the rest

The design the owner accepted on 2026-11-23 says what a holder is:

<!-- quote: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1463-1474 -->
> A holder is one of two things,
> and the design treats both with one proof:
>
> - a task whose mount namespace holds a mount of the clone's dataset,
>   which is what the root scan reports (F23);
> - a task whose working directory,
>   open file,
>   running executable,
>   mapped file,
>   root,
>   thread working directory or bound unix socket lies inside a mount of the clone,
>   which the scan does not report and which the handler's own walk finds.

and the walk is new code the design costs out:

<!-- quote: doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1268-1274 -->
> - L14.
>   The task matcher over `cwd`,
>   descriptors,
>   `exe`,
>   `map_files`,
>   `root`,
>   the threads' own working directories and bound unix sockets is new code over the handler's own walk;

The owner accepted that design by choosing "Accept it (Recommended)".
The same record describes what was accepted as one that
"refuses before ending anything when it cannot enter or read a holder"
(`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:28-44`).

Adopted here,
open to a veto:
root's scan of another account's working directory and open files stands as the design states it,
bounded as that design bounds it.
The second revision asked whether the owner had ever allowed this,
and said the owner "has never been asked".
That is not what the records show:
the walk is in the design the owner accepted,
and the acceptance is the answer.
One thing the record does not show is that the owner was told the privacy cost in those words,
and that is real.
A veto here is a statement that root's reading of every account's working directory and
descriptors was not what the acceptance covered,
and a veto would put the walk back to mount tables only.

Three facts the second revision's question needed,
all read from files and none run:

- the same capability separates every one of these reads.
  `ns/mnt`,
  `cwd` and `fd` are all refused without a ptrace-grade access,
  as `proc_pid_cwd(5)` and `proc_pid_fd(5)` say for the last two,
  and as `package/git-policy/cli/SPEC.md:10508-10516` says for the first.
  The committed guest reading of a scan run without `CAP_SYS_PTRACE` names no holder at all
  (`package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md:207`).
  So "mount tables only" is not cheaper to allow than the fuller walk.
- ending a process is not a read at all.
  `SIGTERM` and `SIGKILL` are what the ending stage sends wherever the count ends anything,
  and a missing `signal` rule costs the ending and never the naming.
- the installed profile is narrower than either question assumed.
  `/etc/apparmor.d/zed` grants `capability sys_admin`,
  `@{PROC}/@{pids}/mounts r` and `owner @{PROC}/@{pids}/fd/ r`,
  and it has no `ptrace` or `signal` rule,
  and `/etc/apparmor.d/local/zed` is absent,
  read as files at `2026-11-30T15:37:40-05:00`.
  Its `owner` qualifier refuses another account's descriptors in the profile,
  as well as in the kernel,
  and its `mounts` path is not even the `mountinfo` file the read opens.
  Which capability AppArmor mediates at a zedlet's calls was not checked here,
  and the owner's step-19 answer names exec,
  `dac_read_search` and the mount rules only
  (`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md:101-115`).

### What a holder's line names

Adopted here,
open to a veto:
the line names the namespace and the mount point,
which is what the built writer prints
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/fresh_holder_scan.rs:122-140`).
This page promises no other account's name and no command line.
Whether a line ever carries one is on the list under "What this page does not settle".

## The defect this page states, and the issue it filed

A read the wrapper could make and does not is a defect we control,
and this page says so rather than offering it as a choice.

The scan needs a task's namespace identity link before it can read that task's namespace,
and where the kernel refuses the link the scan reads no table through that thread.
The account can open that task's own `/proc/<pid>/mountinfo`,
which is measured under "The tables".
So a copy of the clone in that task's mount namespace is named by no line today,
even though the account could see it.

A GitHub issue was filed for it,
and this page names it.
Issue 6791 asks for that read:
the holder scan should read a refused task's own mount table,
because that table names the copy even where the namespace link is refused.
The search before filing found no existing issue for this read.
`gh issue list --search` with "holder scan",
"mount table",
"mount namespace holder",
"another account holder" and "namespace link refused" names no issue for it,
and issue 6321 is about a process of this account hiding its working folder,
which is another read.

What the read would give,
read from the code and not run:

- a task's own table,
  parsed by the parser the scan already uses,
  and matched by the same rule,
  which is a `zfs` type and the clone's dataset name;
- a row at a mount number this account's own table does not carry,
  which is a copy of the clone in another mount namespace;
- positives and not negatives:
  a task chrooted away from the clone renders a table without it,
  and the `root` link that would show the chroot is refused;
- a per-task answer,
  so two tasks of one namespace are two rows,
  deduplicated by mount number,
  which is unique across two tables at one moment;
- no namespace that holds no task and no mount detached from every namespace;
- no holder that is only a reference,
  because a working directory or an open file is refused to this account;
- nothing under `hidepid=1` or `hidepid=2`;
- a table as it is at the moment of the read,
  so a copy mounted afterwards is missed.

Its cost is measured on `main` for the same read at another place.
One pair of mount tables read and compared costs 0.33 ms at the median,
0.33 ms to 1.83 ms over fifteen readings,
and the reading as a whole stays inside the spread between two scans of the same code
(`package/git-policy/cli/doc/what-proc-answers-about-a-process-that-hides-its-working-folder-2026-11-30.md:170-183`).

A row is another process's own data,
and the act's signal does not rest on it.
The act's pin proves a task's number and start time either side of `pidfd_open`
(`package/git-policy/cli/src/native/worktree_clone_forced_removal/blocker_end.rs:401-425`),
and the request's nonce and the dataset's GUID are compared before a line is used.
The second revision rested this on the delegation record.
That record decides only what the route's account may hold on the checkout,
its descendants included,
and says nothing about another account mounting a ZFS filesystem
(`doc/decision/cli-git-zfs-delegation-forbids-allow.md`),
so this page rests the answer on the act's own proof instead.

What a run in a guest would have to show,
before anyone may rely on the read:

- a clone mounted in a second account's mount namespace,
  a task of that namespace whose link the reading account is refused,
  and the row found at a mount number the reading account's own table lacks;
- the same read before the copy is made,
  which must answer no row;
- a task of that namespace chrooted away from the clone,
  whose table carries no row;
- two tasks of one namespace,
  whose rows carry the same mount number;
- the reading account's own copy,
  reported as its own mount and never as another namespace's holder;
- the read under `hidepid=1`,
  where the table must be refused and the read must say so rather than answering clear.

No run of this round rented a guest,
and the first positive has not been seen.

## What a two-force removal does with a namespace the scan could not read

The words this section uses.
A mount namespace is a task's own view of the machine's mounted filesystems:
a container,
or a service with a private set of mounts,
has one of its own,
and a copy of the clone mounted there is invisible to a plain unmount of the person's copy.
The scan is the reading the wrapper makes before it destroys a cloned worktree's dataset:
it reads every running task's mount namespace and looks for a mount of that dataset.
Two forces are the count `git worktree remove --force --force <slot>`,
which is the count the owner's words call "Two force".
An incomplete read is a read the scan set out to make and could not finish.

The third revision put one question about the namespaces that stay unread.
This revision does not ask it.
The project's own record of the round that read the third revision says why:

<!-- quote: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4192-4198 -->
> - The page on holders the scan cannot see asked one question in its third revision.
>   Its reader found that the records already decide it:
>   an incomplete scan is reported and does not refuse a two-force removal,
>   which is what the release does.
>   The page's premise that two decisions collide is not shown,
>   and its question states four things the source contradicts.
>   A round corrects the page.

Two things were separable in the question,
and they stay separate:

- whether the scan reads every mount table the account can open,
  which is the defect issue 6791 asks for and is the wrapper's to mend;
- what a two-force removal does with the namespaces that stay unread even then,
  which is decided below.

### What an incomplete scan is, and what it is not

The code keeps the causes of an incomplete read apart in one module,
which names them:
a `/proc` root it could not list,
a thread whose namespace link it may not read,
the bound of the list of those links,
a task that ended before its table was read,
a table it may not open,
a namespace no live task was left to read through,
a namespace whose every task is chrooted away from the reader's root,
and the bounds the scan stops at
(`package/git-policy/cli/src/native/clone_holder_scan/incomplete_reads.rs:1-10`).

A namespace no task holds is not among them,
which is the correction the gate read of the third revision asked for under K3.
The module says why:
such a namespace is named by no file the scan reads,
so the scan cannot say it exists,
and it reports no gap for it either
(`package/git-policy/cli/src/native/clone_holder_scan/incomplete_reads.rs:24-28`).
The committed guest reading prints the same:

<!-- quote-block: package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md:216-216 -->
```text
    SCAN pinned-namespace invisible=true holders=0 incomplete=0 note=the-scan-cannot-see-a-namespace-no-task-holds
```

The design lists that namespace as a refusal of its own,
apart from a blind read,
and names `listns` as the read that would reach it
(`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:1047-1048`).

Nor does the scan open the mount table of a task whose link it was refused,
which is the correction the read asked for under K2.
It counts that refusal,
gives it a line of its own,
and then reads the namespaces whose threads' links it could read,
and no others
(`package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:397-421`).
The loop that reads namespaces walks the listing's groups,
which hold the threads grouped by a link the scan could read.
The section "The defect this page states,
and the issue it filed" says what that costs,
and issue 6791 asks for the read that would give it.

### What a two-force removal needs, and what it ends

Nothing here finishes without the handler.
A removal's unmount and a cancellation's `mount` request both wait on the handler's answer,
and the handler is not installed on this machine,
so no removal finishes here yet,
which is the correction the read asked for under K4.
The cancellation's own files name its request:
the account's answer to a removal that a holder stopped is "one `mount` request"
(`package/git-policy/cli/src/native/worktree_clone_removal_cancel/the_self_cancelling_answer.rs:1-5`).

A reading of a mount table does decide whose process ends at two forces,
which is the correction the read asked for under K5.
The act ends the holders the scan names,
and the task a line names is the lowest-numbered task of that namespace this account may read,
which can be any task of the account and not the one using the clone,
as the removal's own opening line says under "What two forces end today".
What the kernel's refusal at the head destroy protects is the clone's snapshot history:
a holder the scan could not name keeps the head busy,
which is what the next heading is about.

### What the release does today

The specification states the rule in its own words
(`package/git-policy/cli/SPEC.md:10493-10497`),
and the code keeps the two answers apart.
`refuse_the_holders` refuses when the scan named a holder,
and otherwise returns the number of reads it could not finish
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion_holder_scan.rs:59-96`),
and the act is asked before that scan only when the count is two,
so a first scan that names no holder lets the removal go on
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_act_the_order_asks_for.rs:77-89`).

A person whose removal finishes under an incomplete scan reads this line,
which the report prints once for every read that was not finished:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_report.rs:200-205 -->
```text
        if self.holder_reads_unfinished > 0 {
            lines.push(format!(
                "  {} namespace read(s) of the fresh scans could not be completed; the destroy-anyway decision accepts that residual, and a scan that saw no holder never proves there is none.",
                self.holder_reads_unfinished
            ));
        }
```

### What a two-force removal leaves when the head destroy is refused

A refused head destroy has four outcomes and not one,
which is the thing the gate read of the third revision found overstated (F-g).

- Where the pool answers busy with none of the clone's own snapshots left,
  the removal cancels itself,
  and its answer is the report the person reads
  (`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion_head_present.rs:203-217`,
  and the function that asks at
  `package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_self_cancelling_step.rs:86-94`).
- Where no cancellation is wired,
  the same state stops the removal with the pool's word,
  the number of asks and the wait
  (`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop.rs:540-546`).
- Any other refusal stops it with the kernel's errno and the names the pool still answers
  (`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion_head_present.rs:233-236`,
  and the stop's own fields at
  `package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop.rs:517-526`).
- A cancellation that cannot be made stops it with what it left
  (`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_self_cancelling_step.rs:90-94`,
  and the stop's own fields at
  `package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop.rs:558-564`).

The cancellation's own lines are the report a person reads,
quoted here so that the adopted answer's cost is read and not described:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_removal_cancel/the_cancelled_removal.rs:214-239 -->
```text
    pub fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = Vec::with_capacity(6);
        lines.push(format!(
            "removal of `{slot}` cancelled itself: {clause}, so {loss} The clone is mounted at its slot.",
            slot = self.slot,
            clause = self.stop.clause(),
            loss = if self.stop.destroyed_nothing() { "nothing was destroyed and every snapshot survives." } else { "snapshots were destroyed and cannot be restored." }
        ));
        lines.push(format!(
            "The request that was blocked is the removal's `unmount`; the removal wrote a fresh `mount` request under nonce `{nonce}` and the handler answered it, observing mount {mount_id}. The clone's dataset is `{dataset}` (GUID `{guid}`).",
            nonce = self.nonce,
            mount_id = self.mount_id,
            dataset = self.dataset,
            guid = self.guid
        ));
        if !self.destroyed.is_empty() {
            let mut names: Vec<String> = Vec::with_capacity(self.destroyed.len());
            for name in &self.destroyed {
                names.push(format!("- `{name}`"));
            }
            lines.push(format!(
                "This removal destroyed {} snapshot(s), which no cancellation restores, and the destruction plan keeps them:\n{}",
                self.destroyed.len(),
                names.join("\n")
            ));
        }
```

### Adopted here, open to a veto

Adopted here,
open to a veto:
under two forces an incomplete scan is reported and does not refuse the removal,
and the removal destroys the clone's own snapshots and then asks the head destroy,
which is what the release does today.

A veto would make an incomplete read a refusal at the wrapper.
The refusal to build for it exists and is wired to nothing:
`ForcedRefusal::Blind` is "a read the preflight could not make,
or a scan that did not read every namespace it meant to"
(`package/git-policy/cli/src/native/worktree_clone_forced_removal/holder_preflight.rs:111-117`),
and `plan_the_forced_removal` is called by its own controls and by no production file
(`package/git-policy/cli/src/native/worktree_clone_forced_removal/holder_preflight.rs:445`,
with its only non-test mention the re-export at
`package/git-policy/cli/src/native/worktree_clone_forced_removal/mod.rs:473`).

A veto would also have to say which unread reads count,
because nothing decides that today,
which is the thing the gate read of the third revision found bundled (F-h).
The code's own words are "a scan that did not read every namespace it meant to",
the specification says a refused link "is a thread whose namespace is unknown"
(`package/git-policy/cli/SPEC.md:10553-10556`),
and issue 6791 says a table without a row must be reported as not clear rather than read as clear,
because a task chrooted away from the clone renders a table without it.
This page decides none of that.

Noted 2026-12-01T13:05:47-05:00:
the owner answered the half of this question that a two-force removal turns on,
in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"One answer of 2026-12-01: no unfinished read of the holder scan stops a two-force removal",
chosen as "No unfinished read stops it".
Which unread reads count is therefore decided for that case alone:
none of them counts,
of any kind,
at both placements,
and the removal ends the holders it saw,
goes on,
and prints how many reads were unfinished.
The adoption "Adopted here, open to a veto" records is that rule for that case,
and what stays open is what the answer did not cover:
a removal with fewer than two forces,
and a scan that named no holder.

### The strongest case against this adoption, weighed in the open

The gate read of the third revision kept one case against its own verdict,
and it is the strongest one:
the design's own question 7 named the state before the owner answered,
and the owner answered "Keep all three" the same day.

<!-- quote: doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:2198-2200 -->
> - a blind read,
>   an unendable holder and a task that outlives `SIGKILL` are states where the act
>   does not know what stands or could not finish what it started;

`git log -S"a blind read,"` names `61d8405240` as the commit that put that line in,
and the answer is of 2026-11-28,
so the line stood in the design when the owner answered.
What the record does not keep is the question's own text,
so whether that line was in front of him is not shown,
and this page says so rather than assuming either way.

If it was,
his yes is the kind the owner-answers record of 2026-11-28 marks,
whose own words are:
"Unapproved and non-final beyond what that text said"
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1116`),
and that record's own reading still says the answer covers the three guards and nothing more
(`:1214-1217`).
The owner's acceptance of the forced-removal design names a holder,
a thing already identified,
and not a scan that could not read a namespace
(`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:35-37`).
So this page adopts the reported answer and takes that case as the reason a veto matters,
not as a reason to ask:
adding the refusal would be the design's proposal,
and a proposal to add a refusal that no record grants is not in force.

### What a refusal at the wrapper would cost, derived and not run

The one measured difference this page knows between the adopted answer and the refusal
is what a refusal would hand an account,
and it is derived here from the scan's own note and not run.
The scan stops at a bound on the mount namespaces it reads,
and reaching the bound is one incomplete read
(`package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:80-87`).
The constant says an account can make more namespaces than that at will,
which the integration pass measured at 1,112 live namespaces from 1,100 processes.
Once root's scan reads every namespace on the machine,
any account could reach that bound,
and under a refusal that account could stop another account's two-force removal.
This is a derivation from the constant's note and from what a refusal would count,
and it has not been run.

## The order of a two-force removal is decided

The order was open when the third revision was written.
The record on it is
`doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first.md`,
which is unapproved and non-final,
on `main` at `3ca71bb7bc`,
and which files issue 6793.

What that record establishes is that the accepted design puts the read first,
that the build unmounts first,
and that the build departs from the design with no decision standing behind the departure.
Its own section "The reading that a decision amended it" narrows the headline:
the act's position after the plan was answered by the project ("Detach first"),
and only the preflight's place was not,
so the page states the narrowing rather than the headline alone.

The project decided the order at `2026-11-30T17:35:58-05:00`:

<!-- quote: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4166-4176 -->
> - Whether a two-force removal makes its refusals before the clone leaves its slot:
>   "Refuse first (Recommended)".
>   Before the removal asks for the unmount it makes the refusals it can make from reads,
>   and stops with the worktree still mounted,
>   no plan and no process ended.
>   Now those are the refusals the act already makes after the plan;
>   later,
>   when a read by the root handler exists,
>   the design's own.
>   The endings stay after the plan,
>   in the child.

The record answers a second question the same minute,
about a shell standing in the clone where the unmount refuses,
and its answer keeps the endings after the plan
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4181-4188`).
It says of the first answer that the refusals a read can make come before the unmount and the plan,
and that the endings stay after the plan,
in the child.

The two orders the record weighs are these,
and this page states them as the design and the source state them:
the design scans and runs its preflight before the first signal and the first unmount
(`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1708-1710`,
`:2132-2134`),
and the build unmounts,
writes the plan and reads the holders afterwards
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs:141-154`,
and the entry's own doc at
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_entry_unmount_and_plan.rs:118-120`).

This page says that once and builds no argument on it:
it rests nothing on which order a repair takes,
and it does not read the decision as changing anything it states.

## What is open, and under whose name

The order is decided,
and what the adopted answer leaves open is named beside the record that owns it:

### The rest

- Which install moment the design's step 19 takes,
  and whether the request grammar grows a third kind or the scan's answer arrives as the
  second root-owned file the forced design names as V1
  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:3042-3057`).
- What a system unit that restarts does when it takes the next clone,
  which the two-forces design leaves as one read after the last signal,
  reported and not acted on,
  with the veto open.
- Whether a line naming an ended holder may carry that task's command line or its account.
  This page prints neither and assumes the wrapper does not.
- How root's scan is triggered,
  which the boot unit's sweep,
  the ZED history event and an unshipped nudge do not provide for a scan,
  and which the ZED hook's own record constrains
  (`doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md`).

## What this page does not settle

- **What the task an ending is aimed at actually is.**
  The scan groups threads by namespace and names the first thread of the group that answers a table,
  so the task a holder's line names is a thread of the namespace and not the task using the clone
  (`package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:457-500`).
  The accepted design requires the pinned task's namespace to be read again and compared
  before a signal,
  and the built act reads no namespace through the pin
  (`package/git-policy/cli/src/native/worktree_clone_forced_removal/blocker_end.rs:401-425`),
  so this is a defect of the act and not something this page settles.
- **What a locked namespace costs a person.**
  Where a copy is in a namespace another user namespace owns,
  decision 3 ends every task of that namespace,
  which for a rootless container is the container
  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:446-463`).
  Whether a person reading a removal's sentence understands that is a question about the sentence.

## What was not verified, and why

- **Any live holder.**
  No clone stands on this machine,
  so no removal here could meet a container's or a service's holder.
- **The mount-table read against a copy of a clone.**
  Measured only as "this account may open another task's table" and
  "44 rows name one of this account's datasets at a mount number of its own",
  which is a shape and not a holder.
- **The handler's round trip.**
  The handler is not installed,
  and starting a service manager or a unit to test it is forbidden to a run,
  so the request-and-receipt path was read from source and not run.
- **Root's scan against another account's task.**
  Running it needs root,
  which no run may take here.
  The claim rests on the kernel's ptrace rule as the scan's specification states it,
  on the mode's own code,
  and on the committed guest reading of a scan without `CAP_SYS_PTRACE`,
  not on a run here.
- **The container example end to end.**
  Standing up a container of another account and a clone for it to hold is not possible here.
- **The guest readings the design cites**,
  such as `keep/arm-other-account.log`,
  are in a scratch folder that expires.
  This page repeats only what the design states they showed.
- **`hidepid=1` and `hidepid=2`.**
  The claim about a `/proc` that refuses or hides other accounts' entries is `proc(5)`'s,
  not a reading of this machine.
- **The AppArmor mediation of `ptrace` and `signal`.**
  The profile is read as a file.
  Which capability AppArmor mediates at a zedlet's calls was not checked.
- **`listmount(2)` and `statmount(2)`.**
  Not probed.
  If an unprivileged account can read another namespace's mount list through them,
  the mount-table read gains a cheaper shape and its semantics change with it.
- **The kernel-thread question.**
  The two records above leave it as "settled by the capability set alone",
  and no `Kthread: 1` thread holds this machine's clone,
  because no clone stands.
- **The question the owner answered on 2026-11-28.**
  The repository keeps no text of it,
  so whether the design's line about a blind read stood in front of him is not shown,
  and the section "The strongest case against this adoption,
  weighed in the open" says so.
- **The decision on the order.**
  It is read from the record and from the source,
  and no removal was run,
  because the handler is not installed and the crate was not built.
- **Any ZFS reading.**
  This round ran no `zfs` verb,
  because its brief forbids a command that opens `/dev/zfs`.

## What this page's writer chose, and the way not taken

- **Adopting the records' decisions with the veto open instead of asking about them.**
  Not taken:
  the question the second revision put first,
  about which reading of the guard stands,
  which the records already answer,
  and whose options leaned on a defect mended before it was written.
  A cost of the way taken:
  an adoption the owner would have refused now stands until the veto,
  which is why each one names what a veto changes.
- **Asking nothing once the records decide the point.**
  Not taken:
  putting the third revision's question anyway,
  which would ask the owner to choose between a decision he made and a design's proposal,
  and whose answer nothing waits on,
  because the refusal it would grant has nothing to hang on before the carrier is built.
  Also not taken:
  dropping the design's proposed refusal from the page,
  which would hide a real choice the veto can still take.
  A cost of the way taken:
  if the owner wanted that refusal,
  it stands unbuilt until he vetoes the adoption.
- **Filing the mount-table read as an issue rather than offering it as an option.**
  Not taken:
  the second revision's option A,
  which asked the owner to pick a read the wrapper can simply make,
  and which the account's own promise in `SPEC.md` already covers.
  The cost is that the read's shape is a designer's and a reviewer's to settle in the issue,
  not the owner's.
- **Not asking the second question.**
  Not taken:
  asking whether root reads another account's working directory and open files,
  which the design the owner accepted on 2026-11-23 specifies,
  and which the record cannot show was put as a privacy cost.
  The cost of the way taken is that a real privacy question rides on an acceptance the record does
  not show was about privacy,
  so the veto is the only door,
  and this page says so where the walk is adopted.
- **Stating the answer rather than ranking two answers.**
  Not taken:
  ranking the two,
  which would order them by a build state,
  because the refusal cannot be built before the carrier is.
  Also not taken:
  leaving that cost out,
  which is what the third revision did when it ranked on this machine's refusals alone.
  A cost of the way taken:
  the page adopts one answer without ranking it above the other,
  so a reader who wants the comparison has the records' own words and nothing else.
- **Naming the person's line as the namespace and the mount point and nothing else.**
  Not taken:
  promising a task number and an account name in the line,
  which the second revision's question promised and its own open list contradicted.
- **Leaving `doc/handover/questions-for-the-owner.md` untouched.**
  The gate read of the third revision puts what stays open about a refusal in that file,
  beside the carrier's design.
  Not taken here:
  writing that entry,
  because this round changes this page and its evidence files and nothing else.
  A cost of the way taken:
  a later round must carry it,
  and the section "What a two-force removal does with a namespace the scan could not read"
  says what the entry would hold.

## Answering the gate read of the second revision

The read is copied beside this page as `gate-read-of-the-2026-11-30-second-revision.md`.
Every word of the read is there and none of its words changed.
Its line breaks were set to this repository's rule,
which asks for one clause to a line.
The round added one note where the read's last section points at a scratch path that expires,
and that note says where the earlier read it names is kept now.
It is a Claude Sonnet pass,
the same vendor as this page's writer and as the earlier read,
so it is a second pass and not an independent review.
Its line numbers are its own,
and every line number in an answer below is this branch's `main` at the third revision,
re-taken once more by the fourth.
What each answer says the page does now is what the third revision did.
Where the fourth revision changed the page again,
the answer to the gate read of the third revision says so.
The earlier read of the first revision is copied beside this page,
as `gate-read-of-2026-11-30-a-second-pass-read.md`.
Its findings were answered by the second revision.
Where a finding below supersedes one of them the answer says so.

### B1: the defect the options leaned on was mended on `main`

**Held**,
and it is the finding that decides the shape of this revision.
The source:
`package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:106-122`,
which gives a refused link its own bound,
and `:385-414`,
which counts every refused link and lists the first up to that bound,
and `package/git-policy/cli/SPEC.md:10553-10556` and `:10584-10585`,
and the controls at `holder_scan_tests.rs:695`,
`:722` and `:774`,
and the commits `0cf1066a06`,
`52a87b823a` and the merge `967ac03535`.
Its two further points hold too:
`plan_the_forced_removal` is the unwired refusal this question is about,
and the specification's wrong-order sentence is gone from `SPEC.md`.
What the page does now:
the defect section is deleted,
and the section on what the scan names today states the mended behaviour,
and the counts taken again.
The two claims about the mending branch's own ref are dropped,
because this round may not read the reflog.

### B2: the project's earlier answers decide most of the first question

**Held.**
The source:
`doc/planning/cli-git-zfs-worktree-design-proposal.md:2868-2873`,
which is the "Destroy anyway" answer,
and `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:47-59`,
which says a holder the scan sees stops the destruction,
and `:198-206`,
which is "mount again and report",
and `:190-194`,
which is the authority's duration.
The holder-scan record's rejected option named the kernel's own "dataset is busy",
and that option is about telling a person of a holder the scan found,
and it says nothing about a holder no scan can show
(`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md:53-59`),
which the second revision conflated.
What the page does now:
each of the four is adopted with its words quoted,
"what the project refused on 2026-11-23" is gone,
and the recorded end state,
which is the cancellation that puts the clone back and lists what was destroyed,
is stated where destroying anyway is described.

### B3: options A and B are complements, and A is what the records already promise

**Held.**
The source:
`package/git-policy/cli/SPEC.md:10666-10669`,
which promises "a scan that names every holder it can read",
and the holder-scan record's own answer,
and the read already built for landed worktrees
(`package/git-policy/cli/src/native/worktree/worktree_process_mount_namespace.rs`,
measured under "The cost" in
`package/git-policy/cli/doc/what-proc-answers-about-a-process-that-hides-its-working-folder-2026-11-30.md`).
What the page does now:
the mount-table read is a defect with issue 6791 and not an option,
and the question asks only what a removal does with what stays unread.
So "the read and then the refusal for the remainder" is reachable by answering the one question,
and the option set is one decision and not two.

### B4: option A stated a stop point that is neither the built one nor the design's

**Held.**
The source:
the build unmounts,
writes the plan and only then reads holders and asks the act
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs:141-154`
and `:185-191`),
the entry's doc says the plan is written only once the unmount is proved
(`removal_entry_unmount_and_plan.rs:118-120`),
and the design puts the scan and the preflight before the first unmount
(`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1708-1710`,
`:2132-2134`).
The two-force act hands a named holder to the ending
(`removal_act_the_order_asks_for.rs:69-130`),
which the second revision's option denied.
What the page does now:
the stop points are the built ones,
the design's order is stated as the design's,
whether the build departs from it is answered by the round the 2026-11-29 record names,
and no argument on either answer is built.

### B5: the question's attribution quoted words the owner's record does not carry

**Held.**
The source:
the record's option text is the one quoted under the heading on a holder the scan sees,
and the words "still refuse what they cannot prove" are the design's own,
about a different list
(`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:1069-1071`).
What the page does now:
the record is quoted,
the design's gloss is quoted as the design's,
and the page says the record does not show whether the gloss was in front of the owner.

### B6: the disagreement omitted records that bear on it

**Held.**
The source:
the accepted design's blind-spot passage
(`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1493-1499`),
the step-17 acceptance's wording
(`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:30-44`),
the holder-scan record's answer on an unreadable namespace
(`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md:107-110`),
and the four decisions B2 names.
What the page does now:
each reading is on the page with its record,
the project's words are separated from the design's,
and the collision is stated as a collision between two of the project's own answers,
which is what the one question asks about.

### B7: "the owner has never been asked" is contradicted by the design the owner accepted

**Held.**
The source:
`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1463-1474`,
where a holder is one of two things and the second is the handler's own walk,
and `:1268-1274`,
where the matcher is new code,
and `doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:28-44`,
which is the acceptance record.
What the page does now:
the second question is not asked,
the walk is adopted with the veto open,
and the page says plainly what the record does not show:
the owner was not told the privacy cost in those words,
and that is where a veto comes from.
The page adds that "mount tables only" is not the cheap option,
which the second revision's question implied,
because the same ptrace-grade access is needed for both.

### B8: the headline benefit cannot happen under the built order, and "no record has decided" is false

**Held.**
The source:
the design's order,
at `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1708-1710`,
`:2132-2134` and `:1493-1499`,
the build's order at `removal_completion.rs:141-154`,
and the built sentence that names no holder of this account's own namespace
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs:301-305`):

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs:301-305 -->
```text
            RemovalStop::UnmountFailed {
                step,
                said,
            } => format!(
                "the unmount step `{step}` did not prove the clone absent ({said}), so the removal stops before it records a destruction plan and before the forced act is asked. Nothing was destroyed, every snapshot and bookmark stands, and the clone either stays where the step left it or stands at its slot again. Ways forward: find what holds the clone, release it, and run the removal again. The commonest holder is a process of this command's own mount namespace whose working directory or open file is inside the clone, such as a shell standing in the slot: no read of this release names one, and no force count ends one, so leaving that folder or ending that job is what frees this unmount. Two forces end the holders a fresh all-namespace scan names in another mount namespace, and that act runs only after this step has proved the clone unmounted, so no force count reaches the holder that stopped this unmount."
```

What the page does now:
the order is stated as two facts,
and the round that answered it and the issue it filed are named,
and the page no longer promises that a working-directory or open-file holder is named,
before the clone is destroyed.

### B9: the "needs installed or allowed" lines misstated what separates the options

**Held.**
The source:
`proc_pid_cwd(5)` and `proc_pid_fd(5)`,
which both name PTRACE_MODE_READ_FSCREDS,
and `package/git-policy/cli/SPEC.md:10508-10516` for `ns/mnt`,
and `/etc/apparmor.d/zed` as installed,
which grants `capability sys_admin`,
`@{PROC}/@{pids}/mounts r` and `owner @{PROC}/@{pids}/fd/ r`,
and no `ptrace` or `signal` rule.
What the page does now:
the capability facts are stated once where the walk is adopted,
the `kill` need is put under the ending stage under every shape,
the profile's real lines are quoted,
and the page says the AppArmor mediation of `ptrace` and `signal` was not checked.

### F1: "what is built ends no process under any count" is false

**Held.**
The source:
`removal_completion.rs:185-191`,
where the act is asked when the count is two,
`package/git-policy/cli/src/native/worktree_copying/worktree_removal_said_before_it_runs.rs:139`,
and `package/git-policy/cli/src/native/worktree_clone_forced_removal/blocker_end.rs:1-6`,
which is `SIGTERM`,
a wait and `SIGKILL`.
What the page does now:
"What two forces end today" states what is ended,
what is unbuilt is the named channel and not the ending,
and the second revision's sentence is retracted where it stood.

### F2: the page contradicted itself on a root command

**Held**,
and the earlier read's Finding 11 was made wrongly because of it.
The source:
`package/git-policy/cli/src/native/worktree_clone_mount/clone_slot_walk_refusals.rs:203`
and `package/git-policy/cli/src/native/health/doctor_zfs_route/identity_checks.rs:166`,
which print the words `as root with the replacement's device and inode`
and `nothing on this machine starts those words today`.
What the page does now:
no option prints a root command,
no root command is promised,
and the only place a root sentence appears is the repository's own form,
cited where the unbuilt install bears.
This page prints no command of its own.

### F3: the recorded cancellation is missing from the option it came from

**Held.**
The source:
the authority record's "mount again and report"
(`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:198-206`),
and the built cancellation
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_self_cancelling_step.rs:75-95`,
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion_head_present.rs:203-217`).
What the page does now:
the cancellation is stated where the adopted answer is described,
with its own printed lines quoted,
and the outcome a removal with no answer wired takes is stated there too,
as one of the four.

### F4: a person who has not read the page cannot answer either question

**Held** against the second revision.
The source is its own question text.
That text used "this page",
"decisions 1 to 4",
"step 17's carrier",
"the head destroy",
"identity link" and a heading of the page itself as pointers.
What the page does now:
the page puts no question,
and the section that replaced it defines a mount namespace,
the scan,
two forces and an incomplete read where it first uses them.

### F5: option order did not follow the ranking

**Held** against the second revision.
What the page does now:
the fourth revision puts no question at all,
so no option order can be ranked wrong.
The third revision had them in ranked order,
A recommended and first,
and B second.

### F6: option A's own-namespace caveat conflated a copy with a reference

**Held.**
The source:
the scan reports a copy of the clone in the reader's own namespace as its own mounts,
and names no process there
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/fresh_holder_scan.rs:122-140`,
`package/git-policy/cli/SPEC.md:10613-10617`),
and what answers busy at the unmount is a process holding the slot's mount,
through a working directory or an open file,
which is a reference.
What the page does now:
"copy" is used only for a mount of the clone,
and "reference" for a working directory,
an open file or a mapping,
and the fourth revision keeps that distinction
where it states what the scan can and cannot see.

### F7: option B as written was the page's narrowing, not the design's wording

**Held.**
The source:
`package/git-policy/cli/doc/release-pass-findings-2026-11-27.md:4566-4570`,
which ends with "a `Kthread: 1` line therefore settles nothing about who holds a clone",
and `package/git-policy/cli/SPEC.md:10586-10595`,
which says which of those threads a scan's rights reach is settled by the capability set alone,
and not by the kind of task.
What the page does now:
the second revision's claim about kernel threads is replaced by the records' reading,
the narrowing to a user-space task is dropped,
and the measurement that this kernel showed no `iou-*` task at `15:38:48` is stated as a
measurement and not as a refutation of the record.

### F8: the counts and moments in the question

**Held.**
The source:
the earlier output file's four passes,
which give 44,
44,
49 and 43 for another account and 5 for this account at every pass.
What the page does now:
every count carries its moment and the program that took it,
and the stable figure of another account's tasks is 43 in each of the four passes,
with the 46 to 50 the third revision printed named as tasks that ended before their table was read,
at `15:38:19` to `15:38:26`.

### F9: option B listed a cost under "Gives up"

**Held.**
The source:
`package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:29-35`,
which is the 95.5 to 137.7 ms,
and `package/git-policy/cli/src/native/process/process_use.rs:9-11`,
which says only processes of the scanning account are reported as unreadable.
What the page does now:
that measurement is cited only here,
because the option that carried it is gone,
and the page says it is not a measurement of root's walk over another account's descriptors,
because those were not read in it.

### F10: the ranking left out the question's own criterion

**Held** against the second revision.
What the page does now:
there is no ranking any more,
and what a refusal would cost stands beside the adopted answer
as a derivation marked derived and not run,
because the build's work is a cost to state and not a reason to rank an answer lower.

### F11: the measurement the second question cited has no committed source

**Held.**
The source is the earlier output file,
whose only `cwd` and `ns/user` reads are of this account's own five refused tasks.
What the page does now:
`measure-another-accounts-references.py` is beside the page,
with two passes in the new output file,
and the sentence rests on 728 of 728 tasks refusing `cwd`,
`root`,
`fd` and `ns/user` with `EACCES`,
at `2026-11-30T15:38:41-05:00` and `15:38:42-05:00`.

### F12: the claim that every record is cited "at the point where it bears" was not true

**Held** against the second revision,
and partly not held against this page's subject.
What the page does now:
the blanket claim is gone.
Two of the four records are cited in the body:
the ZED hook record under "The rest",
and the polkit planning record under the section that adopted root's walk.
The other two are named here with their paths and are cited nowhere in the body,
because the page rests nothing on them:
the never-end set is in `doc/planning/cli-git-zfs-worktree-design-proposal.md:1808-1816`,
and the one-program design is `doc/planning/cli-git-zfs-root-modes-in-the-one-wrapper-executable-design.md`.
This page does not claim that every record bears on it.
A record that decides something else stays out,
and the delegation record is the case where the second revision cited a record,
which decides something else,
which is answered under F14.

### F13: option A was Recommended while its delivery claim was unobserved

**Held.**
The source is the second revision's own line,
"Not exercised against a real holder",
at `2e37d4bf2e`,
in the option headed "Reading each task's own mount table".
What the page does now:
the mount-table read is not ranked at all,
because it is a defect with an issue and not a choice;
the page says its first positive has not been seen and lists what a guest run must show;
and the one recommendation the page makes is for a policy answer,
whose effect is not a claim about a read's delivery.

### F14: a wrong citation and an unsupported one

**Held** on both counts.
The source:
V1 is at `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:3042-3048`,
and V2 at `:3051-3057`,
and `doc/decision/cli-git-zfs-delegation-forbids-allow.md` decides only what the route's account
may hold on the checkout and its descendants.
What the page does now:
V1 and V2 are cited at their own lines,
and the forged-row answer rests on the act's pin and the request's nonce,
with the delegation record named as deciding something else.

### F15: "mount numbers are per namespace" was contradicted by the man page and a probe

**Held.**
The source:
`proc_pid_mountinfo(5)`,
which calls a mount's number "a unique ID for the mount (may be reused after umount(2))",
and the package record's reading of it
(`package/git-policy/cli/doc/what-proc-answers-about-a-process-that-hides-its-working-folder-2026-11-30.md:124-127`),
and this round's measurement:
6 readable namespaces,
15 pairs compared and 0 sharing a number.
What the page does now:
a mount number is stated as unique among the mounts standing at one moment,
so a row is compared with this account's own table's numbers,
and two other tables may be compared with each other exactly.

### F16: line citations had moved

**Held.**
The source is the four line ranges the read re-took,
and every citation on the second revision that had drifted.
What the page does now:
every quotation is a `quote` or `quote-block` marker,
and `check-the-quotations.py` beside this page checks each one against its file.
What that program covers is the marked quotations and nothing else,
so the claim that every line number is checked is dropped,
and the fourth revision opened every unmarked citation too,
which is the correction of the gate read of the third revision's F-i.

### M1: the adjacent-pair reason was badly worded

**Held** against the second revision.
What the page does now:
the one adjacent pair's reason says what each answer does where no holder stands,
and what B gives up there,
in one sentence without the contradiction.

### M2: evidence files the page names were inside the one text file

**Held** against the second revision.
What the page does now:
the programs are `.py` files beside the outputs,
each named where its count is used,
and the page says which output file holds which passes.

### M3: the question promised the wrapper names the account

**Held** against the second revision,
whose question promised the account and whose open list assumed it is not printed.
What the page does now:
the question promises the namespace and the mount point,
which is what the built writer prints,
and the section "What this page does not settle" keeps the account name and the command line open.

### M4: ordinal pointers

**Held** against the second revision,
which wrote "the second option of the first question" and "the third option",
both at `2e37d4bf2e`.
What the page does now:
every reference names the heading or the answer,
or the words a question asked,
and no option is pointed at by its position.

### M5: a cost the question could cite

**Held** against the second revision.
What the page does now:
the 0.33 ms per pair of tables is cited where the mount-table read is described,
from the package record that measured it.

## Answering the gate read of the third revision

The read is copied beside this page as `gate-read-of-the-2026-11-30-third-revision.md`.
Every word of the read is there,
and the only change is the language label its fenced blocks carry,
which this repository's linter requires.
Its line breaks were set to this repository's rule,
which asks for one clause to a line.
It is a Claude Sonnet pass,
the same vendor as this page's writer and as both earlier reads,
so it is a second pass and not an independent review,
and it says so itself.
Its line numbers are the third revision's page lines and are not used here:
every citation this answer gives was opened at this branch's `main` by the fourth revision,
and where a line had drifted it was re-taken.
Its verdict was "TAKE THE DEFAULT",
and this revision takes it.
Its strongest case against that verdict,
the design's own question 7,
is weighed in the open under "The strongest case against this adoption,
weighed in the open".

Its pasteable replacements,
`R1` to `R11`,
repair a question this page no longer puts.
The facts they carry are used where this page needed them,
and no replacement is applied as written.

### K1: the premise, two project decisions in collision, is not shown

**Held.**
The source,
each opened at this branch's `main`:
the chosen option's text
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1123-1128`),
the three it names (`:1131-1138`),
the record's own reading of the answer (`:1214-1217`),
the sentence the page had cited (`:1793-1796`),
the owner's free words on force (`:286`,
`:306-307` and `:334`),
the list of what "everything" was offered as (`:309-332`),
the accepted forced design's three answers
(`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1594-1603`
and `:2996-2999`),
the acceptance's own words
(`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:35-37`),
and the project's record of this round
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4192-4198`).
What the page now says:
the section "What a two-force removal does with a namespace the scan could not read"
quotes each of them and states the answer as adopted,
and the adoption under "When the namespace exclusion cannot be shown,
the removal destroys anyway" no longer says that a later record says something else.

### K2: "It can open their mount tables and does" is false

**Held.**
The source:
`package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:397-421`,
where a refused link is counted and given a line of its own and the loop that reads namespaces
walks only the groups whose threads' links the scan could read,
and the page's own section "The defect this page states,
and the issue it filed",
which already said the scan reads no table through such a thread.
What the page now says:
"What an incomplete scan is,
and what it is not" states it from the source,
and no sentence of the page says the scan opens a table through a refused link.

### K3: option B named "a namespace no task holds" as an incomplete read

**Held.**
The source:
`package/git-policy/cli/src/native/clone_holder_scan/incomplete_reads.rs:24-28`,
the committed guest line at `package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md:216`,
and the design's own seventh refusal at
`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:1047-1048`.
What the page now says:
"What an incomplete scan is,
and what it is not" names the causes the code keeps,
says a taskless namespace is not one of them,
and quotes the guest line.

### K4: option A's "Needs installed or allowed: nothing" was false

**Held.**
The source:
the page's own front matter,
which measures the handler and the four other install paths absent,
re-taken at `2026-11-30T17:48:42-05:00` with all five absent;
the removal's own wait on the handler
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/unmount_request.rs:17`,
which names the wait,
`wait_for_answer`,
at `package/git-policy/cli/src/native/worktree_clone_mount_protocol/mount_request_wait.rs:367`);
and the cancellation's `mount` request
(`package/git-policy/cli/src/native/worktree_clone_removal_cancel/the_self_cancelling_answer.rs:1-5`).
What the page now says:
there is no option any more,
and "What a two-force removal needs,
and what it ends" states that nothing here finishes without it,
so no removal finishes on this machine yet.

### K5: A's "no reading of a table can end another person's process" was false

**Held**,
twice over as the read put it.
The source:
the removal's own opening line
(`package/git-policy/cli/src/native/worktree_copying/worktree_removal_said_before_it_runs.rs:139`),
which the page quotes under "What two forces end today";
the act's place before every destroy
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion.rs:185-191`,
and the head destroy after it at
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion_head_present.rs:203-236`).
What the page now says:
"What a two-force removal needs,
and what it ends" states that a reading does decide whose process ends,
and that what the kernel's refusal at the head protects is the clone's snapshot history.

### K6: the option set bundled the interim with the finished state

**Held.**
The source:
the design proposal's requirement of a fresh root all-namespace verification before the first snapshot delete
(`doc/planning/cli-git-zfs-worktree-design-proposal.md:2030-2031`)
and its rule that the scan acts on what root can observe (`:1719`);
the carrier the design plans,
V1,
at `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:3042-3049`;
the one committed guest reading of a root scan,
whose baseline answers no unread read
(`package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md:51`
and `:202`),
and whose `unreadable-link incomplete=235` arm is the same scan without the capability (`:224-225`);
and the namespace bound's own note,
at `package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:80-87`.
What the page now says:
the option set is gone.
The adopted answer is stated once,
and what a refusal would cost is stated as a derivation from the bound's own note,
marked as derived and not run.

### F-a: the copy was not the question section

**Held** as the read puts it:
the copy differs from the section in its first lines,
in the preamble it drops,
in the third person it turns the options into,
and in the paragraph and empty heading it adds.
Where the copy's wrong pointer matters,
the read is right twice:
the question is not put in this revision,
so no copy is kept,
and the `SPEC.md` lines it cited say that how root's finding reaches the wrapper is step 17's and unbuilt
(`package/git-policy/cli/SPEC.md:10666-10669`),
which is not "a second root-owned file".
That file is V1 in the forced design,
adopted with the veto open at
`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:3042-3049`.
What the page now says:
the section names the carrier that way and does not cite the `SPEC.md` lines for it.

### F-b: terms a person who has not read the page cannot resolve

**Held** against the third revision,
and moot for the copy,
which is not kept.
What the page now says:
the section that replaces the question opens with the words it uses,
a mount namespace,
the scan,
two forces and an incomplete read,
and every other thing it names is a file,
a heading,
or a term the page defines where it first uses it.

### F-c: the options' visible results were not quoted

**Held.**
The source is the two sentences that exist:
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_report.rs:200-205`
and `package/git-policy/cli/src/native/worktree_clone_removal_cancel/the_cancelled_removal.rs:214-239`.
What the page now says:
both are quoted in full,
and the page says of the refusal the design proposes that no sentence of this release prints it,
because `plan_the_forced_removal` is called by nothing.

### F-d: the ranking left out the owner's own words

**Held.**
The source is the same record's words the ranking left out,
the owner's own
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:286`,
`:306-307` and `:334`) and the chosen option's text (`:1123-1128`).
What the page now says:
the owner's words stand at the top of the page,
the chosen option's text stands in the adopted section,
and the page says what the record lists "everything" as covering,
so that the reading of the words is the record's and not the page's.

### F-e: issue 6793, and what is left when a removal stops

**Held** on both counts.
The source:
the record's own narrowing at
`doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first.md:376-409`,
which the page's two-line summary had left out;
the cancellation's four outcomes,
which the page's old A stated as one;
and the decision that came after the read,
at `2026-11-30T17:35:58-05:00`.
What the page now says:
"The order of a two-force removal is decided" states the narrowing,
the two orders and the decision,
and builds no argument on it;
and "What a two-force removal leaves when the head destroy is refused" states the four outcomes.

### F-f: counts and units in option B

**Held.**
The source is the round's own output file,
`doc/planning/cli-git-zfs-two-forces-and-the-holders-an-account-cannot-see-evidence/measure-what-the-account-can-read-2026-11-30-15-38.txt`:
in the four passes the detail lines hold 48,
46,
50 and 47 user-space tasks of another account,
of which 5,
3,
7 and 4 answered `No such file or directory` for their mount table,
and 43 answered a table in every pass.
What the page now says:
"What the counts mean,
and what they do not" gives the stable 43 and says which tasks ended first.

### F-g: "the one thing that can happen to a person" was too strong

**Held.**
The source:
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_completion_head_present.rs:203-236`,
`removal_stop.rs:517-526`,
`:540-546` and `:558-564`,
and `removal_self_cancelling_step.rs:86-94`.
What the page now says:
four outcomes,
named one by one with their places.

### F-h: option B's reading of "did not read every namespace" was the page's

**Held.**
The source:
`package/git-policy/cli/src/native/worktree_clone_forced_removal/holder_preflight.rs:111-117`,
which is the refusal's own wording,
and `package/git-policy/cli/SPEC.md:10553-10556` with issue 6791's body,
which are the reads that say which causes a refused link leaves open.
What the page now says:
the two are separated:
the adopted answer is stated and the refusal it would replace is quoted,
with the sentence that which unread reads count is decided nowhere.

### F-i: unmarked citations were wrong, and the page overstated its checker

**Held.**
The source is each place the read opened:
the authority record's status sentence,
which is at `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:5` and not at `:3-4`;
the record's sentence on decision 1,
which is at `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1100-1105`
and not at `:1108-1110`;
the labels "End it too" and "Detach first",
whose sections are at `:1077-1096` and `:1054-1076`
and which the page had in the other order;
and the third status,
which is `:1219-1227` for the three decisions that were not asked,
and not `:844-853` and `:1251-1280`,
which are a typed memory number and a cleanup service.
What the page now says:
all of them are re-taken,
the statuses are assigned as the record counts them (`:1050-1052`),
and the claim that the checker covers every line number is replaced by what it covers.

### F-j: two records the answer said were cited where they bear are not cited

**Held.**
The source is the page's own text:
the ZED hook record and the polkit planning record are cited in the body,
and the never-end set and the one-program design are named only in the answer.
What the page now says:
the answer to F12 names both with their paths and says the page rests nothing on them.

### M-a: the ending stage contradicted the one-force sentence

**Held.**
The source is the page's own two sentences:
"At one force or at none nothing is ended" and the claim that `SIGTERM` and `SIGKILL` are the ending
stage's under every force count.
What the page now says:
the sentence reads "wherever the count ends anything".

### M-b: issue 6791 still calls a mount number per namespace

**Held.**
The source is the issue's body,
which still reads "Deduplication across two tasks of one namespace has to be by mount number,
which is per namespace",
against `proc_pid_mountinfo(5)` and the package record the page quotes.
What the page now does:
it keeps its correction,
and it posts no comment on the issue,
because this round changes the page and its evidence files and nothing else.
The cost is that a reader of the issue still meets the clause.

### M-c: the answer to F9 claimed a measurement stood where it does not

**Held.**
The source is the page:
the 95.5 to 137.7 ms of
`package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:29-36` is in that answer and nowhere
in the body,
because the option that carried it is gone.
What the page now says:
the answer says so.

### M-d: a question was pointed at by its number

**Held.**
The source is the page's own sentence.
What the page now says:
the question is named by what it asked.

### M-e: A's text did not tell a person what they would read

**Held.**
The source is `removal_report.rs:200-205`,
which prints the sentence that says the destroy-anyway decision accepts the residual.
What the page now says:
the sentence is quoted where the answer is described.

### Where this revision disagrees with the read

Two places,
and both are stated where they bear.

- The read's remedy for the copy is a corrected question to paste.
  This revision puts no question and keeps no copy,
  which the read's own verdict allows:
  its verdict is "TAKE THE DEFAULT",
  and the replacement text is offered only "if the coordinator asks anyway".
- The read puts what stays open about a refusal into `doc/handover/questions-for-the-owner.md`,
  beside the carrier's design.
  This round does not write there,
  because its brief confines it to the page and its evidence files.
  The cost is named under "What this page's writer chose,
  and the way not taken".

Nothing else in the read is put aside:
every other finding is held above,
and the corrections and the citation fixes are made where the page needed them.
## What this page ran, and what it did not

All of these were reads:

- four passes over `/proc` reading each task's identity link,
  its `Kthread:` line and its owner,
  and for refused user-space tasks their mount table
  (`measure-what-the-account-can-read.py`);
- two passes reading thread links (`measure-thread-links.py`);
- two passes reading every task's mount table and comparing its mount numbers with this account's
  own table's (`measure-mount-table-candidate.py`);
- two passes reading another account's `cwd`,
  `root`,
  descriptor table and `ns/user` (`measure-another-accounts-references.py`);
- one pass comparing the mount numbers of every readable namespace with each other
  (`measure-mount-ids-across-namespaces.py`);
- one pass reading this account's own refused tasks' program words,
  `ns/user` links,
  the ownership of their `ns` folder and their `CapEff`
  (`measure-own-refused-tasks.py`);
- `findmnt --output OPTIONS --target /proc`;
- `uname --kernel-release`,
  which answered `7.3.6-3-cachyos`;
- `id --user`,
  which answered `1000`;
- `cat /proc/sys/kernel/yama/ptrace_scope`,
  which answered `1`;
- `test -e` for the handler's five install paths at `2026-11-30T17:48:42-05:00`,
  which answered all five absent;
- `grep` of `/etc/apparmor.d/zed` for its rules,
  and `test -e` for `/etc/apparmor.d/local/zed`;
- the quotation checker beside this page over every quotation in it;
- `gh issue list --search` before filing issue 6791;
- a read-only program that printed the text at each path-and-line citation on the page,
  so that every citation could be checked against the file it names;
- `git show 2eda433bb4^:doc/handover/questions-for-the-owner.md`,
  for the entry the adopted answer quotes;
- `gh issue view 6791 --json title,state,createdAt,body`,
  for the issue's own body;
- the repository's linter over the page and over the copied read,
  which reported no finding on either;
- `pandoc --from=gfm --to=html5` over the page and the copied read,
  which rendered both.

After this revision's edits the checker's last line reads,
`quotations checked: 22, mismatched: 0`.

Did not run:

- any signal to any process,
  any `zfs` or `zpool` verb,
  any mount or unmount,
  any `sudo`,
  any `pkcheck` or `pkexec`,
  any call on the system bus,
  and any `systemctl` or `systemd-run` of a unit;
- any wrapper command,
  any root mode,
  any test or build of this package,
  any container and any guest;
- `git reflog`;
- any editor.
