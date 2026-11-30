# Two forces and the holders the account cannot see: another account's and a system unit's

Status:
a proposal page written by an agent,
**unapproved and non-final**.
It changes no code and answers no question itself;
the owner declares it complete and settles the two questions at its end.
Every quotation below is marked by a comment that names its file and its line numbers,
and a script compared each of them with its file before this page was committed.

What it rests on,
and how each part is marked:
the owner's answers of 2026-11-27 to 2026-11-28 and the design they bind,
read whole in this worktree;
the forced removal's authority record of 2026-11-22,
the holder scan's record of 2026-11-23,
and the root modes' records and design;
a second-pass read of release `0.6.1-alpha.58`
(a reviewer on Claude Sonnet,
same vendor as this page's writer,
so a second pass and not an independent review,
unapproved and not final),
whose Finding 7 is the one this page answers;
and a reading of this machine taken on 2026-11-30,
at the times the counts below name,
with no signal sent,
no ZFS or `zpool` verb that changes anything,
no mount,
no `sudo`,
no unit started or stopped,
and no privilege used.
Nothing here is exercised against a real clone,
a real container or a real system service:
no worktree clone stands on this machine (see "What is built,
and what is installed").

## What the question is

The owner decided that "--force overrides anything and delete and destroy no matter what.",
and that "Two force does everything.".
The design those answers bind lists ten decisions;
the first two are a holder that is another account's task
and a holder that is a system unit's task,
and both are answered the same way:
the root handler ends them,
`SIGTERM`,
a wait,
`SIGKILL`.

The second-pass read of `0.6.1-alpha.58` found those two decisions undelivered,
and this page adds the reading that shows why:
the scan the removal makes runs in the person's own process,
and "the kernel shows `ns/mnt` only to a caller that may ptrace the thread",
so every task of another account and every task of a system unit is a link this account cannot read.
The scan reports each such link and never names it as a holder,
so no holder of those two kinds is ever named,
nor ended,
nor refused.

## What is decided

### Force's reach, in the owner's words

The record of 2026-11-28 is `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`.
Its answer to the reach of force is two sentences:

<!-- quote: doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:243-244 -->
> > Two force does everything.
> > One force - you pick.

and its answer at a person's lock is one:

<!-- quote: doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:223-223 -->
> > --force overrides anything and delete and destroy no matter what.

The design is `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
which reads those answers as ten decisions.
The two this page is about:

<!-- quote: doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:77-88 -->
> 1. **Another account's task that holds the clone.**
>    Taken from the record as stated in a question:
>    ended through the installed root handler,
>    `SIGTERM`,
>    a wait and `SIGKILL`,
>    because a person's own process cannot signal it.
> 2. **A task of a unit the caller cannot signal.**
>    Answered,
>    "End it too":
>    the root handler ends that process the way it ends another account's,
>    so this design's refusal for a task of a system unit is withdrawn,
>    and that it can take down a machine-wide service is what the answer gives up.

### Another account's task

The record gives it to the root handler,
which is the route the forced removal's authority record chose on 2026-11-22
(`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
"By what channel a holder of another account is ended"):

<!-- quote: doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:34-37 -->
> the wrapper writes a request that the installed root handler reads,
> and root ends the holders,
> through the property and receipt protocol the route already installs.
> No second privileged channel is added.

and the record names what that channel costs:

<!-- quote: doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:40-43 -->
> a property the account can write makes root end processes,
> so the handler's own checks of who asked,
> which holders,
> and who is spared carry the weight.

The design adds why the mechanism is root's and not the person's:

<!-- quote: doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:153-158 -->
> - decisions 1 and 2 rest on a reading of this round:
>   an unprivileged caller's
>   pin to another account's task answers `EPERM`,
>   so the mechanism is the handler's and not the person's,
>   and on the accepted channel record of 2026-11-22,
>   which gives those tasks to the root handler;

Its table of holder classes puts the same ending in its two-forces row:

<!-- quote: doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:479-484 -->
> - **Two forces**:
>   decision 1,
>   the same mechanism.
>   Measured this round:
>   an unprivileged caller's pin to that task answers `EPERM`,
>   and the handler's privilege ends it (`keep/arm-other-account.log`).

The measurement behind that sentence is a guest's,
not this machine's,
and the arm that made it ran as root in that guest:
see "What was not verified" at this page's end.

### A task of a system unit

The record's second section withdraws the design's one exception,
and names its cost:

<!-- quote: doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:781-782 -->
> The design's second decision made one exception among holders:
> a process of a system unit refuses by name.

<!-- quote: doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:787-789 -->
> > the root handler ends the system unit's process the way it ends another account's (SIGTERM,
> > 2 seconds,
> > SIGKILL).

<!-- quote: doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:793-795 -->
> > Gives up:
> > a typed flag in one checkout can take down a machine-wide service,
> > and the act cannot see what depends on it.

The design's own consequence is that no read tells a system unit's task from any other:

<!-- quote: doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:536-544 -->
> - **Two forces**:
>   decision 2,
>   decision 1's mechanism with no exception read:
>   `SIGTERM`,
>   the wait,
>   `SIGKILL` through a pin,
>   and no control-group read tells a system unit from any other,
>   because the answer withdrew the `system.slice` read the design's recommended option
>   would have added.

### The person's own manager, the first process, and what stands above the unit

Those three are spared by every force count,
which is the design's own rule beside the two decisions:

<!-- quote: doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:630-631 -->
> - the manager,
>   pid 1 and anything above the requester's own unit are never ended by any count.

The first process is the one place the owner's premise meets its limit,
and the design's pick there is a refusal by name,
with the reason no other route exists:

<!-- quote: doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:2741-2749 -->
> "End it too" says nothing of pid 1.
> This design's own rule keeps it:
> the manager,
> pid 1 and anything above the requester's own unit are never ended by any count.
> What the answer changed about it is nothing:
> pid 1's control group is `/init.scope`,
> so the `system.slice` read the withdrawn option would have added never covered it either,
> and no way exists to take a mount reference or a descriptor out of another process from outside,
> so nothing but ending the process frees a copy pid 1 holds.

A holder of the person's own user manager is decision 4's:
stopped through that manager first,
its tasks ended only where the stop fails or the service comes back.
Nothing on this page changes that route.

### What the wrapper may do with privilege

The privilege on this route is one executable's own modes,
by the owner's answer of 2026-11-23
(`doc/decision/cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md`):

<!-- quote: doc/decision/cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md:63-68 -->
> - The release holds one executable.
>   The root modes (`boot-reconcile`,
>   `shutdown-unmount`,
>   `start-probe`,
>   `adopt-worktree-parent` and the default sweep the ZED hook makes)
>   become modes of `monochromatic-git-policy-cli`.

What a root start may be handed is decided too,
in the eleven choices of the root modes' design
(`doc/decision/cli-git-zfs-root-modes-the-eleven-choices-of-the-one-program-design.md`,
choice 1 and choice 3):

<!-- quote: doc/decision/cli-git-zfs-root-modes-the-eleven-choices-of-the-one-program-design.md:59-62 -->
> So `<file>` alone runs the clone-mount sweep,
> `<file> --help` and `<file> --version` print,
> every other word under that name is refused with exit 2 before Git can run,
> and `monochromatic-git-policy-cli zfs-root <mode>` selects a mode on any file.

<!-- quote: doc/decision/cli-git-zfs-root-modes-the-eleven-choices-of-the-one-program-design.md:88-90 -->
> So the folder holds one root-owned regular file under the hook's name,
> ZED's entry `/etc/zfs/zed.d/<that name>` is a link to it,
> and no file there is named for the wrapper or the modes.

One of those modes is the scan this page is about,
and what it is allowed to do is a read:

<!-- quote: package/git-policy/cli/SPEC.md:291-293 -->
> `holder-scan` is the all-namespace holder scan of one dataset under a nonce of
> its own,
> which reads and changes nothing,

The scope of every privileged act the removal asks for is decided as well,
in two sentences of the authority record:

<!-- quote: doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:190-194 -->
> The project chose "A:
> only while the command lives (Recommended)":
> the handler ends processes only while the very command that asked is still running,
> checked by its process identity before every signal and every unmount.
> Afterwards the standing request may still cause mount work that ends nothing.

<!-- quote: doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:72-75 -->
> the handler unmounts the clone inside the holder's namespace and ends only the tasks that block that unmount,
> and when the namespace cannot be entered or the unmount is refused,
> the forced removal refuses and names the holder.
> It never falls back to ending every task of the namespace.

The third sentence is amended by the answer of 2026-11-28 for a locked namespace
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"What the question stated as taken from \"Two force does everything.\""),
and nothing else in it moves.

The question of the scan itself was decided on 2026-11-23
(`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`),
and the decision is that root's scan answers the removal,
before every destroy:

<!-- quote: doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md:38-43 -->
> "Before each destroy,
> the wrapper asks root for a fresh scan and prints e.g.
> "removal stopped:
> namespace mnt:[4026532403] still holds one at .claude/worktrees/one (task 1234);
> end it or leave it,
> then run the removal again".

The answer refused one shape by name,
and this page's third candidate is that shape:

<!-- quote: doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md:57-59 -->
> and "C:
> kernel's 'dataset is busy'",
> which carries nothing and leaves the scan to `doctor`.

### The one thing no record decides

Every sentence above assumes a scan that read every namespace.
The design keeps a refusal for the other case
(`ForcedRefusal::Blind`):

<!-- quote: doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:1026-1031 -->
> 1. **A blind read** (`ForcedRefusal::Blind`):
>    a read the preflight could not make,
>    or a scan that
>    did not read every namespace.
>    Force has nothing to pass:
>    the act does not know what stands.

What the built release does instead is the destroy-anyway residual,
which the owner accepted for a holder no scan can show
(the design proposal's own project decisions,
`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
"Removal when the namespace exclusion cannot be shown",
answering "Destroy anyway (Recommended)").
Those two readings are about different classes of holder,
and that difference is the first question at this page's end:

- a holder no scan can show:
  a namespace held open by a handle and no task,
  or a task that mounts the clone after the scan.
  Nothing can name it,
  and the owner accepted that its destroy answers `dataset is busy`;
- a holder the account's scan cannot read:
  a task of another account,
  of a system unit,
  or of this account in another user namespace.
  Root's scan can name it,
  and decisions 1 and 2 say it is ended.

## What is measured

### The count, and what it means

The removal's scan runs in the person's own process,
so this is the count that decides what it can see.
Measured on this machine on 2026-11-30 at 05:48:39 -05:00 by one command,
which only reads:

```sh
# a shell's own read of every process's mount-namespace link
readable=0; unreadable=0
for link in /proc/[0-9]*/ns/mnt; do
  if readlink "$link" >/dev/null 2>&1; then readable=$((readable + 1)); else unreadable=$((unreadable + 1)); fi
done
printf 'readable %d, unreadable %d, total %d\n' "$readable" "$unreadable" "$((readable + unreadable))"
```

It answered `readable 353, unreadable 733, total 1086`.

A second read,
a Python walk that also groups by the kernel's namespace identity,
counted owners and threads,
and answered at 05:47:26 -05:00:

- `/proc` entries holding a number:
  1,073,
  of which 369 are this account's and 704 another account's;
- per-process `ns/mnt` links:
  366 readable,
  707 refused with `EACCES`,
  5 of those refusals this account's own processes;
- per-thread `ns/mnt` links:
  4,800 read,
  3,736 readable,
  1,064 refused with `EACCES`;
- distinct mount namespaces among the readable links:
  11,
  and ten of the eleven hold this account's own processes only,
  the eleventh holding two processes of another account.

The machine churns by a few processes between two runs,
so each count carries its own moment;
the reviewer of `0.6.1-alpha.58` counted 719 of 1,045 entries unreadable on the same machine at an earlier hour,
which is the same reading.

Three consequences,
and each is measured above or stated by the kernel's own documentation:

- the scan's view is about a third of the processes this machine runs;
- the tasks it cannot see are not a rare class:
  they are every task of another account and of a system unit,
  the class decisions 1 and 2 are about;
- 5 of this account's own processes' links are refused too;
  a separate read of the same kind found those five in a user namespace this account can see and does not own,
  so the blindness is not only an other-account matter.

On a machine whose `/proc` is mounted with `hidepid=`,
other accounts' entries are not listed at all
(`proc(5)`),
so the scan would report no unreadable link and still see nothing;
this machine's `/proc` is mounted without it,
and that shape was not measured here.

### What the scan does at a link it cannot read

It reads each thread's link and answers one of three things,
and the third is the one that matters:

<!-- quote: package/git-policy/cli/src/native/mount_namespace_scan/mount_namespace_tasks.rs:455-461 -->
>     return match std::fs::read_link(link.as_path()) {
>         Ok(target) => TaskLink::Namespace(target.to_string_lossy().into_owned()),
>         Err(error) if is_a_thread_that_ended(&error) => TaskLink::Ended,
>         Err(error) => TaskLink::Unreadable {
>             reason: error.to_string(),
>         },
>     };

An `Unreadable` thread is put in the listing's `unreadable` list and never in a namespace group,
so it can never become a holder:

<!-- quote: package/git-policy/cli/src/native/mount_namespace_scan/mount_namespace_tasks.rs:571-577 -->
>                 TaskLink::Ended => continue,
>                 TaskLink::Unreadable {
>                     reason,
>                 } => unreadable.push(UnreadableLink {
>                     thread,
>                     reason,
>                 }),

The scan keeps each one as an incomplete read with its errno:

<!-- quote: package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:337-346 -->
>     for link in &listing.unreadable {
>         if !budget.take() {
>             break;
>         }
>         scan.incomplete
>             .push(IncompleteRead::NamespaceLinkUnreadable {
>                 thread: link.thread.clone(),
>                 reason: bounded_reason(link.reason.as_str()),
>             });
>     }

and the reason the kernel refuses is the scan's own specification:

<!-- quote: package/git-policy/cli/SPEC.md:10383-10388 -->
> - a thread whose namespace link the scan may not read:
>   the kernel shows `ns/mnt` only to a caller that may ptrace the thread,
>   so a handler without `CAP_SYS_PTRACE` cannot see another account's threads or
>   a task with more capabilities than itself.
>   Each such thread is named with the errno,
>   so a reduced capability set cannot turn into a clear answer;

### What the removal does with them

The removal asks for a fresh scan before its first act and before each destroy,
and an incomplete read neither refuses nor names:

<!-- quote-code: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/fresh_holder_scan.rs:19-21 -->
```rust
//!  An incomplete read is reported and does not refuse by itself:
//!  the destroy-anyway decision accepts that residual,
//!  and a scan that saw no holder never proves there is none.
```

The act is asked only about the holders the scan named,
and a scan that named none asks nothing:

<!-- quote: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_act_the_order_asks_for.rs:69-78 -->
>     let lines: Vec<String> = the_holder_lines(&scan);
>     if lines.is_empty() {
>         return Ok(());
>     }
>     if !input.force.is_twice() {
>         return Err(RemovalStop::HoldersSeeTheClone {
>             holders: lines,
>             incomplete: scan.incomplete.len(),
>         });
>     }

So the count of blind reads reaches the removal's answer and its report,
and it is a report and not a stop:

<!-- quote: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_report.rs:200-205 -->
>         if self.holder_reads_unfinished > 0 {
>             lines.push(format!(
>                 "  {} namespace read(s) of the fresh scans could not be completed; the destroy-anyway decision accepts that residual, and a scan that saw no holder never proves there is none.",
>                 self.holder_reads_unfinished
>             ));
>         }

And where the pool refuses the head destroy,
the sentence sends the person to the one scan that cannot see the holder either:

<!-- quote: package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs:322-322 -->
>                 "the destroy of the clone `{clone}` answered a holder each time this removal asked `holder-still-holds`: the pool said `{said}` to each of {asks} requests made within {waited_milliseconds} ms after the last holder left, and the clone still answers. The clone stands with what this run proved about it, and the plan records the request its head word names. Ways forward: run the wrapper's own holder scan to find what still holds the clone, release it, and run the removal again, which adopts the plan and destroys nothing twice; a mount's last reference can be released a moment after the task that held it goes, which is what the act's own bound is for."

That way forward is the account's scan,
which is the blind one:
the door that can see is the root mode of the same name,
and the release names it nowhere a person meets this state.

### What is built, and what is installed

Built and unexercised here:

- the scan,
  its grouping,
  its incomplete reads and its result grammar
  (`package/git-policy/cli/src/native/clone_holder_scan/`,
  `package/git-policy/cli/src/native/mount_namespace_scan/`);
- the root mode that runs that scan as root and prints the result's lines and a count of what it read
  (`package/git-policy/cli/src/native/worktree_clone_mount_handler/holder_scan_mode.rs`);
- the ending of a holder through its own pin,
  `SIGTERM`,
  a wait and `SIGKILL`,
  with the requester's pin read before every signal
  (`package/git-policy/cli/src/native/worktree_clone_forced_removal/blocker_end.rs`);
- the forced act's caller in the removal's order,
  and the detached child that makes the act when the holder is the command's own session leader
  (`package/git-policy/cli/src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs`,
  `the_detached_child.rs`);
- the property and receipt protocol the root handler reads and answers
  (`package/git-policy/cli/src/native/worktree_clone_mount_protocol/`),
  whose two request kinds are `mount` and `unmount` and nothing else.

Not built,
and each named by the code or the specification:

- the carrier from root's scan to the account's wrapper,
  which the scan's own specification leaves to plan step 17:
  "How root's finding reaches the account's wrapper is step 17's and unbuilt;"
  (`package/git-policy/cli/SPEC.md:10499`),
  and the removal's fresh scan is answered in the person's process,
  not by root (`fresh_holder_scan.rs`'s `TheLiveHolderScan`);
- any ending inside the root handler:
  no file under `package/git-policy/cli/src/native/worktree_clone_mount_handler/` sends a signal,
  and the handler's request kinds carry no ending;
- a read that tells a system unit's task from any other:
  the act names a holder's kind from the account its task runs as,
  so `HolderKind::UnitTask` is a table row nothing produces
  (`the_acts_shapes_and_endings.rs`,
  `same_account`).

Not installed on this machine,
measured on 2026-11-30:

- `/usr/libexec/monochromatic-git-policy-cli` is absent,
  so neither the hook's file nor any root mode is installed;
- `/etc/zfs/zed.d` holds the distribution's zedlets and no `history_event-mount_git_worktree_clone_datasets` link;
- `/etc/systemd/system/reconcile-git-worktree-clone-mounts.service`,
  `/run/git-worktree-clone-mount-results` and `/run/git-worktree-clone-mount-readiness` are absent.
  The receipts folder is made by the first sweep of a boot,
  so its absence is that no sweep ran here;
- `zfs list -H -o name | grep -c -E 'worktree|clone'` answered `0`,
  and the worktree this page was written in stands on `zpcachyos/ROOT/cos/home`,
  so no checkout is on the route yet and no clone is mounted.
  This machine has nothing to hold a clone,
  which is why nothing below could be measured against a live holder.

Two states follow,
and neither is a detail:

- at this workstation the state the owner's decisions are about cannot be reached yet,
  because the checkout is not migrated and the handler is not installed;
- the whole route is reachable,
  by the design's own rounds,
  only after plan step 19,
  which the 2026-11-26 record makes the agent's act once the step is wired and proven in a guest.

## The candidates

Each is designed until its disqualifier shows or it stands.
"Ending" below means what the act would do,
not what this build does,
because this build ends only the holders it can name.

### Root's own scan answers the account's scan

How it works.
The removal writes a request the handler already reads,
and root's `holder-scan` mode answers it for the clone's dataset.
The answer names every namespace that holds the clone,
each with the thread its table was read through and the mount point,
including the namespaces whose links this account cannot read,
because root may read them.
The removal then refuses (one force or none) or hands those holders to the act (two forces),
which ends them through root,
the channel the authority record chose.

What it needs installed or allowed,
and what that changes for good.
A running handler,
which means plan step 19's install and a request kind the property grammar does not have today:
its two kinds are `mount` and `unmount`,
and a scan request needs a third,
with a receipt that carries the answer,
or the new file kind the 2026-11-23 answer already named as step 17's work.
A trigger that runs the mode when the request is written:
the ways root runs on this route today are the boot unit's `boot-reconcile`,
the ZED history event's default sweep,
and a nudge the release does not ship
(`package/git-policy/cli/SPEC.md`:9922,
whose switch is off and whose gaps are unmeasured),
and none of them is installed here,
none of them runs `holder-scan`,
and the sweep's own report is one line per clone (`attached`,
`nothing`,
`refused`,
`failed` or `held`) that names no process.
So this candidate needs a mode written to answer a scan request,
not the sweep the property already wakes.
What it changes for good:
root's reading of every namespace becomes part of every two-force removal,
one root round trip before each destroy,
and the property the account can write becomes a way to make root read and report,
which is the cost the channel record already states for endings.

What of another account's or the system's it could end,
and what stands between a wrong reading and an ending.
It could end exactly the holders decisions 1 and 2 name:
a task of another account,
a task of a system unit,
and a task of this account in a user namespace of its own,
because the act's signal goes through a pin that root opens and signals.
Between a wrong reading and an ending stand four things:
the request's nonce and the dataset's GUID,
which the result's own reader compares before a line is used
(`clone_holder_scan_acceptance.rs`);
the act's pin,
which proves the task's number and start time either side of `pidfd_open`;
the mounting rule,
which matches the mount's type and exact source and never a path;
and the requester's pin,
which stops the act when the command that asked has gone.
What stands between a right reading and an ending is the fourth item's other edge:
root ends a holder only while the account's command runs,
so a person's dead command leaves a holder alone and a plan behind.

What it gives up.
One root round trip per destroy,
and a wait whose length the removal must bound;
a request grammar that moves for every reader of the protocol;
a machine-wide install,
which is not a release's;
and the account's own scan as the only reader,
which is what runs today.
Nothing here gives up a rule the project kept.

What it does not deliver.
The class a mount table cannot show at all:
a task whose working directory or open file names the clone while no mount of it stands in any table,
which is the second example the owner asked this page to design for
("a system service with its working directory in it").
Root's scan as specified reads mount tables and no more,
so this state still answers only the pool's word.

### The wrapper names the blind set and stops

How it works.
An unreadable link becomes a stop rather than a report:
the removal stops before its first destroy with a sentence saying that a holder it cannot see holds the clone,
how many such tasks it could not read,
and how a person with privilege finds them
(root's `holder-scan` mode,
named with the dataset and the refusal's own words).
Nothing is destroyed,
nothing is ended,
and the way forward is one command a person runs as root.

What it needs installed or allowed,
and what that changes for good.
Nothing installed:
the count and the errnos are already in the scan's answer,
and the root mode that finds the holder is already built,
though not installed here.
What it changes for good:
every two-force removal on a machine like this stops before it destroys anything,
until root's scan answers the removal itself.

What of another account's or the system's it could end,
and what stands between a wrong reading and an ending.
It ends nothing and names nothing:
the reader learns a count and a command.
Nothing stands between a wrong reading and an ending because there is no ending.

What it gives up.
Two things,
and either of them alone would disqualify it.

1. It refuses what the owner asked for.
   On this machine 733 of 1,086 links are unreadable at every moment measured,
   so `git worktree remove --force --force` would refuse on every clone,
   not only where a holder stands:
   an unreadable link is not a holder and does not even suggest one.
   The refusal would be false as well as frequent,
   because its sentence says a holder it cannot see holds the clone,
   which the scan has not shown.
2. It leaves the person no further than the pool's word would,
   except earlier:
   the same person must run the same root command,
   and the pool would have said so without the refusal.

The disqualifier,
stated plainly:
a refusal on an unreadable link is a refusal on a link that proves nothing,
and on this machine that is every removal.
The candidate stands only in the one shape this page's fourth candidate takes:
stop when the pool itself says a holder stands,
and name the blind set in that sentence.
Asked as the first question for the owner,
it is the option that refuses every removal here,
and it is ranked last for that reason.

### The pool's refusal is the evidence, and the pool's refusal is reported

How it works.
Nothing changes in the scan or the act.
The removal destroys the clone's snapshots,
the head destroy answers `EBUSY` while a holder stands,
the act's own bound re-asks it,
and the removal stops with the pool's word,
the number of asks and the time they took.
This is what the release does today,
and it is what the owner refused on 2026-11-23 as the way a person is told about a holder.
One sentence moves with this candidate and nothing else:
the stop's way forward names the root scan beside the account's,
and says how many namespace-read findings the scans left,
so the person is not sent to the blind scan alone.

What it needs installed or allowed.
Nothing.

What of another account's or the system's it could end.
Nothing:
the kernel's `EBUSY` names no process,
and the account cannot end a task it cannot pin.

What stands between a wrong reading and an ending.
The only reading is the kernel's own refusal,
which is a fact about the clone and not about a process,
so no wrong reading can lead to an ending.

What it gives up.
The snapshot history of the clone,
which is destroyed before the head refuses
(the clone's own snapshots come first,
`removal_completion_head_present.rs`),
and with it the one thing a person cannot get back;
the holder's name,
because the kernel's word names no process,
so the person must run a root command that this release does not name;
and the clone's own fate,
which stands as a plan and a clone nobody destroyed unless the person returns to that slot.

### What else the root modes' design makes possible

Two shapes,
both of them modes of the one executable,
and neither a channel the records forbid.

#### A root scan widened to a working directory and an open file

How it works.
The same mode,
with one more read per task:
`/proc/<pid>/cwd` and,
where the owner wants it,
the task's open descriptors,
each compared with the clone's own device and inode rather than with a path.
Root may read every task's `cwd` link;
this account may read the links of its own tasks,
so the widened read needs no privilege for the person's own processes and needs root for the rest.
The holder this finds is the one the mount table cannot show:
a system service whose `WorkingDirectory=` is the clone,
or a process with an open file in it while no mount of the clone stands in any table.

What it needs installed or allowed,
and what that changes for good.
The same install and request kind as the first candidate,
plus a read this route has never made.
What it changes for good:
"who holds this clone" becomes a question about references and not only about mounts,
and the answer names tasks a mount table cannot.
The cost is recorded,
and it is not small:
the old wrapper's holder read of descriptor records cost hundreds of megabytes of kernel memory and minutes
when an IDE's file watcher ran,
and one capped scope was killed by the kernel for it
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
"A workaround for a defect of the Git wrapper").
A `cwd`-only read avoids most of that,
because it reads one link per task and no descriptor table;
the descriptor walk is the expensive half and needs its own bound.

What of another account's or the system's it could end,
and what stands between a wrong reading and an ending.
The same holders as the first candidate,
plus a task that holds only a reference.
Between a wrong reading and an ending:
the same device-and-inode comparison the mount match uses,
which cannot be fooled by a similar path,
and the act's pin.
A `cwd` of a task that has just changed directories is the race,
and it is the same race the scan already has.

What it gives up.
A read per task on a machine with 1,073 of them,
and,
if the descriptor walk is taken,
the memory the old route's own read cost.
It also widens what root reads about other accounts,
from their mounts to their working directories and open files,
which is a privacy change the owner has not been asked about.

#### Root does the whole act in its own mode

How it works.
A root mode does what the person's command cannot:
scan every namespace,
end the holders,
unmount inside a namespace that answers `EINVAL` to an unmount,
and destroy the clone.
The account writes the request and the mode acts,
and the mode's own receipt is the answer.

What it needs installed or allowed,
and what that changes for good.
The same install and request kind,
and a rule change:
the request would act after the command that asked has gone,
which the project kept on 2026-11-22
("only while the command lives").
What it changes for good:
a two-force removal finishes even when the command that asked was ended by the act itself,
and a standing request can act after a crash,
which is exactly what the duration rule exists to prevent.

What of another account's or the system's it could end,
and what stands between a wrong reading and an ending.
The same set as the first candidate,
and it could end the command's own session leader and ancestors with no detach at all.
Between a wrong reading and an ending stands less than in the first candidate:
the requester's pin would no longer be read before every signal,
because the requester is gone by design.

What it gives up.
The duration rule,
which is the one thing that makes a stale request harmless;
the account's part in its own removal;
and the exit status and the terminal's lines,
which a person loses one command later rather than at once.
The design ranked this candidate last for the caller's own session,
and this page ranks it below the first candidate for the same reason,
not for the work it takes.

## What each delivers, ranked

The measure is what a person at a workstation like this one gets
after typing `git worktree remove --force --force <slot>` on a clone held by a container of another account,
or by a system service with its working directory in it.
Ranking by delivery,
and where two deliver the same,
by what each gives up for it.

1. **Root's scan widened to a working directory (the fourth candidate's first shape).**
   Delivers both examples:
   the container's task is named and ended,
   and the service whose working directory is in the clone is named and ended too,
   because a mount table cannot show the second and a `cwd` read can.
2. **Root's own scan answers the account's scan (the first candidate).**
   Delivers the container,
   and a system unit's task that holds a mount of the clone,
   which is decisions 1 and 2 as written.
   It does not deliver the working-directory example,
   which is why it ranks below a shape that delivers strictly more.
3. **Root does the whole act (the fourth candidate's second shape).**
   Delivers the same holders as the first candidate,
   and one case more:
   the clone is gone even when the command that asked was ended mid-act.
   It ranks below the first candidate because that one case is what the detach already covers,
   and this shape pays for it with the duration rule,
   which is the rule that keeps a stale request harmless.
4. **The pool's refusal,
   with the blind count in its sentence (the third candidate).**
   Delivers a truthful stop:
   the person learns the pool refused,
   that the scan could not read 733 of 1,086 process links,
   and that the snapshots are already gone.
   It does not deliver the clone gone or the holder named,
   which is why it ranks below every shape that ends the holder.
5. **The wrapper names the blind set and stops (the second candidate).**
   Delivers no removal at all on this machine:
   an unreadable link is present at every moment measured,
   and its sentence claims a holder the scan has not shown.
   It ranks last because the fourth candidate delivers everything it does,
   truthfully and without refusing the removal,
   by waiting for the pool's own evidence.

Every adjacent pair,
in one line each:

- 1 over 2:
  the same endings plus the holder a mount table cannot show;
- 2 over 3:
  the same endings,
  and the authority rule kept instead of one case of a dead command;
- 3 over 4:
  the clone gone rather than a truthful stop with its snapshots already destroyed;
- 4 over 5:
  the same truth,
  told only when the kernel has shown a holder,
  and a removal that finishes where it can.

What the ranking does not do is price the work:
the first shape needs a read nobody has designed and a privacy question nobody has asked,
and it still ranks first,
because the measure is what a person gets and not what a build costs.

## The questions for the owner

Two,
and nothing else on this page waits on the owner.
Each question's context is written out,
so neither needs this page read first.

### Question 1: what a blind read means for a removal that destroys

The facts the question rests on,
in plain words:
before a forced removal destroys a cloned worktree's ZFS dataset,
the wrapper scans the machine for anything still holding the clone.
Run by the person,
that scan cannot read the mount-namespace links of other accounts' processes,
of system units' processes,
or of 5 of this account's own processes:
733 of 1,086 on this machine at 05:48:39 -05:00.
Each unreadable link is recorded,
and the removal goes on and destroys the clone's snapshots.
If a holder stood there,
the final destroy refuses `dataset is busy` and the command stops.
The project already decided that a holder no scan can show is destroyed anyway.
What it never decided is whether **this** class,
a holder the account's own scan cannot read,
counts as that residual or as a stop.
The choice matters because the class is not empty here,
and because the door that can see it exists and is unbuilt.

**Option A (Recommended):
destroy anyway,
and let the sentence name the blind set and the root command.**
How it works:
the scan's unreadable links stay a report;
the removal destroys the clone's snapshots and asks the head destroy until its own bound ends;
if the pool refuses,
the sentence says a holder stands,
how many namespace-read findings the scans left,
and the exact command a person runs as root to name the holder
(`monochromatic-git-policy-cli zfs-root holder-scan --dataset <the clone>`).
What it changes for good:
two forces keep destroying what they can,
as the owner's "Two force does everything."
says,
and the one state where that is not enough now points at a scan that can see.
What it gives up:
the clone's snapshot history is destroyed before anyone learns a holder stands,
and the person who reads the sentence must run a root command to finish the removal.
Example:
another account's container holds the clone.
The command destroys the clone's snapshots,
the head destroy answers `dataset is busy`,
and the sentence names the count of blind reads and the root command,
which prints the container's namespace,
its task and its mount point.

**Option B:
destroy anyway,
and say only what the release says today.**
How it works:
the report keeps its line about reads that could not be completed,
and the stop sentence keeps sending the person to the wrapper's own holder scan.
What it changes for good:
nothing;
this is the state the second-pass read of `0.6.1-alpha.58` found.
What it gives up:
the way forward names a scan that is as blind as the one that missed the holder,
so a person who follows it learns nothing and runs the removal again into the same stop.
Example:
the same container.
The person runs the scan the sentence names,
reads that no holder was seen,
and has no way to learn that the container holds the clone.

**Option C:
stop before the first destroy while any link is unreadable.**
How it works:
an unreadable link becomes the design's blind refusal,
named with its errno,
before anything is unmounted or destroyed.
What it changes for good:
no removal destroys anything under a scan that could not read the machine,
and the state cannot degrade silently.
What it gives up:
`--force --force` stops working on this whole machine:
every removal meets 733 unreadable links,
most of them processes with no connection to the clone,
so the flag the owner said overrides anything refuses everywhere until root's scan answers the removal.
Example:
the same container,
and also a removal of a clone no container touches,
which refuses with the same sentence.

Ranking:
A > B > C.
A over B:
the same destruction and one sentence that names the only door that can see the holder.
B over C:
it finishes the removal the owner asked for,
where C refuses every removal on a normal machine.

### Question 2: what a removal does when root does not answer

The facts the question rests on,
in plain words:
the recorded way to see and end a holder of another account is to ask the installed root handler,
which reads a request on the clone's dataset and files its answer under `/run`.
Nothing of that is installed on this machine,
and a removal that runs before plan step 19's install can ask and get no answer.
The design's eighth to tenth decisions give the waits,
including a handler heartbeat and a four-period window,
but no record says what the removal does when the window passes with no answer.
This decides whether two-force removals work on a machine before the handler is installed,
and what a person sees when the handler is installed and idle.

**Option A (Recommended):
go on with the account's own scan,
and print one line saying root was not asked or did not answer.**
How it works:
the removal waits the handler's window for a receipt;
with none,
it scans as it does today,
destroys what the scan allows,
and prints one line naming the request,
the dataset and the handler's unit,
so a person knows the removal ran blind.
What it changes for good:
the flag keeps working on a machine with no handler,
and a blind run leaves one line a person can act on.
What it gives up:
on such a machine decisions 1 and 2 are not delivered,
and the removal's report says so rather than the records implying otherwise.
Example:
a person types `--force --force` on a clone a system service holds,
on a machine where the handler was never installed.
The removal destroys the snapshots,
stops at the pool's word,
and the line above says the request was written and no handler answered it.

**Option B:
wait,
and refuse when root does not answer.**
How it works:
no receipt within the window is a refusal,
named with the request's nonce,
the handler's unit and the journal query,
before the first destroy.
What it changes for good:
a two-force removal destroys only what root could see.
What it gives up:
on a machine with no handler installed,
this machine included,
every `--force --force` removal refuses,
so the route cannot be used at all until step 19 runs.
Example:
the same person,
the same clone,
the same uninstalled machine:
nothing is destroyed and the command stops with the sentence naming the unit to install.

**Option C:
go on silently,
as today.**
How it works:
nothing new is printed and nothing waits.
What it changes for good:
nothing.
What it gives up:
the person cannot tell a removal root saw from one it never reached,
and the records that say two forces end these holders stay wrong.
Example:
the same person and clone:
the removal destroys the snapshots,
stops at the pool's word,
and says nothing about root.

Ranking:
A > C > B.
A over C:
the same removal and one line that keeps the records honest.
C over B:
it keeps the flag usable on a machine where the handler is not installed,
where B refuses every removal until an administrator installs a unit.

## What this page does not settle

- Which install moment plan step 19 takes,
  and whether the handler's units are installed before the carrier is built.
  The 2026-11-26 record makes the install the agent's act once the step is wired and proven in a guest,
  and no record moves that.
- Whether the request grammar grows a third kind or the scan's answer comes as the new file kind
  the 2026-11-23 answer already names.
  That is a design choice for step 17's round,
  and the answer of question 2 decides what happens before it.
- What a system unit that restarts does when it takes the next clone:
  the design leaves it open,
  picked as "one read after the last signal,
  reported and not acted on",
  with the owner's veto open.
- Whether the line naming an ended holder may carry that task's command line,
  which the design leaves open beside its first question.
  This page prints no other account's name or command line and assumes the wrapper does not either.
- Whether root's widened read may look at other accounts' working directories and open files at all.
  That is the privacy question the first-ranked candidate carries,
  and it is not put to the owner here because it is not needed to answer either question.

## What was not verified, and why

- **Any live holder.**
  No worktree clone stands on this machine (measured above),
  so no removal here could meet a container's or a service's holder,
  and no candidate was exercised against one.
  What is measured is the scan's blindness and nothing about what an ending would do on this machine.
- **The handler's round trip.**
  The handler is not installed,
  and starting a service manager or a unit to test it is forbidden to a run,
  so the request-and-receipt path was read from source and not run.
- **Root's scan against another account's task.**
  Running it needs root,
  which no run may take here.
  The claim that root names such a holder rests on the kernel's ptrace rule as the scan's specification states it
  and on the mode's own code,
  not on a run.
- **The container example end to end.**
  Standing up a container of another account and a clone for it to hold is not possible here:
  the checkout is not on the route and no clone exists.
  The reviewer of `0.6.1-alpha.58` measured the same absence ("no clone is mounted now,
  so there is no live holder to show it").
- **The guest readings the design cites** (`keep/arm-other-account.log`,
  `keep/arm-unit-stops.log`) are in a scratch folder that expires,
  and this page repeats only what the design states they showed,
  marked as the design's reading.
- **`hidepid=`.**
  The claim about a `/proc` that hides other accounts' entries is `proc(5)`'s,
  not a reading of this machine.

## What this page's writer chose, and the way not taken

- **The measure of the ranking.**
  Delivery for a person at the command,
  with a tie broken by what each gives up.
  Not taken:
  ranking by risk to the machine,
  which would put the root-does-the-act shape last for a different reason and blur what each delivers.
- **Its treatment of the second candidate.**
  Presented as a family with two shapes,
  one of which (stop on any unreadable link) is disqualified by the measurement,
  rather than as two candidates.
  Not taken:
  one candidate per shape,
  which would have given five candidates and two of them saying the same thing.
- **Its citation of the reviewer.**
  Named by release and finding,
  with no scratch path,
  because a document this repository keeps may not cite a folder that expires.
  Not taken:
  quoting the review's lines,
  which would have put an unapproved reviewer's prose in the record as if it were evidence.

## What this page ran, and what it did not

- Ran,
  all as reads:
  the shell count above,
  a Python walk of `/proc` that also read owners,
  threads and namespace identities,
  `zfs list` and `zfs get` for counts,
  `zpool list` for a count of pools,
  `findmnt` for the file system at this worktree and the options of `/proc`,
  `stat` for `/dev/zfs` and for the install paths,
  and `ls` and `test -e` for the install paths.
- Did not run:
  any signal to any process,
  any `zfs` or `zpool` verb that changes anything,
  any mount or unmount,
  any `sudo`,
  any `systemctl` or `systemd-run` of a unit,
  any root mode,
  any test or build of this package,
  and any editor.
