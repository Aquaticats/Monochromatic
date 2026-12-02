# Which process carries the rest of a two-force removal: eleven ways weighed, and the commit service among them

## Status

Unapproved and non-final.
The owner declares completion.
Written by a Pi run on DeepSeek,
on 2026-12-01,
in a worktree made from `main` at `3247ad8457`
(`git log --oneline -1 origin/main` before the first commit of this page).
Corrected at 2026-12-01T21:38:12-05:00 by a second Pi run on DeepSeek,
in a worktree made from `main` at `328036081b`,
against a gate read whose review is kept beside this page
(`doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/gate-read-of-2026-12-01-a-second-pass-read.md`).
It builds nothing and changes no source file,
no README,
no SPEC and no other page.

Every `path:line` citation in this page is a line at the tree of the commit that carries this text,
re-read there by the citation checker kept in the evidence folder beside this page;
where a number would move between commits,
the text names a symbol or a heading instead.
The first revision's numbers were read at `3247ad8457`,
and "What the gate read of 2026-12-01 found,
and what this revision did with each" says at C24 which of them moved and how they were brought to this tree.

Two readers of other models read this page before any question in it is put to the owner.
The first was a reader of another vendor than the writer,
asked between this page's first commit `c808af86e6` and its second `3a186ea7ef`
(`git log --format=%cI` for both);
its six findings each held against the source and are folded in.
The second,
a Claude model of another vendor than the writer,
read it at the gate the owner asked for,
and its verdict is "not ready":
24 numbered corrections,
a section on the alternatives this page left out,
a pair-by-pair grading of its ranking together with a ranking of its own,
and replacement questions.
It is a second pass and not an independent review,
and its own head says so.
Each of its 24 findings is answered by number under "What the gate read of 2026-12-01 found,
and what this revision did with each",
where a finding that holds says where this page changed,
and a finding that does not hold names the file and line that show it.
The questions this page ends with are rewritten from that read's own draft,
and every statement of them was checked against the record or the source it rests on.

What this page is about,
in one sentence:
a removal typed as `git worktree remove --force --force <slot>`
must end the processes that stop its clone's own unmount,
and when one of those is the shell the command was typed in,
or an ancestor of it,
or a task of the unit that asked,
a process other than the command must carry the rest of the removal past that shell's death.
Which process that is,
is the owner's to decide.
The owner was asked once with three ways and chose none of them,
answering "Don't we already have the service?"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5984-6045`).
This page adds the commit service as a way,
widens past the three the owner was offered,
adds five more ways this revision found,
and states what each costs.

## What a person meets today

A two-force removal asks for the clone's unmount and writes its plan before it ends anything.
Nothing reads this account's holders before that first mount change,
so a shell standing in the clone refuses the unmount with `EBUSY`,
the removal stops with the cancellation a person reads,
and the shell survives [read the design page's section "The build's order,
as it stands",
`doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:494-527`].

Round C3 of the build merged the seat through which the removal asks whether the rest runs in a program of its own
(`4453edce4b`,
`package/git-policy/cli/src/native/foundation/the_holders_a_forced_removal_hands_over.rs:236-262`,
the defaulted method `the_place_of_the_act_before_the_plan`),
and could not build the start,
for five reasons it names
[read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1129-1155`].

## What the records and the source establish

Each item below is one thing a way has to answer,
stated with the file and line it rests on.
The short names are relative to `package/git-policy/cli/src/native/` unless the path says otherwise.

### How a command reaches the commit service, and what it may ask of it

The service is a mode of the same executable,
`monochromatic-git-policy-cli monochromatic-git-policy-cli service run`
[read `package/git-policy/cli/README.md:10600-10611`].
A release archive holds that one executable,
"which is the only `[[bin]]` the crate declares" [read `package/git-policy/cli/README.md:10612-10613`].

A command reaches it by connecting to a socket whose name is made from the runtime directory and the instance
name of one worktree's Git directory [read `package/git-policy/cli/SPEC.md:21828-21880`,
the section "Where the service listens"].
What travels on that connection is one JSON object per line,
and both sides compare a protocol version and a release,
`PROTOCOL_VERSION` being 12 and `RELEASE` the crate version
[read `service/service_protocol_messages_and_name_checks.rs:28-62`].
The first line the service sends is `Welcome { version, release }`
[read `service/service_protocol_messages_and_name_checks.rs:588-597`].

What a command may ask of it today is the seven variants of `ClientMessage`
[read `service/service_protocol_messages_and_name_checks.rs:434-524`]:

- `Commit` (`:436`),
  one commit's whole request;
- `Retire` (`:439`),
  finish the queue and exit,
  so the manager starts a service of this release;
- `Withdraw` (`:445`),
  give up a request this command stopped waiting for;
- `Work` (`:452`),
  work items were written for a repository,
  run what is pending;
- `ForgetPrograms` (`:487`),
  a record can no longer run,
  so drop the values held in memory against it;
- `Shadow` (`:500`),
  hand over a finished shadow drawn ahead of a commit;
- `Warm` (`:514`),
  compile this repository's forbidden-strings rules on the service's own time.

Each answer is one of `ServiceMessage`'s variants
[read `service/service_protocol_messages_and_name_checks.rs:586-663`].
Nothing in that list makes a service do anything outside a commit's landing,
a push,
an upkeep,
a standards review,
a shadow draw and a rule compile.
No variant names a dataset,
a mount or a process.

### Who starts the service, and when

The account's service manager starts it,
never the wrapper [read `service/service_provision.rs:9-15`,
whose top doc says "The manager,
not the wrapper,
starts the service when the first connection arrives",
against `package/git-policy/cli/README.md:10609`,
"the wrapper never starts it"].
One service runs per worktree,
and each worktree's instance is named by a hash of its own Git directory [read `service/service_provision.rs:19-22`].

The wrapper makes that start possible.
The first commit that needs the service writes two template units into `$XDG_RUNTIME_DIR/systemd/user`,
points a per-user program link at the release it is running,
and asks the user manager,
through the session bus,
to start the worktree's socket instance [read `service/service_provision.rs:1-8`,
`package/git-policy/cli/README.md:10780-10788`].
The manager starts the service when the first connection arrives [read `package/git-policy/cli/README.md:10787-10788`].

The service ends three hours after its last client [read `IDLE_EXIT`,
`service/service_server_batch_and_idle_limits.rs:88-88`].
It asks every sixty seconds whether the worktree whose units are its own is still there [read `OWN_WORKTREE_CHECK`,
`service/service_server_batch_and_idle_limits.rs:109-109`],
and a service that finds it gone stops its own socket and ends [read `service/service_main.rs:30-40`,
`service/service_server_own_worktree_question.rs:1-22`].

### What a command does when nothing answers, and on an account with no service manager

A command that finds no service asks the manager for a start and waits,
reading the manager's own word at each poll [read `service/service_client_reach_service.rs:1-80`].
Where no manager can be asked at all,
the sentence is "no service manager could be asked about this worktree's commit service,
so nothing started it" [read `landing/service_messages_of_a_start_that_was_asked_and_did_not_come.rs:58`].
A commit on such a machine "changes nothing and ends with exit `1` and a plain message",
and the words name the account's own way to a manager,
the program a manager would start,
and the limit on open files [read `package/git-policy/cli/SPEC.md:21881-21924`].
"There is no other writer to fall back on:
the service is the only writer,
so a commit with no way to reach it changes nothing and stops" [read `package/git-policy/cli/SPEC.md:21922-21924`].

A service of another release is asked to retire first,
and one that outlasts the bound is ended once,
said once,
and waited for again [read `service/service_client_reach_service.rs:100-180`].

The owner's decision on the service manager is "Remove systemd as a hard dependency.
Bazel doesn't need it.",
and then "Progressively enhance.
You can also test on Alpine."
[read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:84-92`
and `:132-136`].
That record reads the second sentence as:
"the base is the wrapper whole with no manager;
where a manager is present the wrapper may use it to do better,
never as a condition;
the base's behaviour is what happens whenever the manager is absent,
slow,
refusing or in error" [read the same record,
`:137-147`].
The record also carries the session's reading that
"a defect of systemd is never a reason for a wrapper command to fail,
to wait,
or to tell a person to act" [read the same record,
`:16-30`].
That reading's last clause,
"no enhancement writes a unit file or asks for a reload" [read `:137-147`],
is overtaken by the built service,
which writes two runtime unit files [read `service/service_provision.rs:1-8`].
This page therefore cites the owner's two sentences and not that clause.

What the built service overtakes as well is the base itself.
A session on Linux where no manager can be asked takes the platform's sentence,
"where Linux without user services names `loginctl enable-linger` and the requirement of a systemd user manager"
[read `package/git-policy/cli/SPEC.md:21889-21894`],
and a commit there "changes nothing and stops" [read `package/git-policy/cli/SPEC.md:21922-21924`].
So a commit in this repository already needs a user manager on Linux,
and the record's own design,
in which the wrapper started the service itself [read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:94-97`],
is not what shipped.
Whether the base the owner named still holds for the service is therefore an open question,
and not a settled ground for ranking a way,
and the ranking counts it as an open fact for every way.

### What the service keeps open or holds inside a worktree it serves

This is what a removal weighs,
because a process that holds the clone is one the removal must end before the clone's unmount.

- Its journal is a folder of the account's state directory,
  `%S/monochromatic-git-policy-cli/service/%i`,
  and the unit sets `StateDirectory=` to the same path
  [read `service/service_units/monochromatic-git-policy-cli@.service`,
  its `ExecStart=` and `StateDirectory=` lines].
  That path is outside every worktree.
- Its socket is under the runtime directory,
  outside every worktree [read `package/git-policy/cli/SPEC.md:21828-21880`].
- Its own working directory is the account's home directory,
  because the template sets no `WorkingDirectory=` and a user unit's default is the user's home
  [read the template's own lines against `systemd.exec(5)`,
  "If not set,
  defaults to the root directory when systemd is running as a system instance and the respective user's
  home directory if run as user";
  the manual was read on this machine at 2026-12-01,
  and the whole entry is kept beside this page in
  `doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-manual-sentences-this-page-quotes-2026-12-01.txt`].
- Its Git children run with the working directory set to the worktree root:
  a landing's Git starts take `cwd` from the repository the request names
  [read `landing/held_commit_replay.rs:186-196`,
  `landing/held_commit_settle_move.rs:66-72`],
  and a push the service runs takes `cwd` from the record's own repository
  [read `landing/service_work_git_handlers.rs:234-240`].
- Its scratch trees and its compiled-rule cache live in the worktree's Git directory or the common Git directory,
  which for a linked worktree is inside the main checkout and not inside the clone
  [read `package/git-policy/cli/SPEC.md:21969-22025`,
  "Private preparation"].
- Its review log is one file per repository inside the common Git directory
  [read `package/git-policy/cli/README.md:10898-10902`].
- It holds a push's programs and transport settings in its memory alone,
  never in a file [read `service/service_protocol_messages_and_name_checks.rs:296-330`,
  the `programs` field's own doc].

So a service holds the clone through the Git children it starts,
and only while one of them runs [inferred from those five reads;
no arm measured it,
and the section "What nobody measured" says so].

### What kind of process a service is: its parent, its session, its working directory

The template sets no `Type=`,
so the default applies:
the service manager "will consider the unit started immediately after the main service process has been forked off"
[read the template against `systemd.service(5)`,
"If set to simple (the default if `ExecStart=` is specified but neither `Type=` nor `BusName=` are,
and credentials are not used),
the service manager will consider the unit started immediately after the main service process has been forked off";
the manual was read on this machine at 2026-12-01 and the whole entry is kept beside this page in
`cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-manual-sentences-this-page-quotes-2026-12-01.txt`].
Its parent is therefore the manager,
or a process the manager forked to run it,
and never a command,
a shell or a command's child.

The template sets no `PAMName=`,
so "no PAM session will be opened for the executed processes" [read `systemd.exec(5)`,
`PAMName=`].
It sets no `TTYPath=` and no `StandardInput=tty`,
so the manager gives the unit no controlling terminal from a terminal of its own [read the template's own lines,
which are `[Unit]`,
`[Service]`,
`ExecStart=`,
`SyslogIdentifier=`,
`StateDirectory=`,
`Restart=`,
`KillMode=`,
`TimeoutStopSec=` and comments only].

Which session the service sits in is stated nowhere this round read.
The unit has no `Slice=` and no session setting,
and neither manual states that a service gets a session of its own,
so that fact is in "What nobody measured",
as the correction of 2026-12-01T16:15:17-05:00 left it for this round
[read `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6024-6045`].

### The claim a removal takes, and what taking it over needs

A removal takes a numbered claim on the slot:
one file per generation,
published whole by one exclusive `link`,
naming its owner by process number,
birth identity and PID namespace,
and the newest generation is the claim [read `lock/single_owner_claim.rs:1-30`].
A forced act's child takes that claim over by rewriting the file it was handed,
and `take_claim_over` refuses when that file is no longer the newest generation,
when the claim has gone,
or when this process's own identity cannot be read [read `lock/single_owner_claim.rs:366-430`,
`lock/single_owner_claim_liveness.rs:130-155`].
The record such a child writes carries the moment it took the claim over,
so a second command's refusal names the wait rather than another command
[read `lock/single_owner_claim_liveness.rs:130-155`].

Nothing in that takeover asks what kind of process is taking it over:
it takes the claim file's folder,
the prefix,
the file,
and a moment,
and it needs the taker to know its own process number,
birth identity and PID namespace [read `take_claim_over`'s parameters,
`lock/single_owner_claim.rs:379-400`].
So every way below can carry the claim,
by the code's own shape [inferred from that signature;
no arm ran a takeover by anything but the fork child].

Two other facts every way meets:

- The order's own first step refuses a claim that its own live process holds,
  so a process that has just taken the claim over and then re-enters the order stops on it
  [read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1144-1145`].
  Every way below therefore has to run the order in a shape that skips that refusal,
  and that is a cost of the way and not of one of them.
- The slot's claim is not the repository's index lock.
  A commit in the same worktree can land while a removal holds the claim,
  because the two take different files [read `lock/single_owner_claim.rs:1-30` for the claim,
  and `landing/service_land_attempt_index_lock.rs:1-20` for the index lock].

### The seat round C3 merged, and the order's rule for who goes to a child

Round C3 merged one defaulted method on the seam's published trait,
`the_place_of_the_act_before_the_plan`,
asked over the same value the refusals before the clone leaves its slot are asked over,
answering either that the act goes on in this command,
or the line to print when the rest runs in a program of its own,
which is that seam's default method.
[read `foundation/the_holders_a_forced_removal_hands_over.rs:200-262`,
`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1129-1140`].
It builds no start.
Every way below plugs into that seat and changes no other shape of the order.

The order's rule for who goes to a child of the command's own session is wider than the never-end set:
a holder goes to the child when it is either protected
(the command,
its session leader,
every ancestor of it) or spared as the requester's own unit
(a task the kernel lists in the requester's unit,
a task of a control group below it,
or a task of the control group the command's own line prints)
[read `worktree_clone_forced_removal/the_never_end_set.rs:152-172` and `:153-170`,
`worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:405-425`].
A holder above the requester's unit,
the account's own manager and the machine's first process are refused in the command and in the child alike
[read `worktree_clone_forced_removal/the_never_end_set.rs:296-400`,
`worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:105-140`].

### The child the removal forks after the plan, and what it owes

After the plan the removal forks a child that starts its own session,
changes to a directory outside the clone,
ignores `SIGHUP`,
takes the claim over,
records itself as the requester,
rereads the plan,
makes the act,
then files its answer and its lines where the account owns the folder
[read `worktree_clone_forced_removal/the_detached_child.rs:1-64` and `:660-770`].
The parent waits for one line under a bound and reads the session the child started
[read `worktree_clone_forced_removal/the_detached_child.rs:556-620`].

What it owes is in its own module doc,
and this page quotes it whole because every way below meets it:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_forced_removal/the_detached_child.rs:62-64 -->
```rust
//!  A round that can make the child an `execve` of the wrapper owes that change;
//!  until then the four calls below are the async-signal-safe ones the page allows and the act
//!  after them is the risk the crate already carries.
```

The obligation it names is `fork(2)`'s,
quoted in the same doc block:

<!-- quote-block: package/git-policy/cli/src/native/worktree_clone_forced_removal/the_detached_child.rs:57-58 -->
```rust
//!  `fork(2)` says that after a fork in a multithreaded program "the child can safely call only
//!  async-signal-safe functions ... until such time as it calls execve(2)",
```

### The rule on self-invocation, in its own words

<!-- quote-block: doc/planning/cli-git-no-self-invocation.md:36-41 -->
```text
"We should never invoke ourselves recursively.
That's bad design.
Audit,
remove,
and
ban that design aggressively."
```

The rule as built is "The wrapper never starts its own executable,
whether as a child,
as a Git hook command or `-c` argument,
as a shim it writes,
or through dispatch on the name it was started as (`argv[0]`),
with one exception the owner answered on 2026-11-24":
the installed ZED history event's own file name selects the ZFS route's clone-mount sweep and the modes' own
`--help` and `--version`,
"and nothing else" [read `doc/planning/cli-git-no-self-invocation.md:49-64`].

The mechanical bans are `clippy.toml`'s ban on `std::env::current_exe`
and a scan of the release source for the running executable's path,
`argv[0]` reads,
shell text,
hook definitions,
management words passed to a process,
and `Command::new` on the wrapper's own path [read `doc/planning/cli-git-no-self-invocation.md:1504-1523`].
The scan's own rules and their reasons are `own-executable`,
`argv0-dispatch`,
`argv-vector-read`,
`shell-text`,
`hook-command`,
`management-word` and `spawn-own-executable` [read `source_guard/no_self_invocation_rules_tests.rs:14-107`],
with four allow-list rows,
each naming a file and why nothing is started from it [read `source_guard/no_self_invocation_rules_tests.rs:116-150`].

The exception of 2026-11-24 is a start-*name* exception and nothing more:
its answer is "Lift it for the ZED hook only (Recommended)".
Its consequences begin with the words "Only the zedlet's file name,"
and go on "selects a root mode,
compared as the whole last path component".
[read `doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md:40-50`].

### What the rule against a wrapper starting itself protects against

The rule's own record gives what it was written for.
Release 0.5.26 on 2026-11-03 ran itself as the real Git,
and "each copy did the same,
a chain of wrapper processes,
each one the child of the one above it and each command line longer than its parent's" [read `doc/planning/cli-git-no-self-invocation.md:495-508`],
and the same passage ends "It reached the 100 tasks its control group allowed" [read the same range],
under the heading "The wrapper never starts itself as Git (2026-11-03T10:49:47-05:00)"].
The trigger was a launcher file that led back to the wrapper:
`.cache/cli-git-bin/git` was a link to the toolchain launcher,
and a launch record beside it named the real wrapper [read `doc/planning/cli-git-no-self-invocation.md:509-521`].

A second incident,
of another program this account owns,
is the shadows':
two `search-shadow` copies at different paths each picked the other as the real `grep` and replaced itself with it,
and a test hung "for more than twelve minutes"
[read `doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md:28-38`,
under the heading "Symptom"].
The owner's rule stands at that file's head in the same words this page quotes [read the same file,
`:19-26`].

So what the rule protects against is a program that finds a path naming itself,
starts it,
and gives the copy the same reasons to start the next one,
with nothing but a control group's task limit to end the chain.
The record also says the ban costs nothing a person needs:
"There are clean ways to have extensive explanatory error messages even with the ban."
and "we don't have to use any shell!"
[read `doc/planning/cli-git-no-self-invocation.md:40-45`].

A start shape is kept out of that hazard by two things together:
a way to name the file to start that cannot name another release's file or a file that is gone,
and a guard that refuses a second start from the copy.
The scan's own reason for banning the first step says what that step leads to:
the running executable's path is banned because it is "the first step of starting the wrapper again"
[read `source_guard/no_self_invocation_rules_tests.rs:14-19`].

No decision on record allows the wrapper to start its own executable.
The one exception,
of 2026-11-24,
is a start-name exception:
ZED starts the wrapper by the zedlet's file name and the wrapper starts nothing [read `doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md:21-50`,
and `doc/planning/cli-git-no-self-invocation.md:49-64`].
The commit service's own unit names the wrapper's path and its mode words,
and the record classifies that as identification,
because "the wrapper writes the path into a file the user's service manager reads,
and starts nothing;
the manager starts the service" [read `doc/planning/cli-git-no-self-invocation.md:139-157`].

The rule has been kept,
narrowly excepted or stated again on four occasions the records show:
2026-11-03,
when it was broken and then written [read `doc/planning/cli-git-no-self-invocation.md:495-508`];
2026-11-24,
when the ZED hook's file name was excepted and nothing else [read `doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md:21-50`];
the same day,
when the owner answered "Never (Recommended)" to the wrapper's own program as `SSH_ASKPASS` and as `GIT_SSH_COMMAND`
[read `doc/decision/cli-git-typed-network-command-next-step-at-a-new-host-key.md:43-57`];
and 2026-12-01,
when the owner took no option of the three put,
with the rule remaining as it is
[read `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5984-6045`].

### The owner's decisions, counted the same way for every way

Four recorded owner decisions bear on the carrier,
and every way is counted against the same four,
whether it would have to break one,
be excepted from one,
or leave it as it is.
A way that needs one changed is not thereby ranked lower:
what a way delivers is what ranks it,
and a decision it needs changed is a cost it states.

#### The four decisions, with their records

- The wrapper never starts its own executable,
  whether as a child,
  as a Git hook command or `-c` argument,
  as a shim it writes,
  or through dispatch on the name it was started as,
  "with one exception the owner answered on 2026-11-24":
  the installed ZED history event's own file name and nothing else
  [read `doc/planning/cli-git-no-self-invocation.md:47-64`,
  and `doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md:21-50`].
  The owner stated it on 2026-11-03,
  excepted one start name on 2026-11-24,
  answered "Never (Recommended)" the same day to the wrapper's own program as `SSH_ASKPASS` and as `GIT_SSH_COMMAND`
  [read `doc/decision/cli-git-typed-network-command-next-step-at-a-new-host-key.md:43-57`],
  and on 2026-12-01 took no option of the three put to it,
  the rule standing as it is
  [read `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5984-6045`].
  "What the rule against a wrapper starting itself protects against" gives what the rule is for.
- The release ships one program:
  "Bazel doesn't need to distribute as 2 bins."
  (owner,
  2026-11-04),
  so the service is a mode of the wrapper's executable and not a second one [read `service/service_main.rs:1-12`,
  and `package/git-policy/cli/README.md:10612-10613`,
  "which is the only `[[bin]]` the crate declares"].
- systemd is no hard dependency:
  "Remove systemd as a hard dependency.
  Bazel doesn't need it.",
  then "Progressively enhance.",
  read by that record as "the base is the wrapper whole with no manager;
  where a manager is present the wrapper may use it to do better,
  never as a condition"
  [read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:84-92`
  and `:132-147`].
  What the built service does to that base is stated in "What a command does when nothing answers,
  and on an account with no service manager":
  a commit on Linux already needs a user manager,
  and whether the base still holds for the service is the owner's to say.
- A forced request's authority lasts only while its writer lives:
  the handler "ends processes only while the very command that asked is still running,
  checked by its process identity before every signal and every unmount"
  [read `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:188-194`].
  Every way but the person's next command makes a process other than the command the requester,
  so every one of them reads this rule as binding the requester the claim names,
  and no record says in so many words that the requester may be a process the person's command did not start.

#### What each way needs, and whether it has the self-start hazard

- Way A,
  the commit service carries the rest:
  the first decision is kept,
  because the manager starts the service and the wrapper starts nothing [read `service/service_provision.rs:9-15`];
  the second is kept;
  the third needs the way paired with a base carrier,
  since a removal carried by a unit is a condition and not an enhancement;
  the fourth needs the reading above.
  It has no self-start hazard:
  no path naming the wrapper is started by the wrapper,
  and the manager starts the service from the unit the wrapper provisioned.
- Way B,
  the wrapper starts its own executable once more:
  the first decision needs a second exception of a kind no record has granted,
  because the 2026-11-24 exception lets ZED start the wrapper and never lets the wrapper start itself;
  the second,
  third and fourth are kept.
  It has the hazard unless two things are built together:
  a way to name the file to start that cannot name another release's file or a file that is gone,
  and a guard that refuses a second start from the copy.
- Way C,
  a second installed program carries the rest:
  the first decision is kept,
  the second needs changing,
  and the third and fourth are kept.
  It has no self-start hazard:
  the file started is not the wrapper's executable,
  though a launcher that led back to the wrapper would recreate it,
  which is way I.
- Way D,
  a fork with no exec:
  all four are kept as recorded,
  and the fourth is the one the fork child is built for:
  it is the requester and it is alive until the act's last step
  [read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:805-816`].
  It has no self-start hazard:
  nothing is started.
- Way E,
  a transient unit of the account's manager:
  the first decision's status is open and not decided,
  because the unit text would name the wrapper's path and a management word,
  and the nearest recorded classification calls a path in a file the manager reads identification that starts nothing
  [read `doc/planning/cli-git-no-self-invocation.md:139-157`],
  while the scan's `management-word` row is about passing those words to a process
  [read `source_guard/no_self_invocation_rules_tests.rs:73-88`];
  the second is kept,
  the third needs the way paired with a base carrier,
  and the fourth needs the reading above.
  Its hazard is the one B has if the word counts as the wrapper starting itself,
  and it is kept out by the same two things.
- Way F,
  the person's next command:
  all four are kept,
  and it starts nothing.
- Way G,
  the fork before the command's first runtime:
  as way D,
  and it has the same absence of the self-start hazard.
- Way H,
  the root handler carries the rest:
  the first,
  second and third decisions are kept,
  and the fourth is broken:
  a request that outlives the command that wrote it is the one thing that rule exists to prevent
  [read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:2081-2090`,
  and `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:188-194`].
  It has no self-start hazard:
  root starts the handler and the wrapper starts nothing.
- Way I,
  the toolchain launcher starts the wrapper:
  the first decision is broken in the shape the 0.5.26 chain had,
  a launcher file that leads back to the wrapper [read `doc/planning/cli-git-no-self-invocation.md:509-521`];
  the second,
  third and fourth are kept.
  It has that hazard by construction.
- Way J,
  the command stays in place and ignores the hang-up:
  all four are kept,
  and it starts nothing.
- Way K,
  the service where it answers and a base carrier elsewhere:
  the first and second are kept,
  the third is satisfied by its shape,
  which is the owner's own sentence,
  and the fourth is the reading above.
  It has no self-start hazard.

## The ways worth weighing

Six ways are laid out here.
The first four are the three the owner was offered and the one the owner pointed at;
the fifth and the sixth are the widening the repository's rule on options asks for
(`AGENTS.md` rule `YKZ`,
"each program and service the repository already runs,
an unconstrained resource").
Five more follow in "The ways this revision added",
which the gate read of 2026-12-01 named as left out,
and each of the eleven has the same subsections,
so a reader can compare them in the same order.

One note holds for every way,
stated once:
the command holds the slot's claim when it hands the rest on,
and the carrier takes that claim over,
so the state a kill leaves is the state the claim's own rule already recovers from
[read `lock/single_owner_claim.rs:1-30`,
`doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2304-2312`].

### Way A: the commit service carries the rest, asked by a message of its own

#### Which worktree's service, because the answer changes everything

The service is one per worktree and each instance refuses a message about another worktree's Git directory
[read `service/service_server_connection_handling_whose_message_it_is.rs:1-12` and `:48-62`].
So the way has two shapes,
and they are not the same way.

- A1,
  the service of the slot being removed.
  Its instance is the worktree whose clone is about to be destroyed,
  so the message passes the instance check without the filesystem read that check costs for another directory
  [read `service/service_server_connection_handling_whose_message_it_is.rs:48-62`,
  "A request that names this worktree's own Git directory exactly is this instance's without that ask"].
  Its cost is its lifetime:
  the removal's last step removes the worktree's Git directory,
  and within sixty seconds the service stops its own socket and ends [read `OWN_WORKTREE_CHECK`,
  `service/service_server_batch_and_idle_limits.rs:109-109`,
  `service/service_server_own_worktree_question.rs:1-22`].
  The journal is not removed at that moment by the service itself:
  "A service that stops its own socket never removes its own journal,
  because it is still one of that journal's writers",
  and it "keeps the note and the socket file instead,
  so the sweep that asks the manager whether its service is gone removes the journal once that is over"
  [read `service/service_units_of_removed_worktrees.rs:47-52`].
  So the record of how the removal came out is removed later,
  by the sweep,
  once the manager reports the service gone,
  and the answer still needs a home that does not depend on it.
  And the instance may not exist at all:
  a worktree whose commits never needed the service has no unit,
  and provisioning one is what a commit does [read `service/service_provision.rs:1-8`].
  So this way's command would have to provision the socket itself,
  which is pointing the program link,
  writing two runtime unit files and asking the manager for the socket,
  on a path where the wrapper has never needed a unit of any worktree.
- A2,
  the service of another worktree of the same repository,
  most naturally the main checkout's.
  Its units and its journal outlive the removal,
  so the answer survives.
  Its cost is the rule it breaks:
  the message would have to be allowed about another worktree,
  which is the one check that keeps one service per worktree meaningful
  [read `service/service_server_connection_handling_whose_message_it_is.rs:1-12`].
  It is also not a holder of the slot's clone,
  because its Git runs in the main checkout [read the list of what the service holds,
  "What the service keeps open or holds inside a worktree it serves"].

This page weighs A1,
because A2 needs a decision of its own about that check,
and the owner has not been asked for one.

#### How it works

The command builds one more `ClientMessage`,
say `Removal`,
naming the slot,
the clone's dataset,
the claim file and its prefix,
the namespace the command is in as the kernel prints it,
the moment,
and the two forces.
It sends it on the slot's service socket.
The service takes the slot's claim over before it answers,
answers one line that says it has,
and then makes the rest in its own process:
it reads the path holders of the namespace the message names,
weighs them,
ends what it may,
asks the handler for the unmount,
verifies the answer,
writes the plan,
asks the act,
makes the destroys,
settles and gives the claim back.

This needs a protocol version above 12,
because a service of version 12 refuses a message it does not know [read `PROTOCOL_VERSION`'s own doc,
`service/service_protocol_messages_and_name_checks.rs:28-50`].

#### Which process takes the claim over, and how the command knows

The service does,
with its own process number,
birth identity and PID namespace,
through `take_claim_over` [read `lock/single_owner_claim.rs:379-430`].
The command knows because the service's answer arrives on the connection the command opened,
which is how a commit learns its request was admitted [read `ServiceMessage::Position` and `Landed`,
`service/service_protocol_messages_and_name_checks.rs:607-623`].
A service that takes the claim and then answers nothing leaves the command waiting under the client's own bounds,
which end the wait and name the failure [read `service/service_client_settings_and_watches.rs` for the bounds,
`service/service_client_reach_service.rs:100-180` for the retirement path].

#### What ends the holders, and in which process

The service process,
in place.
That is not today's shape,
and the spared-unit rule cuts the other way from the first revision of this page.
The act hands a holder of the requester's own unit to a child of its own session,
and the arm the crate root builds answers the endings through `before_the_removal_acts`
[read `foundation/the_holders_a_forced_removal_hands_over.rs:259`,
`worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:405-425`].
The requester's own unit is the half that is spared in the command and handed to the detached child
[read `worktree_clone_forced_removal/the_never_end_set.rs:152-172` and `:296-400`,
`worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:105-140`].
A service that carries the rest is the requester of its own order,
so the spared half is the service's own unit,
which is the service and every Git it starts,
a push among them [read `landing/service_work_git_handlers.rs:234-240`],
and the child the act detaches ends that half "where a read shows the task holds the clone"
[read `worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:78-90`].
For a service whose own Git child holds the clone,
that means the carrier ends its own branch write,
which the owner refused for a commit:
"Never cut a branch write (Recommended)" [read `service/service_busy.rs:1-25`].
The unit that asked,
which is the command's own,
then sits outside the spared half,
so a holder in it is one the act may end,
and that is what a removal of the command's own shell needs.
So what this way must decide is not an ancestry the command holds but a rule about the service's own children:
which of them a carrier may end,
and whether a landing or a push in flight is refused instead.
No record decides it.

#### What the command prints, and with which status

One line naming the service it handed the removal to,
the unit,
and the record the answer is filed in,
then exit `1`,
which is the status this build gives a removal it handed on [read `REFUSED_EXIT_CODE`,
`subvolume/subvolume_command.rs:78-81`,
`doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2197-2205`].
The words are round C4's to propose
[read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:2284-2318`].

#### What a later command reads

The service's answer,
in a file the removal's own record home names,
and the reader is round C7's for every way and not this way's alone:
that round builds "a reader that tells a person how a removal handed on before its plan came out",
from "a small record the command writes before it hands on,
keyed by the slot's name"
[read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1403-1414`].
The child's answer is filed in the wrapper's record home today,
not in the service's journal [read `worktree_clone_forced_removal/the_detached_child.rs:745-770`,
`foundation/the_holders_a_forced_removal_hands_over.rs:316-336` for the two files' own doc],
and the service runs as the same account with no filesystem sandboxing in its unit
[read `service/service_units/monochromatic-git-policy-cli@.service`,
which sets no `ProtectHome=`,
no `ProtectSystem=` and no `ReadWritePaths=`],
so it can file the same two files the child files.
A1's extra is that the answer must be filed by a process other than the one the person's command started,
which nothing here shows to be hard.

#### What happens when the carrier is not there

- Nothing listening:
  the command first makes the socket exist the way a first commit does,
  which is the provisioning described in "Which worktree's service,
  because the answer changes everything",
  then asks the manager for the instance and waits [read `service/service_client_reach_service.rs:1-80`,
  `service/service_provision.rs:1-8`].
  A2's instance is equally unprovisioned when the main checkout's commits have never needed one,
  so this is not a cost of A1 alone.
- No service manager:
  the sentence is "no service manager could be asked about this worktree's commit service,
  so nothing started it" [read `landing/service_messages_of_a_start_that_was_asked_and_did_not_come.rs:58`],
  and a commit there "changes nothing and ends with exit `1`" [read `package/git-policy/cli/SPEC.md:21881-21889`].
  A removal would inherit exactly that,
  which is the third decision's base and not a settled ground:
  a commit already needs a manager on Linux (see "The owner's decisions,
  counted the same way for every way"),
  so what this way adds is a second path that needs one.
- A manager that goes while the removal runs:
  with lingering off,
  the account's manager stops after `UserStopDelaySec`,
  "ten seconds by default,
  `man logind.conf`",
  once the last login session ends,
  "which is exactly what this route does by ending that session",
  and a transient unit it started is stopped with it
  [read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:889-898`].
  The commit service is a unit of that same manager,
  so a removal whose holder is the last login session of an account without lingering
  can lose its carrier about ten seconds after that session ends.
  Whether lingering is on at the owner's machines is one `loginctl` read and it was not made;
  "What nobody measured" lists it.
- A service of another release:
  it is asked to retire,
  and a service still there at the bound is ended once and waited for again
  [read `service/service_client_reach_service.rs:100-180`].
  A service whose protocol version is greater than this build's cannot be asked at all:
  the client answers `NoCommonVersion` and ends the command [read `service/service_client_reach_service.rs:163-166`,
  against `service/service_client.rs:12-20`].
  That is the older wrapper meeting a newer service,
  which is a downgrade or two checkouts at two releases,
  and not an upgrade:
  after an upgrade the new wrapper meets the older service and retires it.
- A service that is busy:
  the service has one landing thread,
  and a branch write is never cut [read `service/service_busy.rs:1-25`].
  A removal message that runs on that thread waits behind a stuck branch write until its own ceiling;
  one that runs on a connection thread races the landing.
  Either choice is new work in the service's own design.
- A service restarted in the middle:
  `Restart=on-failure` starts it again [read the unit template],
  the claim names a process that has gone,
  and the next command takes the claim over under the claim's own rule [read `lock/single_owner_claim.rs:1-30`].
  The answer's file may be half-written,
  which is the state the child's own two files already have rules for
  [read `worktree_clone_forced_removal/the_detached_child.rs:745-770`].
- A service the manager stops:
  `KillMode=mixed` signals the service alone and the manager kills what is left when `TimeoutStopSec=` has passed
  [read the unit template's own comment on those two lines].
  So a removal carried there would have to finish inside the unit's own stop bounds,
  and those bounds are the commit's today:
  `TimeoutStopSec=` is written from the service's last-resort alarm and a grace
  [read `service/service_provision_host_and_manager.rs:86-95`,
  `STOP_TIMEOUT_SECONDS`].
  Whether a whole removal fits inside them is unmeasured,
  and a removal that does not fit would be ended by the manager where the code's own carrier ends only by its own
  choice,
  which is the outcome the owner's "Never cut a branch write" answer refuses for a commit
  [read `service/service_busy.rs:1-25` for that answer's words].

#### Whether the carrier can be a holder, or inside the never-end set

It can be a holder,
by its Git children and only while one runs [read the list of what the service holds,
"What the service keeps open or holds inside a worktree it serves"].
For A1 the service is the worktree's own,
so its journal and its socket are the instance's own records and not the clone's.
It is inside its own never-end set,
because it is the requester,
and its unit is the unit the rule spares [read `worktree_clone_forced_removal/the_never_end_set.rs:152-172`].

#### What is stored for good

A protocol version above 12,
one more `ClientMessage` and its answers,
the claim's record with the moment the service took it over,
and the answer's file.
Under A1 the service's journal is removed later,
by the sweep that asks the manager whether the service is gone [read `service/service_units_of_removed_worktrees.rs:47-52`],
so the answer must not be kept there.

#### What it gives up

- The third decision's base as a condition:
  an account with no service manager cannot carry a removal this way at all,
  so this way has to stand beside a base carrier,
  which is what the owner's own sentence describes and what way K is.
- The manager's lifetime:
  the carrier's stop is decided outside the removal by `TimeoutStopSec=`,
  by `KillMode=mixed` and,
  on an account without lingering,
  by the end of the last login session.
- A rule about the service's own children:
  a carrier that is the requester ends the tasks of its own unit that hold the clone,
  a landing or a push among them,
  and no record decides what it may end there.
- New work in a service that has never unmounted a dataset,
  asked a handler for anything,
  written a destruction plan or destroyed a clone.
- The older wrapper that meets a newer service answers `NoCommonVersion` and stops,
  which the other ways do not.

#### What it has in common with issue 6805's open question

Issue 6805 is open on the owner's decision between two ways of answering one question:
whether a command asks the service what it holds with a message of its own,
or says only what that command can prove.
Its round took the second way and left the first to the owner,
costing it as "a new client message and its answer,
a service that must hold the values for a repository no round has looked at yet,
and a command reaching the service on every command that meets such a record" [read the issue's body and its comment,
kept beside this page as `cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/issue-6805-and-its-comment-2026-12-01.txt`].
The built reading is named `reading_in_the_service`,
and the command's reading `reading_in_a_command` [read `package/git-policy/cli/SPEC.md:18830-18836`,
the passage that names both].

What a message that hands a removal on has in common with that one:

- Both add a client message and its answer to a protocol that carries a version both sides compare,
  so both raise `PROTOCOL_VERSION`.
- Both make a command reach the service on a path that does not reach it today:
  one on a command that meets a push record,
  one on a removal that meets a holder it may not end.
- Both need the service to hold something no round has looked at yet:
  there,
  the push programs of a repository the service has not drained;
  here,
  the claim and the removal's own state.
- Both put a second question of authority in one place:
  there,
  whose memory decides;
  here,
  whose unit may end what.
- Both are refused whole by a service of another release,
  where the code's own way meets no such release.

What differs is what a wrong answer costs:
a wrong answer there leaves a push waiting,
and a wrong answer here is a removal that half happened.

#### Example

One slot,
three holders,
and a slot's service that is running because a commit in that worktree needed it.
The case the page opens with is the one shown here:
the shell the command is typed in stands in the clone.

```sh
# terminal one, in the checkout's root: its shell stands in the clone
cd .claude/worktrees/one
# and the same shell runs a build job beside it
( cd .claude/worktrees/one && exec make -j4 ) &
# terminal two, in the checkout's root
git worktree remove --force --force .claude/worktrees/one
```

In order:
terminal two takes the claim and reads the three holders
(terminal one's shell,
the build job,
and its own process),
weighs them,
sends its `Removal` message on the socket of `.claude/worktrees/one`'s service,
prints one line naming that service and the record,
and exits `1`.
The manager starts the service if nothing was listening.
The service takes the claim over,
reads the same three holders in the namespace the message names,
ends the build job and terminal one's shell,
asks the handler for the unmount,
writes the plan,
asks the act,
destroys the clone,
settles,
writes its answer,
and gives the claim back.
Terminal one's window is gone before the unmount is asked;
terminal two's output ended at the hand-over line and its exit was `1`.
A later command in any worktree prints the service's answer once,
through round C7's reader.

#### Which recorded owner decision it needs changed or excepted

The rule on self-invocation allows this way completely:
the wrapper starts no executable of its own,
and the process that acts is the one the manager starts from a unit the wrapper provisioned
[read `service/service_provision.rs:1-8`,
`package/git-policy/cli/README.md:10600-10611`].
No allow-list row of the scan is needed [read `source_guard/no_self_invocation_rules_tests.rs:116-150`].

The one-executable decision allows it too:
no second program is installed.

The decision that systemd is no hard dependency allows it only as an enhancement,
since a carrier that exists only where a manager runs is a condition
[read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:137-147`].
So this way is way K's enhancement and never a base on its own.

The duration rule is the one this way makes a question of:
the handler's authority is "only while the very command that asked is still running",
checked by process identity [read `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:188-194`],
and here the requester the claim names is the service.
The claim a carrier takes over is the requester's record [read `lock/single_owner_claim.rs:1-30`],
so the way needs the owner to say that the requester may be a process the person's command did not start.

The four records behind these sentences are quoted under "The owner's decisions,
counted the same way for every way".

No decision exists for:
the message of its own,
the protocol version above 12,
the answer's home,
a destructive act in the service,
and the rule for which of the service's own children a carrier may end.

### Way B: one more exception to the rule, and the command starts its own executable

#### How it works

The command makes a pipe,
forks,
and the child execs the wrapper's own executable with a hidden word and the slot,
the two forces,
the claim file and its prefix,
the namespace,
and the caller's recorded identity.
The child keeps the command's mount namespace,
because an `execve` replaces the image and only `setns` changes a mount namespace [read `man 2 setns`,
"Reassociating with specific namespace types",
quoted in the evidence folder beside this page,
`cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-manual-sentences-this-page-quotes-2026-12-01.txt`].
The pipe's writing end survives the exec,
the new process writes one line once it holds the claim,
and the command reads that line under the bound the fork child's line is read under today
[read `worktree_clone_forced_removal/the_detached_child.rs:556-620`].

The new mode takes the claim over,
starts its own session,
changes to a directory outside the clone,
ignores `SIGHUP`,
records itself as the requester,
and makes the rest in the order the removal's own command makes it,
in a shape that skips the order's own-claim refusal
[read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1144-1145`].

How the file to start is named is undecided,
and it is the whole of this way's second cost.
`clippy.toml` bans the running executable's own path,
"a remaining use must be identification only and say so in an allow with a justification"
[read `package/git-policy/cli/clippy.toml:20`],
and the scan's allow-list row for the one such use says why it stays:
"identification only:
the path is excluded from the search for the real Git,
and nothing is started from it" [read `source_guard/no_self_invocation_rules_tests.rs:129-134`].
So the way cannot take the path from that call,
and the other answers name the install through the program link,
which "Any wrapper program may move" [read `package/git-policy/cli/README.md:10760-10761`],
or through the launcher record,
which is absent in some checkouts:
"a checkout whose launcher folder no install filled,
a bare repository and a Git directory elsewhere say nothing" [read `package/git-policy/cli/README.md:10772-10779`].
Whether the start uses a path or a held descriptor decides
whether it can meet another release or nothing at all.

The word is the round C3 section's own design:
"a pre-plan process made by starting the wrapper again,
with a hidden word naming the slot,
the forces and the caller's recorded identity",
appearing "in no help text and no completion list"
[read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1045-1080`
and `:1108-1112`].

#### Which process takes the claim over, and how the command knows

The exec'd process,
through `take_claim_over`,
and the command knows by the one line on the pipe.
A process that dies before writing it leaves the command's wait to end at its bound and answer the refusal
the bound already has [read `worktree_clone_forced_removal/the_detached_child.rs:596-620`].

#### What ends the holders, and in which process

The exec'd process,
in place,
with the same widening a fork child gets:
it is in the command's own unit,
so the requester-unit half of the never-end set is spared by the command and must be answered by the carrier
[read `worktree_clone_forced_removal/the_never_end_set.rs:152-172`,
`worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:105-140`].
Because it has left the session and its parent is the command,
ending the shell that typed the command does not end it [read the guest arms,
`doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:1566-1589`].
It does not leave the command's control group,
though:
`setsid` and `chdir` are what the child does,
and no call moves a control group [read `worktree_clone_forced_removal/the_detached_child.rs:649-700`],
so a kill that reaches the command's group reaches the carrier too,
and one such kill is on record (see "Whether the carrier can be a holder,
or inside the never-end set").

#### What the command prints, and with which status

The line round C4 proposes,
with the new process's number,
session and group,
the record's path and the status,
then exit `1` [read `REFUSED_EXIT_CODE`,
`subvolume/subvolume_command.rs:78-81`,
`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:2284-2318`].

#### What a later command reads

The carrier's answer and its lines,
filed where the child files them today:
the wrapper's own record home,
which the account owns [read `worktree_clone_forced_removal/the_detached_child.rs:745-770`,
`foundation/the_holders_a_forced_removal_hands_over.rs:316-336`].
The reader is round C7's for every way and not this way's alone
[read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1403-1414`],
so what this way adds is a writer,
which it does not have to add either.

#### What happens when the carrier is not there

- No service listening:
  this way asks no service and no manager,
  so nothing of that state reaches it.
- No service manager:
  nothing of that state reaches it either.
  This is one of the ways the owner's base sentence allows unconditionally.
- Another release,
  or no file:
  the start can meet a file that is gone or a file of another release,
  for the reasons the section on naming the file gives,
  and the command then answers a refusal where nothing else in it failed.
  That is the same failure way C has,
  and this page's first revision was wrong to say it could not be this way.
- Busy:
  nothing else runs it,
  so it is never busy in the sense the service means.
- Restarted in the middle:
  nothing restarts it.
  A crash leaves the claim naming a gone process,
  which the next command takes over [read `lock/single_owner_claim.rs:1-30`].

#### Whether the carrier can be a holder, or inside the never-end set

It can be a holder if the fork happens before it changes its directory,
which the order puts before the line and the act [read `worktree_clone_forced_removal/the_detached_child.rs:660-700`].
It is the requester,
so its own record and its own unit are the spared set,
which is what its in-place endings have to answer.
It shares the command's control group,
and a kill of that group is on record:
a Claude Code session's whole scope was killed by `systemd-oomd`,
"all accounted to one cgroup,
because a shell's children inherit its cgroup and nothing moved them out"
[read `doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md:69-86`],
and every Bash command of an agent shares one `claude-code-bash` group [read `CLAUDE.md:103-118`].
A kill in the middle of a removal leaves the claim and the plan the next command recovers from
[read `lock/single_owner_claim.rs:1-30`],
so what it costs is the removal's work and not its state.

#### What is stored for good

The hidden word in the wrapper's own argument grammar,
one more row in the source scan for the file that starts the process,
a guard that refuses a second start from the copy,
and one line and one exit status per hand-over.

#### What it gives up

- The first decision,
  in a way no exception on record has:
  this would be the first time the wrapper starts its own executable,
  where the 2026-11-24 exception lets ZED start the wrapper by a file name and the wrapper starts nothing.
  It is not a second exception of the kind the first one is;
  it is the first exception to the rule's first clause,
  and the rule has been kept on four recorded occasions,
  as "What the rule against a wrapper starting itself protects against" lists.
- The identification meaning of the one allow-list row that names the running executable's path:
  that row says "nothing is started from it",
  and this way starts from a path of that kind,
  so the row's reason has to be rewritten and a new row added for the file that starts the copy.
- The hazard the rule exists for,
  unless the guard and the way of naming the file are both built and both hold.
- A refusal the command answers when the file moved or belongs to another release,
  which way D does not have.
- The command's control group,
  shared with the carrier.
- The order's own-claim refusal,
  worked around in a second process that is not the fork child.

#### Example

The same slot and the same holders as way A's example,
with the shell typed in standing in the clone.
The command takes the claim,
reads the three holders,
forks,
execs itself with the hidden word,
waits for the line,
prints the line naming the new process,
and exits `1`.
The new process starts its own session,
takes the claim over,
reads again in the same namespace,
ends the build job and the shell,
asks the handler for the unmount,
writes the plan,
asks the act,
destroys the clone,
settles,
files its answer,
and ends.
The shell's window is gone before the unmount is asked;
the second terminal's window shows the hand-over line,
and its prompt returns with status `1`.
If the installed file moved between the command's read and the exec,
the start fails and the command answers a refusal naming the file it could not start.

#### Which recorded owner decision it needs changed or excepted

"What the rule against a wrapper starting itself protects against" and "The owner's decisions,
counted the same way for every way" hold the records' own words.

The rule on self-invocation forbids it as the rule stands:
"The wrapper never starts its own executable,
whether as a child,
as a Git hook command or `-c` argument,
as a shim it writes,
or through dispatch on the name it was started as (`argv[0]`)",
with one exception for the ZED hook's name and nothing else [read `doc/planning/cli-git-no-self-invocation.md:47-64`].
This way needs a decision that does not exist:
the first exception to that clause,
for this one start.
The owner was offered that exception on 2026-12-01,
chose none of the three ways,
and asked for the service instead,
so nothing is decided about the exception either way
[read `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6001-6045`].

The one-executable decision allows it,
because no second program is installed.

The decision that systemd is no hard dependency allows it without condition,
because no manager and no unit takes part
[read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:84-92`].

The duration rule needs the reading every carrier but way F needs:
the exec'd process is the requester the claim names and it is alive until the act's last step
[read `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:188-194`].

No decision exists for the hidden word beyond the round C3 section's design of it,
which the owner has not been asked to confirm
[read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1045-1080`].

### Way C: a helper program installed beside the wrapper

#### How it works

The same shape as way B,
with one difference that reaches the whole package:
the process that is started is a second program,
installed beside the wrapper and shipped with it,
not the wrapper's own executable.
The command makes a pipe,
forks,
execs the helper with the arguments way B's word carries,
waits for the one line,
prints the hand-over line,
and exits `1`.
The helper takes the claim over,
leaves the session,
and makes the rest.

The helper's own path has to be found without reading the running executable's path,
because `clippy.toml` bans that call [read `package/git-policy/cli/clippy.toml:20`,
`doc/planning/cli-git-no-self-invocation.md:1504-1523`].
How it is found is undecided,
and the first revision of this page said the question was answered when it is not.
The launcher record the install writes names the install,
which is the installed wrapper and not a neighbour file,
and it is absent where no install filled the launcher folder:
"a checkout whose launcher folder no install filled,
a bare repository and a Git directory elsewhere say nothing" [read `package/git-policy/cli/README.md:10772-10779`].
So the helper's path is a second open design question beside way B's.

#### Which process takes the claim over, and how the command knows

The helper,
through `take_claim_over`,
and the command knows by the one line on the pipe,
as in way B.

#### What ends the holders, and in which process

The helper process,
in place,
with the same requester-unit question as way B,
because the helper is in the command's own unit too.

#### What the command prints, and with which status

The same line as way B,
naming the helper's number,
session and group,
then exit `1`.

#### What a later command reads

The helper's answer and lines,
in the same pair of files way B writes,
which the account owns,
through round C7's reader [read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1403-1414`].

#### What happens when the carrier is not there

- No service listening,
  no service manager:
  nothing of those states reaches this way.
- No helper,
  or a helper of another release:
  the exec fails,
  and a helper of another release beside this wrapper is a broken install,
  because there is no protocol and no retirement to tell the two apart.
  The command must answer a refusal naming the file it could not start,
  and that failure is way B's too.
- Busy:
  nothing else runs it.
- Restarted in the middle:
  nothing restarts it.

#### Whether the carrier can be a holder, or inside the never-end set

As way B.
The helper changes to a directory outside the clone before it acts,
so it holds nothing by its working directory,
and it is the requester,
so its own unit is the spared half its in-place endings must answer.
It shares the command's control group as way B does [read `doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md:69-86`].

#### What is stored for good

A second installed program,
a second `[[bin]]` or a shipped file the archive carries,
its place in the install,
and the rule that the two are always shipped and installed together.

#### What it gives up

- The one-executable decision:
  the owner said "Bazel doesn't need to distribute as 2 bins.",
  and the README states the archive holds that one executable,
  "which is the only `[[bin]]` the crate declares" [read `package/git-policy/cli/README.md:10612-10613`,
  `service/service_main.rs:1-12` for the same decision's words].
- An install step of its own:
  an install through `mise` or `cargo install` installs the crate's binaries;
  a file that is neither would need a step of its own,
  and the repository says there is no install step to remember [read `service/service_provision.rs:16-18`].
- Two programs that age against each other:
  a helper of one release beside a wrapper of another is a state no protocol here names,
  and a missing helper refuses a removal where way D does not.
- The command's control group,
  shared with the carrier.

#### Example

The same slot and the same holders.
The command ends nothing,
forks,
execs the helper,
waits for the line,
prints it,
exits `1`.
The helper takes the claim over,
leaves the session,
reads the same three holders,
ends the build job and the shell,
asks for the unmount,
writes the plan,
asks the act,
destroys the clone,
settles,
files its answer,
and ends.
Everything a person sees is way B's,
and what differs is what the machine has installed.
After a partial upgrade the helper is missing and the command prints a refusal that names the file it could not start.

#### Which recorded owner decision it needs changed or excepted

The rule on self-invocation allows it:
the wrapper starts a program that is not its own executable,
so neither `own-executable` nor `spawn-own-executable` matches
[read `source_guard/no_self_invocation_rules_tests.rs:14-19` and `:90-107`].

The one-executable decision stands against it,
and that is the decision this way needs changed [read `service/service_main.rs:1-12`].

The decision that systemd is no hard dependency allows it without condition,
as way B's section says.

The duration rule needs the reading every carrier but way F needs
[read `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:188-194`].

No decision exists for the helper's own path and for the second shipped program.

### Way D: a fork with no exec, as the child after the plan is today

#### How it works

The command makes a pipe,
forks,
and the child does exactly what the child after the plan does today:
starts its own session,
changes to a directory outside the clone,
ignores `SIGHUP`,
takes the claim over,
writes the one session line,
records itself as the requester,
and then makes the rest instead of rereading a plan
[read `worktree_clone_forced_removal/the_detached_child.rs:1-64` and `:660-770`].
The parent reads the line under the bound and exits `1`.

This is the mechanism the owner chose on 2026-11-28.
The answer "Detach first (Recommended)" reads:
"after writing the destruction plan the wrapper forks;
the child starts its own session,
changes to a directory outside the clone,
ignores SIGHUP,
records itself as the requester and makes the act;
the parent exits",
and the design that asked it adds "No manager,
no lingering and no second holder of the authority"
[read `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1055-1075`,
and `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:110-114`].
The survival the answer rests on was measured:
"The child that ignored `SIGHUP` wrote its file and survived"
[read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:1566-1589`].
What the owner has not been asked is this way's use of that child before the plan instead of after it;
the design page's own record says the start-again shape was "adopted rather than asked" [read the same design page,
`:2661-2690`].

#### Which process takes the claim over, and how the command knows

The forked child,
through `take_claim_over`,
and the command knows by the one line,
exactly as it does after the plan today [read `worktree_clone_forced_removal/the_detached_child.rs:556-620`].

#### What ends the holders, and in which process

The forked child,
in place,
with the same requester-unit question as ways B and C,
and the same fact that ending the shell does not end it.

#### What the command prints, and with which status

The line round C4 proposes,
with the child's number,
session and group,
then exit `1`.

#### What a later command reads

The child's answer and lines,
in the same two files it writes after the plan today
[read `worktree_clone_forced_removal/the_detached_child.rs:745-770`],
through round C7's reader [read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1403-1414`].

#### What happens when the carrier is not there

- No service listening,
  no service manager,
  another release,
  busy:
  none of these states reaches this way.
- Restarted in the middle:
  nothing restarts it;
  a crash leaves the claim naming a gone process,
  which the next command takes over [read `lock/single_owner_claim.rs:1-30`].

#### Whether the carrier can be a holder, or inside the never-end set

It can be a holder if the fork happens before it changes its directory,
which the order puts before the line and the act [read `worktree_clone_forced_removal/the_detached_child.rs:660-700`].
It is the requester,
so its own unit is the spared half.
It shares the command's control group,
and a kill of that group is on record [read `doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md:69-86`,
`CLAUDE.md:103-118`],
so a removal carried this way can be killed with the command's own group,
and what that leaves is the state the claim recovers from.

#### What is stored for good

Nothing new:
the same two files,
the same claim record,
the same line.

#### What it gives up

- The second call site of the fork body,
  so the crate runs the same fork in two places.
- The hazard its own doc names,
  in a form nobody has produced:
  the child is a copy of a program that may have several threads,
  so until an `execve` it "can safely call only async-signal-safe functions",
  and this crate already carries that risk for the act after the plan
  [read `worktree_clone_forced_removal/the_detached_child.rs:57-64`].
  What the crate's own controls do is plant a stand-in for that fault and show the parent's bound answering it:
  "a held allocator lock or a slow flush cannot be produced on demand on this machine,
  so a control plants the wait that fault would cost"
  [read `worktree_clone_forced_removal/the_detached_child.rs:341-357`],
  and the fault the stand-in is for is "a child forked from a multi-threaded process may wait on a lock a thread of the parent held"
  [read `:366-372`].
  So no control shows a lock stopping a child,
  and the fault has never been produced.
  Whether the removal command is multithreaded at the moment it would fork is unmeasured:
  the process builds its multi-thread runtime lazily,
  once,
  on the first call that needs it [read `foundation/the_build_of_the_process_runtime.rs:1-20`,
  `foundation/lazy_runtime.rs:110-140`],
  and nothing here read whether the removal reaches the hand-over before that call.
  The page's first revision named a held allocator lock as the fault;
  glibc takes its arenas' locks around a fork in a threaded process
  (`__malloc_fork_lock_parent`,
  called from `__libc_fork`),
  so an allocator lock is the wrong name for it,
  and what remains is a lock any other part of the program holds.
- The command's control group,
  shared with the carrier.

#### Example

The same slot and the same holders as way A's example,
with the shell typed in standing in the clone.
The command takes the claim,
reads the three holders,
forks,
waits for the line,
prints it,
exits `1`.
The child starts its own session,
takes the claim over,
reads the same three holders,
ends the build job and the shell,
asks for the unmount,
writes the plan,
asks the act,
destroys the clone,
settles,
files its answer,
and ends.
The person sees way B's outcome,
and the machine runs a copied image instead of a fresh one.

#### Which recorded owner decision it needs changed or excepted

The rule on self-invocation allows it,
because no executable is started:
the child is the command's own copy,
and the rule's listed shapes are a child started from the executable,
a hook command,
a shim and a start-name dispatch [read `doc/planning/cli-git-no-self-invocation.md:47-64`].
The rule's own words do not reach a `fork`,
and the design page that adopted the start-again shape over a `fork` did so for the fork hazard and not for the rule
[read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2661-2690`].

The one-executable decision allows it:
no second program is installed.

The decision that systemd is no hard dependency allows it without condition,
and no unit takes part.

The duration rule is what the child is built for:
the child is the requester the claim names and it is alive until the act's last step
[read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:805-816`].

No decision is missing for it.
That is stated as a cost,
never as a reason to rank it higher:
what ranks a way here is what it delivers.

### Way E: a transient unit of the account's own service manager

The unmount page names this way and does not design it:
"One is starting the new program through the account's own service manager,
which the build's own reading of a manager-started command makes possible"
[read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2749-2756`].
It is laid out here because the rule on options asks for every process the repository already starts
(`AGENTS.md` rule `YKZ`).

#### How it works

The command asks the account's service manager for a unit of its own,
the way provisioning asks it to start a socket:
a transient unit through the manager's own interface,
naming the wrapper's program link and a hidden word with the slot,
the two forces and the claim,
and the namespace the command is in.
The manager forks the unit's main process outside the command's tree,
and the removal runs there.

#### Which process takes the claim over, and how the command knows

The unit's main process,
through `take_claim_over`.
How the command learns that it has is this way's weakest point:
a `Type=simple` unit is "considered the unit started immediately after the main service process has been forked off",
so the manager's answer says only that a process was forked,
not that it holds the claim [read `systemd.service(5)`'s `Type=simple` paragraph,
quoted in `cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-manual-sentences-this-page-quotes-2026-12-01.txt`].
A pipe does not survive the manager's own start,
so the command would have to poll a file the carrier writes,
or the unit would have to be `Type=notify`,
which the wrapper's program does not speak today.
The file it would poll is the claim itself:
the claim records the taker and the moment it took the claim over,
so a second command's refusal names the wait rather than another command
[read `lock/single_owner_claim_liveness.rs:130-155`,
`lock/single_owner_claim.rs:1-30`].
What that does not give the command is a signal that the carrier has begun,
which is what a pipe gives ways B,
C and D.

#### What ends the holders, and in which process

The unit's main process,
in place,
and its own unit is the spared half,
so the requester-unit question is answered in a process the manager started.
It ends the tasks of its own unit that hold the clone,
through the child the act detaches,
as way A's section on the spared-unit rule states
[read `worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:105-140`].

#### What the command prints, and with which status

The line round C4 proposes,
with the unit's name in place of a process number if the manager's answer names none,
then exit `1`.

#### What a later command reads

The carrier's answer and lines,
in the same pair of files the child writes,
if the carrier writes them there,
through round C7's reader [read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1403-1414`].

#### What happens when the carrier is not there

- No service manager:
  this way does not exist at all,
  and the removal has no carrier.
- A manager that answers slowly or refuses:
  the record's own reading says a defect of systemd is never a reason for a wrapper command to fail,
  to wait,
  or to tell a person to act
  [read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:16-30`].
- A manager that goes while the removal runs:
  as for way A,
  a transient unit is stopped with its manager on an account without lingering
  [read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:889-898`].
- The unit stopped:
  a transient unit is not restarted,
  and a stop ends the carrier mid-removal.
- A unit text the manager must re-read:
  a manager told about a new text re-reads every unit it holds,
  and "on 2026-11-12 one of those stalls ended a desktop session" [read `service/service_provision.rs:40-56`].
  A transient unit needs no unit file,
  which is the reason the record's own design preferred it,
  so this cost belongs to the shape that writes a unit text and not to the transient one
  [read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:124-131`].

#### Whether the carrier can be a holder, or inside the never-end set

Its working directory is the account's home,
because a user unit's default is that and this unit would set none [read `systemd.exec(5)`'s `WorkingDirectory=` entry,
quoted in `cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-manual-sentences-this-page-quotes-2026-12-01.txt`].
It holds the clone only through whatever Git it starts.
It is the requester,
so its own unit is the spared half.
It has a control group of its own,
which is the one thing it delivers that ways B,
C and D do not:
a kill of the command's group does not reach it
[read `doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md:69-86`].

#### What is stored for good

A unit the wrapper asks the manager for,
for something other than the commit service,
and the hidden word.
Whether the word is written into a unit text or passed as an argument to a transient unit is undecided,
and the first revision of this page treated the unit text as the shape.

#### What it gives up

- Everything way A gives up about a manager,
  including the end of the last login session on an account without lingering.
- Everything way B gives up about the rule,
  if the word counts as the wrapper starting itself,
  which no record answers.
- The pipe through which the command learns the claim was taken.
- A manager that must be there for the removal to have any carrier at all.

#### Example

The same slot and the same holders.
The command takes the claim,
reads the three holders,
asks the manager for the unit,
waits for the claim to name the carrier,
prints the line,
exits `1`.
The manager forks the carrier outside the command's tree;
the carrier takes the claim over,
reads the same three holders,
ends the build job and the shell,
asks for the unmount,
writes the plan,
asks the act,
destroys the clone,
settles,
files its answer,
and ends.
If the manager is not there,
nothing of this happens and the holders stand.

#### Which recorded owner decision it needs changed or excepted

The rule on self-invocation is open here and no record decides it:
the wrapper writes a unit text that names its own program,
which is what provisioning already does with `@SERVICE_BINARY@` and a link,
and the manager starts it.
The rule's words are "The wrapper never starts its own executable",
and the scan's row for starting one is `Command::new` on the wrapper's own path
[read `doc/planning/cli-git-no-self-invocation.md:47-64`,
`source_guard/no_self_invocation_rules_tests.rs:90-107`].
A unit text is neither,
and the record's nearest classification calls a path in a file the manager reads identification that starts nothing
[read `doc/planning/cli-git-no-self-invocation.md:139-157`].
The scan's `management-word` row is about passing the management words to a process
[read `source_guard/no_self_invocation_rules_tests.rs:80-88`],
so whether a word written into a unit text counts is a question no record answers,
and this page does not claim it does or does not.
What is decided is that this is not way B's exception:
way B's is a start of the wrapper's own executable by the wrapper,
and this one is a start by the manager.

The one-executable decision allows it:
no second program is installed.

The decision that systemd is no hard dependency allows it only as an enhancement,
and this way is a condition,
so it must stand beside a base carrier as way A must.

The duration rule needs the reading every carrier but way F needs
[read `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:188-194`].

No decision exists for:
the hidden word,
the file the command polls,
and a unit the wrapper asks for anything but the commit service.

### Way F: the person's next command, and the tool starts nothing

#### How it works

The command ends every holder it may end in place,
writes its refusals,
names each holder it may not end and what a person can do about it,
exits `1`,
and starts nothing.
The person closes that shell,
or ends that job,
and runs the same command again.
The second command takes the claim over under the claim's own rule,
finds no holder,
asks the unmount,
writes the plan,
asks the act,
and destroys the clone [read `lock/single_owner_claim.rs:1-30`,
`doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2084-2100`].

#### Which process takes the claim over, and how the command knows

The second command takes the claim over,
and no hand-over happens at all,
so there is nothing for the first command to know.

#### What ends the holders, and in which process

The person ends them,
by closing the shell or ending the job.
No process of the tool ends a holder it may not end.

#### What the command prints, and with which status

The refusal sentence,
naming each holder,
its kind,
what the tool may not do with it,
and the command to run again,
then exit `1`.

#### What a later command reads

The state the first command left:
the claim,
and any records its endings left.
Nothing new.

#### What happens when the carrier is not there

There is no carrier,
so every carrier state is answered by the same fact:
a person is the one who acts.

#### Whether the carrier can be a holder, or inside the never-end set

Not applicable.

#### What is stored for good

Nothing.

#### What it gives up

- The promise the owner's 2026-12-01 answer rests on:
  a two-force removal ends what stops the unmount.
  Way F leaves the holder standing and asks a person to end it.
- The two steps are not atomic:
  between them the clone stands mounted with no plan and a claim with no owner.
- For an agent,
  one command where the person must act twice.
  Whether an agent can finish the removal through a unit of its own is unmeasured,
  and the build's own sentences name that route for a person:
  "run it under `systemd-run --user --scope` from the shell that wants it,
  which names the removal's own scope,
  or run it from inside the unit whose tasks the removal must spare"
  [read `worktree_clone_forced_removal/the_refusal_sentences.rs:439-443`,
  and `worktree_clone_forced_removal/the_childs_act.rs:379-386`].
  So the first revision's "for an agent it is no way at all" is more than the records show:
  what is shown is that the sentence exists and that no arm ran it.

#### Example

The same slot and the same holders.
The command takes the claim,
reads the three holders,
ends the build job in place if it may,
refuses with a sentence naming the shell standing in the clone and its own shell,
and exits `1`.
The person closes the shell standing in the clone and the terminal they typed the command in,
opens a terminal,
and runs the same command.
It takes the claim,
finds no holder,
asks the unmount,
writes the plan,
asks the act,
and destroys the clone.

#### Which recorded owner decision it needs changed or excepted

The rule on self-invocation allows it trivially:
nothing is started.

The one-executable decision allows it:
nothing is installed.

The decision that systemd is no hard dependency allows it,
and it needs no manager.

The duration rule allows it,
because the second command is the requester and it is alive while it acts.

No decision is missing,
and none is needed for the thing this way does not do.

## The ways this revision added

The gate read of 2026-12-01 names five ways the first revision of this page left out (rule `YKZ`):
the fork with its hazard removed rather than avoided,
the root handler as carrier,
the toolchain launcher as the helper,
the command surviving in place,
and the service where it answers with another carrier elsewhere,
which is the owner's own sentence read as a shape.
Each is laid out here as the six ways above are.

### Way G: the fork taken before the command builds its first runtime

#### How it works

As way D,
except that the hand-over fork is placed before the first call that builds the process's multi-thread runtime.
The runtime is built lazily,
once in a process's life,
by the first call that needs it [read `foundation/the_build_of_the_process_runtime.rs:1-20`,
`foundation/lazy_runtime.rs:110-140`],
so a fork taken before that call copies a process with one thread,
and the restriction `fork(2)` puts on a child of a threaded program does not apply to it.

#### What is stored for good

An ordering constraint in the removal's own code:
the hand-over must be reached before anything builds the runtime,
so everything the command does before the hand-over (the claim,
the holder read,
the weighing) has to run without the multi-thread runtime.
No record and no file changes.

#### Whether the carrier can be a holder, or inside the never-end set

The child is way D's child,
so the answer is D's:
it can be a holder before it changes its directory,
and it is the requester,
so its own unit is the spared half.
What changes is the hazard:
a fork taken before the runtime exists copies one thread,
so no lock a thread of the parent held can be held in the copy.

#### What happens when the carrier is not there

None of the service's states reaches it.
A fork taken before the runtime exists cannot fail for a missing file or another release,
and nothing restarts it:
a crash leaves the claim naming a gone process,
which the next command takes over [read `lock/single_owner_claim.rs:1-30`].

#### What it gives up

The asynchronous shape the order's own pre-plan steps may have today,
which nothing here read,
and a constraint no round has checked:
whether the removal reaches the hand-over before its first runtime is unmeasured,
and the round named in "What nobody measured" measures it.

#### Which recorded owner decision it needs changed or excepted

As way D:
none of the four is changed or excepted.

#### Example

The same slot and the same holders as way A's example.
The command takes the claim,
reads the three holders,
forks before any runtime exists,
and the child is a copy of a one-thread process;
it takes the claim over,
ends the build job and the shell,
asks for the unmount,
writes the plan,
destroys the clone and files its answer,
and no lock the parent held can stop it.

### Way H: the root handler carries the rest

#### How it works

The handler is the root-owned program the removal already asks for its unmount,
reached by a property the account writes and answering in a receipt folder root owns
[read `package/git-policy/cli/README.md:2020-2028`,
`worktree_clone_removal_proof_and_plan/removal_entry_unmount_and_plan.rs:147-160`].
This way has the command write one more request of that protocol,
naming the removal,
the slot,
the claim and the two forces,
and exit `1`;
root reads the request,
takes the removal's work on,
ends the holders,
asks for the unmount,
writes the plan and destroys the clone.

#### What is stored for good

A request kind in the handler's protocol,
a receipt entry for a removal rather than for an unmount,
and the removal's plan and lines in a folder root owns rather than the account's record home.

#### Whether the carrier can be a holder, or inside the never-end set

Root's process holds neither the clone nor the account's claim,
and it is above the requester's own unit,
which the never-end set refuses in the command and in the child alike
[read `worktree_clone_forced_removal/the_never_end_set.rs:374-392`].
So the act's own refusal of a holder above the unit is one this way must except,
which is a second exception beside the duration rule.

#### What happens when the carrier is not there

The handler is installed by a person and runs from boot,
so a machine that never installed it has no carrier,
and the command's request would stand unanswered in its folder.
No record here says how a request that no handler reads is told from one being served.

#### What it gives up

- The duration rule:
  the handler would end processes after the command that asked is gone,
  which is the one thing that rule exists to prevent
  [read `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:188-194`,
  and `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:2081-2090`].
- The account's own records:
  a process that runs as root writes the plan and the lines as root,
  and the claim file the removal takes is the account's.
- A second destructive authority:
  root would act on a request the account writes,
  which the property-and-receipt protocol already guards for an unmount and not for a destruction.

#### Which recorded owner decision it needs changed or excepted

The fourth decision is broken by it,
as the section above states.
The first three are kept:
root starts the handler and the wrapper starts nothing,
no second program is installed for the account,
and no manager is needed.
The record of 2026-11-22 chose the root handler as the channel for ending another account's holders,
and not as the carrier of a whole removal [read `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:26-38`].

#### Example

The same slot and the same holders.
The command writes the request and exits `1`.
Root ends the build job and the shell,
asks for the unmount,
writes the plan and destroys the clone,
and the plan and the lines stand in root's receipt folder,
readable by a person and not by the account's next command without a read of root's folder.

### Way I: the toolchain launcher starts the wrapper

#### How it works

A launcher program already sits beside the wrapper and starts it from a record:
on 2026-11-03 `.cache/cli-git-bin/git` was a link to the toolchain launcher,
and a launch record beside it named the real wrapper [read `doc/planning/cli-git-no-self-invocation.md:509-521`].
This way has the command fork and exec that launcher,
with the wrapper's path and the hidden word in its record.

#### What is stored for good

Nothing in the wrapper:
the launcher and its record exist.
A launcher record that names the wrapper with the hidden word would be the one change.

#### Whether the carrier can be a holder, or inside the never-end set

As way B:
the launcher's child leaves the session and does not leave the control group,
and it is the requester,
so its own unit is the spared half.

#### What happens when the carrier is not there

The launcher's own record can name a release folder an upgrade removed,
which is a failure the launcher already has
(`doc/troubleshooting/mpm-shadow-launcher-names-a-deleted-release-folder-after-a-newer-install.md`),
and the command then answers a refusal.

#### What it gives up

- The first decision,
  in the exact shape that broke it:
  a launcher file that leads back to the wrapper is what started the 0.5.26 chain,
  and the record says so in its own account of the incident
  [read `doc/planning/cli-git-no-self-invocation.md:495-521`].
  The scan's text would be satisfied,
  because the wrapper starts a launcher and not its own executable,
  and the hazard would be back.
- The launcher's own failure modes:
  a record that names a release folder an upgrade removed is a failure the launcher already has
  (`doc/troubleshooting/mpm-shadow-launcher-names-a-deleted-release-folder-after-a-newer-install.md`).

#### Which recorded owner decision it needs changed or excepted

The first decision is broken in substance while its letter is kept,
which is worse than way B:
way B needs an exception a person can see,
and this way would need the rule read as satisfied.
The other three are kept.

#### Example

The same slot and the same holders.
The command starts the launcher;
the launcher reads its record and starts the wrapper with the hidden word;
the wrapper ends the build job and the shell and destroys the clone.
An upgrade that removed the recorded release folder in between leaves the start naming nothing,
and the command answers a refusal.

### Way J: the command stays in place and ignores the hang-up

#### How it works

No fork and no exec:
the command ignores `SIGHUP`,
ends the holders it may,
asks for the unmount,
writes the plan,
destroys the clone and files its answer itself.
The guest arm measured that a process that ignored `SIGHUP` survived its session leader's death
[read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:1566-1589`].

#### What is stored for good

Nothing.

#### Whether the carrier can be a holder, or inside the never-end set

The command is the requester and the holder:
its own working directory is in the clone when it is typed there,
so before it ends anything it has to leave the clone itself,
which the order's own read of the slot does not do today.
Its own unit is the spared half,
and the refusal that spares a protected holder is the one it needs excepted.

#### What happens when the carrier is not there

There is no carrier to be missing:
the command is the carrier,
and it is either alive and acting or gone,
in which case the claim names a gone process and the next command takes it over.

#### What it gives up

- The order's own refusal:
  a holder that is protected,
  which is the command,
  its session leader and every ancestor of it,
  refuses the act in the command and is only endable by a detached child
  [read `worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:158-181`,
  `worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:405-413`].
  So this way needs that refusal excepted for the command itself,
  which is a build decision and not a recorded one.
- The terminal:
  a command that survives its shell has no terminal to print on,
  so its lines reach the person through the receipt and the lines file only.
- The comparison with way D is a measurement and not a rule:
  the guest arm shows survival of a session leader's death,
  and no arm ran a whole removal in place.

#### Which recorded owner decision it needs changed or excepted

All four are kept as recorded.
The exception it needs is to the order's refusal and not to an owner decision.

#### Example

The same slot and the same holders.
The command ignores `SIGHUP`,
ends the build job and the shell standing in the clone,
asks for the unmount,
writes the plan,
destroys the clone,
files its answer,
and the terminal that ran it is gone,
so the answer is read from the receipt.

### Way K: the service where it answers, and a base carrier elsewhere

#### How it works

The removal first asks the slot's service,
as way A1 does.
Where no manager can be reached or no service answers,
the command itself takes the base carrier the owner chooses,
which is way D,
way C or way B.
This is the shape the owner's own sentence describes:
"the base is the wrapper whole with no manager;
where a manager is present the wrapper may use it to do better,
never as a condition"
[read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:137-147`],
and the earlier design's manager route falls the same way:
with either a running manager or lingering missing,
"the route falls to the detach or the plan"
[read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:889-898`].

#### What is stored for good

Everything way A stores,
and everything the base carrier stores.
Two paths to the same removal,
and a rule for which one runs.

#### Whether the carrier can be a holder, or inside the never-end set

Whichever half answers:
the service's answer is way A's,
and the base carrier's is the base's.
The command itself is never the carrier,
which is what lets it print its line and exit.

#### What happens when the carrier is not there

The base carrier is the fallback by definition,
so the only state this way has to answer is a manager that answers and a service that then fails mid-removal:
the claim names a gone process,
the base carrier can take the claim over on the next command,
and the plan a failed service wrote stands as it does today.

#### What it gives up

- The two carriers have to be kept in step:
  a change to the removal's order reaches both.
- The choice of base carrier is still the owner's,
  so this way cannot be built before that answer.
- On an account with a manager the service's hazards apply,
  and on one without them the base carrier's do;
  neither is removed.

#### Which recorded owner decision it needs changed or excepted

The third decision is satisfied by the shape,
which is why this way is the only one that fits it as stated.
The first and second are kept.
The fourth needs the reading every carrier but way F needs,
for the service half.

#### Example

The same slot and the same holders.
On a workstation whose manager answers,
the service ends the build job and the shell and destroys the clone.
The same removal on a machine with no manager runs way D and does the same,
with the child in the command's own control group.

## Every other process this package runs, and whether it could carry the rest

The rule on options asks for every program and service the repository already runs to be weighed
(`AGENTS.md` rule `YKZ`).
The list below is each one this package runs,
or has started for it,
and whether it could be the carrier.

- The commit service of one worktree,
  `monochromatic-git-policy-cli@<instance>.service`,
  started by the manager when a connection arrives.
  Weighed as way A.
- The commit service of the releases before one service per worktree,
  `cli-git.service`.
  A command asks it to retire and waits for it to be inactive [read `package/git-policy/cli/README.md:10795-10800`].
  It is retired wherever it is found,
  so it is not a carrier a build may rely on,
  and asking it to do new work would keep alive a unit this driver removes.
- The wrapper's own root modes,
  `monochromatic-git-policy-cli zfs-root <mode>`:
  the clone-mount sweep with no argument,
  `boot-reconcile`,
  `start-probe`,
  `shutdown-unmount`,
  `holder-scan`,
  `adopt-worktree-parent`,
  `record-checkout` and `mount-path-descendant` [read `package/git-policy/cli/README.md:2020-2040`].
  They run as root,
  they hold files root owns,
  and the never-end set refuses a process above the requester's own unit
  [read `worktree_clone_forced_removal/the_never_end_set.rs:153-170` and `:296-400`].
  `holder-scan` is the closest:
  it is the all-namespace holder scan of one dataset "under a nonce of its own,
  which reads and changes nothing" [read `package/git-policy/cli/README.md:2032-2037`].
  None can carry the rest:
  a root process cannot take the account's claim file without writing it as root,
  and the removal's own records are the account's.
- The ZED hook,
  which is the same root-owned file reached under the installed history event's own name
  [read `worktree_clone_mount_handler/handler_install_paths.rs:25-50`].
  It is a root start and cannot carry the rest,
  and it is the one exception to the start-name rule,
  so nothing else may lean on it.
- The boot gate,
  `reconcile-git-worktree-clone-mounts.service`,
  and the shutdown pass through its `ExecStopPost=` [read `checkout_boot_units/boot_unit_names.rs:20-70`].
  No command installs them,
  they are root's,
  and they run at boot and at stop,
  which is not the moment of a removal.
- `checkout-propagation.service` and the nested dataset mount units
  [read `checkout_boot_units/boot_unit_names.rs:88-108`].
  Root's,
  built and reached by no command,
  and about mounts rather than about a removal.
- The event filter and the merge device [read `package/git-policy/cli/README.md:3407-3442`].
  Neither is a process:
  one is a rule the handler reads,
  the other is a run claim and a mark under `/run`.
  They cannot carry anything.
- The folder of unanswered requests,
  and the nudge,
  which is off [read `package/git-policy/cli/README.md:3444-3500`].
  A file and a check,
  not a process.
- The mount handler's sweep,
  which is the root mode with no argument,
  and the handler's own unmount turn [read `package/git-policy/cli/README.md:2020-2028`,
  `worktree_clone_removal_proof_and_plan/removal_entry_unmount_and_plan.rs:147-160`].
  It is the process the removal already asks for the unmount,
  and it cannot carry the rest:
  it runs as root,
  its receipt folder is root's,
  and it is started by ZED and by boot,
  never by the account's own command.
- The post-plan child of a forced removal [read `worktree_clone_forced_removal/the_detached_child.rs:1-64`].
  It is way D's process,
  and today it is forked only after the plan.
- The mount-namespace child of the act [read `worktree_clone_forced_removal/mount_namespace_child.rs:1-25`].
  It is one single-threaded child per namespace,
  it asks the kernel to end it with its parent,
  it runs one piece of the act,
  and it is not a carrier:
  it is meant to die with its handler.
- The background work inside the service:
  the push,
  the upkeep of a landed commit,
  the standards review,
  the shadow pool and the rule warm [read `package/git-policy/cli/README.md:10898-10902`,
  `service/service_server_batch_and_idle_limits.rs:1-18`].
  It is the service's own threads,
  so it is way A and not another way.
- `git monochromatic-git-policy-cli service settle-earlier-batches`,
  a command a person runs [read `service/service_main.rs:40-56`].
  It is a person's command,
  which is way F with a different word.
- The real Git the service records and every Git child of the wrapper
  [read `service/service_provision_host_and_manager.rs:50-60`,
  `service/service_main.rs:250-262`].
  Git cannot carry a removal:
  it knows nothing of the claim,
  the plan or the pool.
- `doctor`'s root-once commands [read `package/git-policy/cli/README.md:3388-3401`].
  It prints them and runs none.
- The start-probe's worker,
  the only process here built to outlive the process that started it:
  a forked child of the root probe that sets no parent-death signal,
  because "it must finish its unmount and report even when the mode dies" [read `start_probe/probe_worker.rs:1-24`].
  It is root's,
  it makes mounts in a private namespace of its own,
  it takes no claim and writes no plan,
  so it cannot carry a removal,
  and it is the one existing shape that shows a fork child meant to survive its parent.
- The toolchain's launcher,
  which starts the wrapper from a record beside it [read `doc/planning/cli-git-no-self-invocation.md:509-521`].
  Weighed as way I,
  and rejected there on the record of the incident it caused.

## Every mechanism the removal already has, and whether it could carry the rest

The rule on options asks for every mechanism the repository already runs to be weighed beside the programs,
so each piece the removal already uses is listed here with what it would and would not give a carrier.

- The numbered claim on the slot:
  a file per generation,
  published whole by one exclusive `link`,
  naming its owner by process number,
  birth identity and PID namespace,
  and "the next command takes the next generation" [read `lock/single_owner_claim.rs:1-30`].
  It is what makes a carrier possible at all:
  a process other than the command can hold the removal's authority,
  and a killed carrier leaves nothing to clean up by hand.
  It cannot itself carry anything;
  it is the authority a carrier takes over.
- The claim's record of a forced act in flight:
  the record carries "the moment the child took the claim over",
  so a second command's refusal "names the wait rather than another command"
  [read `lock/single_owner_claim_liveness.rs:128-155`].
  It is how way E's command could learn that a manager-started carrier began,
  at the price of a poll rather than a pipe.
- The receipt and the lines file:
  the two files the post-plan child files its answer and its own lines in,
  where the account owns the folder [read `worktree_clone_forced_removal/the_detached_child.rs:745-770`,
  `foundation/the_holders_a_forced_removal_hands_over.rs:316-336`].
  They are every carrier's home for its answer,
  and round C7's reader is what prints it.
- The plan the order writes before it ends anything,
  and the entry that asks the handler for the unmount and verifies the answer
  [read `worktree_clone_removal_proof_and_plan/removal_entry_unmount_and_plan.rs:147-160`].
  A carrier reaches both after its own endings;
  neither can act for a carrier.
- The progress file the act and the wrapper speak through,
  five lines between them,
  in a folder every writer proves is the designed root-owned one
  [read `worktree_clone_forced_removal/removal_progress_file.rs:1-22`].
  It is liveness for one act and no carrier of its own.
- The holder read of the command's own namespace,
  and the weighing over the set a forced act may end [read `worktree_clone_forced_removal/the_path_holders_in_the_commands_namespace.rs:1-20`].
  A carrier repeats the read in the namespace it was given,
  which is why every way's message or hand-over names that namespace.
- The record of the caller's session leader and ancestors,
  walked for the set the request records of the processes a detached child may end
  [read `worktree_clone_forced_removal/caller_chain_walk.rs:1-24`].
  It is what lets a child end the shell the command was typed in,
  and it travels with the request,
  not with a claim.
- The detach itself:
  a fork,
  a session of its own,
  a directory outside the clone and an ignored hang-up
  [read `worktree_clone_forced_removal/the_detached_child.rs:1-64`].
  It is way D's mechanism and the last step of ways A,
  C,
  E and G.
- The act's mount-namespace children:
  one single-threaded child per namespace,
  which asks the kernel to end it with its parent and rechecks that parent before it acts
  [read `worktree_clone_forced_removal/mount_namespace_child.rs:1-25`].
  They are meant to die with their handler,
  so none can carry a removal.
- The start-probe's worker:
  a forked child of the root probe that sets no parent-death signal,
  because "it must finish its unmount and report even when the mode dies" [read `start_probe/probe_worker.rs:1-24`].
  It is the one process here built to outlive its parent,
  and it is root's,
  probe-only,
  and takes no claim,
  so it cannot carry a removal.
- The handler's own unmount turn,
  which is the root side of the property-and-receipt protocol [read `worktree_clone_removal_proof_and_plan/removal_entry_unmount_and_plan.rs:147-160`].
  It is way H's start,
  and root's.
- The boot gate and the shutdown pass through its `ExecStopPost=` [read `checkout_boot_units/boot_unit_names.rs:20-70`].
  Root's,
  at boot and at stop,
  and not at the moment of a removal.
- The sweep of the units of removed worktrees,
  which is what removes a stopped instance's journal once the manager reports it gone
  [read `service/service_units_of_removed_worktrees.rs:47-52`].
  A read and a stop,
  not a carrier.
- Round C7's reader,
  which "tells a person how a removal handed on before its plan came out",
  keyed by the slot's name and not by the clone's GUID
  [read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1403-1414`].
  It is every carrier's reader,
  and no carrier.

## What each way does to the child the removal forks after the plan today

Every way changes one thing about that child:
whether it still exists.

One fact reaches every way but F,
and it is stated here once:
the post-plan child takes the claim over from the process that holds it,
which today is the command [read `worktree_clone_forced_removal/the_detached_child.rs:660-770`].
A carrier holds the claim by the time the plan is written,
so under every carrier the post-plan fork takes the claim over from the carrier and never from the command.
That is one change to the claim's hand-over,
and it belongs to whichever carrier is chosen.
No arm exists for it,
as "What nobody measured" says.

- Way A changes nothing else about that child.
  The child after the plan stays as it is,
  for a holder that appears between the plan and the act.
- Way B changes it in one respect:
  the child after the plan could be the same mode instead of a fork,
  because the mode exists.
  What that would change:
  the post-plan act would also run in a fresh image,
  and the fork hazard its own doc names would go [read `worktree_clone_forced_removal/the_detached_child.rs:57-64`].
  It would also add an `execve` between the command and the act,
  which the child's own bound must then cover.
- Way C changes it the same way as way B,
  through the helper rather than through the wrapper.
- Way D leaves the child after the plan untouched,
  because the carrier would be the same kind of process.
  What would change:
  the crate would have two call sites of the same fork body,
  and the act after the plan would keep its own.
- Way E changes it as way B does.
- Way F leaves it untouched,
  and the plan is written by the second command's own child,
  so nothing changes.
- Way G leaves the child after the plan untouched and places the carrier's fork before the runtime,
  so the crate would have one fork early and one late,
  with the same body and different hazards.
- Way H removes it from the account's side:
  root's turn writes the plan and makes the destroys,
  and no child of the account's command exists at all.
- Way I changes it as way B does,
  through the launcher.
- Way J is the one way in which the post-plan child is never asked for,
  because the command itself has already done what the child exists for.
- Way K changes it as whichever carrier answers:
  as way A on a machine with a manager,
  and as the base carrier on one without.

What no way changes:
the child after the plan is reached only from the act,
which is asked only after the entry's unmount and plan,
so a holder that stops the unmount is met by no child today
[read `worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:405-425`,
where `detach_the_act` is called and nowhere else,
and `worktree_clone_removal_proof_and_plan/removal_completion.rs:185-196`].

## Ranking

The workload is one a person or an agent meets on a workstation:
remove a worktree whose clone something still holds,
where one of the holders may be the shell the command was typed in,
or an ancestor of it,
or a task of the unit that asked.
The ranking is by what each way delivers there:
does the removal finish,
does it end every holder it must,
with no new failure a person must resolve,
on an account with and without a service manager,
for a person and for an agent.
Effort to build,
likeness to what exists and a decision a way needs changed are costs,
stated beside each way,
and never a reason to rank it higher or lower.

Every reason below is graded.
**Measured** means a command or an arm produced the fact;
**read** means a named file states it;
**inferred** means it is this page's conclusion from reads.

**Ranking:
K > G > D > C > B > J > A > E > H > I > F.**

- K above G:
  K is the service where it answers and the base carrier elsewhere,
  so on every account it delivers at least what its base carrier delivers,
  and on an account with a manager it delivers a carrier in a control group of its own,
  which the command's group kill cannot reach.
  G is a base carrier alone.
  Grade:
  the fallback is read (way K's own shape,
  from the owner's sentence at `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:137-147`);
  the control group's own containment is read from the unit being a unit of the manager
  (`service/service_units/monochromatic-git-policy-cli@.service`) against the recorded group kill
  (`doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md:69-86`);
  that the service half finishes a removal is inferred and unmeasured.
- G above D:
  both carry the whole rest on any account that can fork,
  and G's child is a copy of a one-thread process,
  so `fork(2)`'s restriction on a child of a threaded program does not apply to it
  [read `worktree_clone_forced_removal/the_detached_child.rs:57-64`].
  Grade:
  the restriction is read from `fork(2)` and the child's own doc;
  that the removal reaches the hand-over before its first runtime is inferred and unmeasured,
  and it is the round named in "What nobody measured".
- D above C:
  D finishes on any account that can fork,
  needs no new installed file and asks no decision changed.
  C delivers the same with a fresh image,
  and its carrier can fail to start at all:
  a helper that is missing or of another release refuses the removal,
  and the file the start names can have been moved by any wrapper
  [read `package/git-policy/cli/README.md:10760-10761`].
  Grade:
  the start's failure is read;
  that a person meets it is inferred from install behaviour no arm ran,
  and the fresh image's benefit is read from `fork(2)`'s "until such time as it calls execve(2)".
- C above B:
  both give a fresh image and both can fail to find the file to start,
  and B needs a guard against a second start from the copy.
  What separates them is what a failure of that guard costs:
  the 0.5.26 chain,
  recorded as "a chain of wrapper processes" that "reached the 100 tasks its control group allowed"
  [read `doc/planning/cli-git-no-self-invocation.md:495-508`].
  C cannot produce that chain,
  because the file it starts is not the wrapper's executable.
  Grade:
  read,
  from the rule's own record and the scan's `own-executable` row
  [`source_guard/no_self_invocation_rules_tests.rs:14-19`];
  whether the guard can hold is inferred.
- B above J:
  both can finish on an account with no manager and no new program,
  and J needs the order's refusal of a protected holder excepted for the command itself
  [read `worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:158-181`],
  which is a change to the build,
  and it leaves the person no line on a terminal.
  B's changes are an exception the owner grants and a guard,
  and it keeps the hand-over line.
  Grade:
  read for both costs;
  that a whole removal in place finishes is inferred and unmeasured,
  while an arm did measure that a process ignoring `SIGHUP` survived its session leader's death
  [read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:1566-1589`].
- J above A:
  J finishes on any account that can fork,
  and A finishes only where a manager answers.
  A's carrier has a control group of its own,
  which J does not,
  and A can be stopped by the manager's stop bounds,
  by its own worktree's end and,
  on an account without lingering,
  by the end of the last login session,
  which is exactly the case in which the shell that was typed in is the holder
  [read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:889-898`,
  `service/service_units/monochromatic-git-policy-cli@.service`].
  Grade:
  the manager's conditions are read;
  A's own-group advantage is read from the unit;
  that A finishes at all is inferred and unmeasured,
  and six of the facts listed in "What nobody measured" touch A alone.
- A above E:
  E is A plus two unknowns and one missing signal:
  a manager-started carrier cannot hand a pipe to the command,
  so the command polls the claim file instead [read `systemd.service(5)`'s `Type=simple` paragraph,
  quoted in `cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-manual-sentences-this-page-quotes-2026-12-01.txt`],
  and its rule status is open where A's is decided.
  E takes nothing away from A's delivery and adds nothing to it.
  Grade:
  read for the missing pipe,
  inferred for the delivery.
- E above H:
  both need a manager and both act in a process the person's command did not start.
  H delivers a carrier root runs,
  which no account-level kill reaches,
  and H breaks the duration rule:
  the handler would end processes after the command that asked is gone
  [read `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:188-194`].
  A way that breaks a decision is a cost and not a ranking reason by itself;
  what ranks E above H is that H's own delivery rests on a destructive root protocol that does not exist,
  while E's rests on a mode the wrapper already has.
  Grade:
  the duration breach is read;
  the rest is inferred.
- H above I:
  H can finish a removal and I can too,
  and I keeps the 0.5.26 hazard by construction,
  because the launcher exists to lead back to the wrapper [read `doc/planning/cli-git-no-self-invocation.md:509-521`].
  H's hazard is a rule a person can see being broken;
  I's is the chain,
  which is the failure the rule exists to prevent.
  Grade:
  read for both.
- I above F:
  I can finish a removal in one command and F cannot finish one whose holder is the shell it was typed in.
  This is the one pair where the ranking's axis decides the order:
  I's chain hazard is a cost to the machine and not to the removal,
  and a reader who weighs a machine-level chain above a second command would put F above I.
  That is a different question from the one this ranking answers,
  and it is the owner's.
  Grade:
  read for F's shape,
  inferred for I's finished removal.

### The ranking with inferred and unmeasured reasons set aside

Setting every inferred and every unmeasured reason aside leaves what is measured or read:

1. D.
   Its survival is measured on a guest:
   the child that ignored `SIGHUP` wrote its file and survived its session leader's death.
   Its costs are read:
   the fork restriction,
   the shared control group.
   None of its advantages depends on a decision or an install.
2. C,
   then B.
   The fresh image's benefit and the start's failure are read;
   B's chain hazard is read.
   Nothing measured separates them from D's delivery,
   and both keep their places above D's costs only on read reasons.
3. J.
   The survival of a process that ignored `SIGHUP` is measured,
   and the same measurement is D's.
   What is not measured is a whole removal in place,
   and what is read is the exception it needs.
4. K and G fall to D's place.
   K's advantage over D is the service half,
   which nothing measured;
   G's advantage over D is the runtime ordering,
   which nothing measured.
   Both deliver what their base delivers and no more,
   as far as anything measured shows.
5. A,
   then E.
   Every read fact about A is a condition (a manager,
   its stop bounds,
   the end of the last login session,
   the service's own children);
   nothing measured is for it.
   E is A plus a missing pipe.
6. H,
   then I,
   then F,
   with their read reasons only.

Where this differs from the gate read's own order,
and why:

- The read puts D first,
  B and C tied second,
  A third,
  E fourth,
  F fifth.
  This page puts K and G above D because both are the read's own alternatives,
  and both deliver at least D's delivery by construction;
  the read did not rank the ways it added.
- This page separates C from B where the read ties them:
  the chain hazard is a new failure a person must resolve,
  and C cannot produce it.
- This page puts J between B and A where the read put it nowhere:
  it finishes on an account with no manager,
  which A does not,
  and it needs a build exception B does not.
- This page puts A and E at the bottom of the finishers rather than third and fourth.
  The read's reason for A's third place is that it is "the only way with a cgroup of its own",
  and that fact is read and kept here as a cost stated against J;
  what outweighs it is that the service's own-children rule (C9) and the lingering hazard
  both land on the workload's central case,
  and that nothing measured is for A.
- This page puts H and I above F,
  which the read could not do because it did not list them.
  F stays last,
  as the read has it.

Effort to build,
which is a cost and not a reason:

- D's mechanism is built and measured for the act after the plan.
  Way G changes when it is reached and not what it does.
- A and E need a protocol message,
  a service rule and an answer's home,
  and E also needs a way for the command to learn the claim was taken.
- B needs the exception,
  the guard and the way of naming the file;
  C needs a second program and its install.
- H needs a new destructive request in the root protocol.
- J needs one refusal in the act excepted.
- K needs both halves of whatever it combines.
- F needs nothing.

## What nobody measured

Each item below is a fact a way's cost or delivery rests on and no command or arm produced.
Every item names the pairs of the ranking it bears on,
so a reader can see which pair a measurement would move.
None is filled from memory.

Two of them are being measured by other rounds while this revision is written,
and this page does not wait for either:
the threads a removal has at its hand-over fork,
and what a removal carried by the commit service meets.
Each is named at the items it answers,
and each round's record will be a file in
`doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/`,
which is where the review of this page is kept.
Neither round's answer is in this page,
and a reader who has one of those files should read its item again.

- Whether the service's Git children hold the clone in a way that refuses the handler's unmount.
  The reads say they run in the worktree;
  the guest arms show a holder in one namespace refusing an unmount in that namespace,
  and no arm ran a service
  [read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:1427-1496`].
  Bears on:
  A above E,
  E above H,
  J above A,
  and K above G.
- Which session a service process sits in.
  Its parent and the absence of a PAM session are read from the manuals;
  the session's identity is stated nowhere this round read,
  and the correction of 2026-12-01T16:15:17-05:00 leaves that to a design round
  [read `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6030-6045`].
  Bears on:
  A above E,
  J above A.
- How long a whole two-force removal takes,
  and so whether it fits inside the service's `TimeoutStopSec=` and its sixty-second worktree check.
  Bears on:
  A above E,
  J above A,
  and K above G.
- Whether a transient unit the manager starts would run in the command's mount namespace.
  The manual's default for a user unit is no private mount namespace,
  and one arm measured on a guest that a `PrivateMounts=yes` transient unit "had no mount namespace of its own"
  [read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:1425-1435`].
  So this is measured on a guest and unmeasured on this machine.
  Bears on:
  E above H,
  and E's place against A.
- Whether the removal's rest can run at all in a process that is not the command's child:
  no arm ran the removal from a unit,
  a service or a helper.
  Bears on:
  A above E,
  E above H,
  C above B,
  B above J,
  K above G.
- Whether a service can take the claim over inside the bound a command would wait under.
  `take_claim_over` reads folders and writes a file;
  the fork child's own controls measure a bound for that read and not for a service's.
  Bears on:
  A above E.
- Whether a message of its own,
  a protocol version above 12 and an answer's file are the right shape for a removal.
  Issue 6805's round weighed the same question for a read-only message and measured neither way's cost.
  Bears on:
  A above E,
  K above G.
- How a command learns that a manager-started carrier holds the claim,
  short of a file to poll.
  Bears on:
  A above E,
  E above H.
- Whether the manager would start a unit whose `ExecStart=` is the wrapper with a hidden word,
  and how long that takes.
  Bears on:
  E above H,
  E's place against A.
- Whether the service's own accounting counts a removal as work in flight,
  so that its idle exit does not end the carrier.
  Work in flight keeps the service and "otherwise it exits" [read `service/service_server.rs:300-340`],
  and no arm put a removal in that count.
  Bears on:
  A above E,
  J above A.
- The size of the holder read the removal makes,
  which the design page already lists as unmeasured
  [read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2358-2372`].
  Bears on:
  every pair,
  because it is the same cost in every way.
- Whether a forked carrier is killed when the command's own unit or scope ends.
  A transient scope ends with its last member,
  and no arm read what a manager does with a member that outlives the command.
  That a kill reaches a command's control group is on record,
  and not with a carrier in it
  [read `doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md:69-86`].
  Bears on:
  J above A and A above E,
  which rest on the carrier's own control group,
  and on D above C,
  which does not.
- Whether the post-plan fork child can take the claim over from a carrier rather than from the command.
  No arm exists.
  Bears on:
  every carrier but F.
- The threads the removal command has at the moment it would fork,
  and whether a lock a thread of the parent held can stop the child.
  The controls plant a stand-in for that fault and show the parent's bound answering it,
  and the fault itself has never been produced [read `worktree_clone_forced_removal/the_detached_child.rs:341-372`];
  the runtime is built lazily and once [read `foundation/lazy_runtime.rs:110-140`].
  The round named
  `planning-git-policy-cli-the-threads-a-removal-has-at-its-hand-over-fork-are-counted-and-whether-the-fork-can-come-before-the-first-runtime`
  counts those threads and answers whether the fork can come before the first runtime,
  and its record joins the evidence folder beside this page.
  Bears on:
  G above D and D above C.
- Whether lingering is on at the owner's machines.
  It is one `loginctl show-user` read and it was not made,
  and the design states the manager's stop and `UserStopDelaySec` as read from `logind.conf(5)`
  [read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:889-898`].
  Bears on:
  A above E,
  J above A,
  K above G.
- How often the shell a command was typed in is a holder at all.
  No arm counted it,
  and it is the case the workload is about.
  Bears on:
  every pair.
- Whether two terminals of one desktop session share a control-group unit.
  The examples assume they do not have to,
  and way A's spared-unit rule would answer a holder of one terminal or of the whole session depending on it
  [read `worktree_clone_forced_removal/the_never_end_set.rs:152-172`].
  Bears on:
  the examples,
  and A above E where a holder stands in the command's own unit.
- Whether what a removal carried by the commit service meets,
  which is the service's Git children,
  its session,
  its power to take the claim,
  its stop bounds and its own children's endings,
  is met by a service the round actually starts and asks.
  The round named
  `planning-git-policy-cli-what-a-removal-carried-by-the-commit-service-meets-is-measured-with-a-real-service-manager`
  answers that with a real service manager,
  and its record joins the evidence folder beside this page.
  Bears on:
  A above E,
  E above H,
  J above A,
  and K above G.

## What the gate read of 2026-12-01 found, and what this revision did with each

The gate read is kept beside this page as
`cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/gate-read-of-2026-12-01-a-second-pass-read.md`,
a second pass by a Claude model,
whose own head says it is not an independent review.
It lists 24 numbered corrections,
a section on the alternatives this page left out,
a pair-by-pair grading of the ranking with a ranking of its own,
and replacement questions.

Each of the 24 is answered below with what it cited opened at this tree,
whether it holds,
and what this page says now.
Of the 24,
twenty-two are made as the read asks,
two are made in another shape and say why (C11 and C17),
and none is left unmade.

### C1. The one reason that puts B above D is a hazard nobody has seen

Held.

Opened:
`worktree_clone_forced_removal/the_detached_child.rs:341-357` says "a held allocator lock or a slow flush cannot be produced on demand on this machine,
so a control plants the wait that fault would cost",
and `:366-372` says the hold stands in for "a child forked from a multi-threaded process may wait on a lock a thread of the parent held".
The crate does already fork from this process and run act code in the child
[read `worktree_clone_forced_removal/mount_namespace_child.rs:1-25`],
and the runtime is built lazily and once [read `foundation/the_build_of_the_process_runtime.rs:1-20`,
`foundation/lazy_runtime.rs:110-140`].
The read's own guess about the allocator was checked:
glibc takes its arenas' locks around a fork in a threaded process (`__malloc_fork_lock_parent`,
called from `__libc_fork`),
so the crate's `mallopt(M_ARENA_MAX)` is not the lock the page should name
[read `foundation/the_build_of_the_process_runtime.rs:60-73`,
which sets the cap only where `target_env` is `gnu`].

What this page says now:
way D states the hazard as read from `fork(2)` and the module doc,
says the controls plant a stand-in and the fault has never been produced,
says the thread count at the fork is unmeasured,
and names no allocator lock.
The round named in "What nobody measured" counts those threads
and asks whether the fork can come before the first runtime,
and way G is that shape.
B above D is no longer a pair:
D sits above C and B and below G,
and each reason is graded.

### C2. The page never says what the owner's rule protects against, or whether B has that hazard

Held.

Opened:
`doc/planning/cli-git-no-self-invocation.md:495-508` records the chain and the task limit,
`doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md:28-38` records the second incident,
`source_guard/no_self_invocation_rules_tests.rs:129-134` and `package/git-policy/cli/clippy.toml:20` say the one use of the running executable's path is identification only,
and the read's other citations of the design and the build plan hold.

What this page says now:
the new section "What the rule against a wrapper starting itself protects against"
gives the rule's purpose in the records' words and names the two incidents;
way B's section "How it works" says the file to start can be named through the program link,
"Any wrapper program may move" [read `package/git-policy/cli/README.md:10760-10761`],
or through the launcher record,
which is absent in some checkouts [read `package/git-policy/cli/README.md:10772-10779`],
and says what the start needs so it cannot repeat;
way B's "What it gives up" states that the allow-list row's meaning changes,
and "The owner's decisions,
counted the same way for every way" says for every way whether it has the hazard and what keeps it out.

### C3. "One more exception" and "two exceptions" understate what B asks

Held.

Opened:
the 2026-11-24 exception is a start-name exception,
and the record says the zedlet's file name "selects a root mode" and nothing else
[read `doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md:40-50`,
`doc/planning/cli-git-no-self-invocation.md:47-64`];
the service's unit names the wrapper's path and the manager starts it
[read `doc/planning/cli-git-no-self-invocation.md:139-157`,
`service/service_provision.rs:9-15`].

What this page says now:
way B's section "What it gives up" says this would be the first exception to the rule's first clause,
of a different kind from the one on record,
and the phrase "two exceptions" is gone from the page.

### C4. B is the option the owner passed over on 2026-12-01, and the page recommends it again

Held.

Opened:
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5984-6045`,
whose question ranked "One more exception > A helper program > Fork,
no exec.",
marked the first "(Recommended)",
recorded "The owner chose none and wrote instead:
Don't we already have the service?",
and says "nothing is decided about the start,
and the rule that the wrapper never starts itself stands as it is";
the two "Never (Recommended)" answers of the same day
[read `doc/decision/cli-git-typed-network-command-next-step-at-a-new-host-key.md:43-57`].

What this page says now:
way B's "Which recorded owner decision it needs changed or excepted" says the same recommendation
was put on 2026-12-01 and not taken,
and "What the rule against a wrapper starting itself protects against" lists the four occasions the rule was stated,
excepted or kept;
the ranking no longer recommends B and no question offers it first.

### C5. The one recorded failure of a manager-unit carrier on this workload is missing

Held.

Opened:
`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:889-898` says a manager without lingering stops after `UserStopDelaySec`,
"ten seconds by default,
`man logind.conf`",
once the last login session ends,
"which is exactly what this route does by ending that session",
and `:2081-2085` ranks the manager route below the fork for that reason;
`logind.conf(5)` was not re-read by this round either,
and the paragraph is cited as the design's own read.

What this page says now:
way A's and way E's "What happens when the carrier is not there" state it,
and "What nobody measured" carries whether lingering is on at the owner's machines,
tied to the pairs it bears on.

### C6. The claim that nothing outside the removal decides its stop is contradicted by a recorded failure and by the page's own list

Held.

Opened:
`doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md:69-86`,
"all accounted to one cgroup,
because a shell's children inherit its cgroup and nothing moved them out",
and the record of the kill of that whole scope;
`CLAUDE.md:103-118` for every Bash command of an agent sharing one group;
`worktree_clone_forced_removal/the_detached_child.rs:649-700`,
where `setsid` and `chdir` are the calls and no call moves a control group.

What this page says now:
ways B,
C,
D,
E,
G and J each state whether the carrier shares the command's control group,
the recorded kill is cited where it applies,
and the ranking's pairs use it:
J above A and A above E rest on a carrier's own group,
and D above C does not.
The sentence the read quotes is gone.

### C7. The "no hard dependency" decision is used as a live ranking reason, though the shipped thing breaks it

Held.

Opened:
`package/git-policy/cli/SPEC.md:21889-21894` names `loginctl enable-linger` "and the requirement of a systemd user manager",
and `:21922-21924` says "the service is the only writer" and a commit with no way to reach it "changes nothing and stops";
`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:94-97` is the record's own design in which the wrapper starts the service,
which is not what shipped.

What this page says now:
"What a command does when nothing answers,
and on an account with no service manager" states that a commit on Linux already needs a user manager,
and that whether the base still holds for the service is the owner's to say;
no ranking pair uses the third decision as a delivery fact against A or E,
and the question no longer tells the owner that a machine with no manager is the base the removal must work on.

### C8. Question one bundles decisions and offers complements as alternatives

Held.

Opened:
the owner's sentence is progressive,
"the base is the wrapper whole with no manager;
where a manager is present the wrapper may use it to do better,
never as a condition"
[read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:137-147`],
and the earlier design's manager route "falls to the detach or the plan" where the manager or lingering is missing
[read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:898`].

What this page says now:
the questions are three and not two:
the base carrier,
the service as an enhancement beside it,
and,
only if the service is chosen,
which of the service's own children a carrier may end.
The combination is way K and is reachable.

### C9. Way A's spared-unit mechanism is described the wrong way round

Held.

Opened:
`worktree_clone_forced_removal/the_never_end_set.rs:21-29` and `:152-172`,
`worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:78-90` and `:105-140`:
the one spared half a detached child may end is the requester's own unit,
read where the read shows the task holds the clone.

What this page says now:
way A's "What ends the holders,
and in which process" states that the service as requester spares its own unit,
and that the detached child of the act ends what holds the clone there,
which includes a Git the service started,
a push among them,
against the owner's "Never cut a branch write" answer [read `service/service_busy.rs:1-25`];
what the way must decide is a rule for the service's own children,
and the question that follows the service answer asks for it.

### C10. D's strongest recorded fact is missing, and "the only way" is false

Held.

Opened:
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1055-1075`,
the "Detach first (Recommended)" answer;
the design's "No manager,
no lingering and no second holder of the authority"
[read `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:110-114`];
and the measured survival [read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:1566-1589`].
its word "trivially" and its sentence "No decision is missing" are on the page's own text,
so the sentence about A being the only one was false.

What this page says now:
way D cites the 2026-11-28 answer,
the design's sentence and the measured survival,
and says what the owner has not been asked (its use before the plan);
the sentence "the only way that needs nothing new installed and no exception" is gone,
and "No decision is missing" is stated as a cost and never as a reason to rank D higher.

### C11. E "needs B's exception" is asserted as fact and left open in the same page

Made in another shape.

Opened:
`doc/planning/cli-git-no-self-invocation.md:139-157` classifies a path the wrapper writes into a file the manager reads as identification that starts nothing;
`source_guard/no_self_invocation_rules_tests.rs:80-88` matches the management words passed to a process,
which a unit text is not;
`lock/single_owner_claim_liveness.rs:130-155` records the moment a forced act's child took the claim over.

What this page says now:
way E says its rule status is open and that it is not B's exception,
because this start is the manager's and not the wrapper's.
The read's second half is made in another shape:
the claim file does answer who holds the claim and since when,
and what it does not give the command is the signal a pipe gives,
that the carrier has begun.
So E's cost is stated as that missing signal and not as "no pipe",
which would be false.

### C12. B's start is claimed to be of "this release by construction" and unable to fail as C can

Held.

Opened:
the program link names the install and "Any wrapper program may move that link"
[read `package/git-policy/cli/README.md:10760-10761`],
and the launcher record "says nothing" where no install filled the launcher folder [read `package/git-policy/cli/README.md:10772-10779`].

What this page says now:
way B's "How it works" states that how the file is named is undecided and decides this,
its "What happens when the carrier is not there" states the start can meet a file that is gone or of another release,
and "D and B always carry" is gone.

### C13. "For an agent F is no way at all" is stated and the repository's own sentences name a route

Held.

Opened:
`worktree_clone_forced_removal/the_refusal_sentences.rs:439-443` and `worktree_clone_forced_removal/the_childs_act.rs:379-386` name `systemd-run --user --scope` for a person,
and no arm read whether an agent can finish a removal through a unit of its own.

What this page says now:
way F says what is shown (the sentence exists,
no arm ran it) and no more,
and the pair that ranks E and F no longer rests on F being no way at all:
E above F rests on F not finishing a removal whose holder is the shell it was typed in.

### C14. Way A1's journal claim cites a passage that says the opposite

Held.

Opened:
`service/service_units_of_removed_worktrees.rs:47-52`,
whose two sentences read "A service that stops its own socket never removes its own journal,
because it is still one of that journal's writers",
and "It keeps the note and the socket file instead,
so the sweep that asks the manager whether its service is gone removes the journal once that is over."

What this page says now:
way A1 says the journal is removed later,
by the sweep,
once the manager reports the service gone,
and that the answer still needs a home that does not depend on it;
the same correction is in way A's "What is stored for good".

### C15. The reader and answer-file accounting is one-sided

Held.

Opened:
`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1403-1414` builds the reader for every hand-over,
from "a small record the command writes before it hands on,
keyed by the slot's name";
`service/service_units/monochromatic-git-policy-cli@.service` sets no `ProtectHome=`,
no `ProtectSystem=` and no `ReadWritePaths=`.

What this page says now:
every way's "What a later command reads" names round C7's reader as common,
and way A1's extra is stated as the read states it:
the answer must be filed by a process other than the one the person's command started,
which nothing here shows to be hard.

### C16. A claim about upgrades has the direction reversed

Held.

Opened:
`service/service_client_reach_service.rs:163-166` answers `NoCommonVersion` when the service's version is greater than this build's,
and `:100-180` asks an older service to retire.

What this page says now:
way A says the refusal belongs to an older wrapper meeting a newer service,
which is a downgrade or two checkouts at two releases,
and that after an upgrade the new wrapper retires the older service.

### C17. Pair reasons use effort, incumbency or an undecided design

Made in another shape.

Opened:
`service/service_server.rs:300-340` counts the idle exit from the last work and keeps the service while work is in flight,
`service/service_units_of_removed_worktrees.rs:1-20` says the service "exits only three hours after its last client",
and `service/service_client_reach_service.rs:100-180` gives the retirement path the read calls incumbency.

What this page says now:
no pair rests on effort,
on likeness to what exists,
or on an undecided design;
each pair's reason is graded and each cost is stated beside its way.
The "three idle hours" claim is made in another shape:
the idle exit is counted from the last work and suspended while work is in flight,
and whether a removal is counted as work in flight is unmeasured,
so the page no longer says a removal in progress is ended by it.
A above E no longer rests on incumbency but on E being A plus unknowns and a missing signal.

### C18. The unmeasured items are not tied to the pairs, and the list misses facts the ranking uses

Held.

Opened:
`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:1425-1435` measured on a guest that a `PrivateMounts=yes` transient unit had no mount namespace of its own.

What this page says now:
every item in "What nobody measured" names the pairs it bears on,
the four facts the read found missing are items 13 to 16 (the threads at the fork,
the control group and a carrier in it,
lingering,
how often the typed-in shell is a holder),
the mount-namespace item says it is measured on a guest and unmeasured here,
and the post-plan child's claim takeover is stated as an unmeasured item instead of as a fact.

### C19. The examples do not show the case that needs a carrier

Held.

Opened:
the first revision's example,
at its lines 699 to 716,
had the command run in a third terminal outside the clone,
so no ancestor of the command held the clone;
it also said that the shell in the clone and the build job "are in its own unit and its own control group",
which assumes two terminals share a unit,
and that assumption is named in "What nobody measured" here.
The page's opening sentence names the case the example never showed.

What this page says now:
the examples are the typed-in shell's case,
the build job stands beside it in the same shell,
and no example needs two terminals to share a unit.

### C20. The two questions cannot be answered without the page

Held.

Opened:
the page's own options used "the slot's claim",
"the holders the command may not",
"the spared half",
"hand-over" and "the rule that spares the unit that asked" without defining them,
and the first option's "with no manager and no new program" is not the owner's words for it.

What this page says now:
the questions define every term they use,
each option says how it works,
what it stores for good,
what it gives up and one example,
every question carries its ranking with a reason for each adjacent pair,
and no option points at another option for its text.
The read's own drafts were used as the starting text,
and every statement of them was checked against the record or the source it rests on.

### C21. A cited passage does not say what the page says it does

Held.

Opened:
`lock/single_owner_claim.rs:1-30` describes the claim and `landing/service_land_attempt_index_lock.rs:1-20` describes one landing attempt's index lock,
and neither says that a commit can land while a removal holds the claim.

What this page says now:
the sentence is labelled as inferred from the two files being different locks,
and says that no arm landed a commit during a removal,
with the same item in "What nobody measured".

### C22. Pointers by position

Held.

Opened:
the page used "above",
"below",
"four bullets back",
"the records named above",
"Every way below" and "Below is each one",
and cited one list as "the four source lines" and "the five source lines".

What this page says now:
each pointer names the heading or the file it means,
and the one list of what the service holds is named once,
by its heading.

### C23. Evidence the page cites lives in scratch that expires

Held.

Opened:
the scratch folders the first revision cited are gone,
which is what the rule on scratch says happens a day after a run ends.

What this page says now:
the sentences of `systemd.service(5)`,
`systemd.exec(5)` and `setns(2)` that the page quotes are kept in
`cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-manual-sentences-this-page-quotes-2026-12-01.txt`,
and issue 6805's page and its one comment are kept in
`cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/issue-6805-and-its-comment-2026-12-01.txt`.
No page sentence cites a scratch path.

### C24. Line numbers are at a base that has moved

Held.

Opened:
the first revision's citations were read at `3247ad8457`,
`main` moved past it,
and twenty of the page's citations had drifted,
`package/git-policy/cli/README.md:10600-10611` among them,
which was the sentence about the service's mode words and now stands at `:10600-10611`;
`worktree_clone_forced_removal/the_never_end_set.rs:152-172` and `:153-170` overlapped.

What this page says now:
the head says every `path:line` is a line at the commit that carries this text,
read there by the citation checker kept in the evidence folder;
every drifted number was brought to this tree (the checker's run is `the-checkers-run.txt` in the same folder),
the overlapping pair is one range,
and where a number would move again the text names a symbol or a heading.

## The questions for the owner

Three questions,
each decidable alone.
The first is the carrier the removal needs wherever the commit service is not there.
The second is whether the service carries it as well,
and it can be answered by itself in either way.
The third is asked only if the second answers yes,
and it is the one rule that answer makes necessary.
None has been put to the owner,
and each is written whole so it can be read without this page.

Terms used in all three,
in plain words:

- A slot:
  the folder `.claude/worktrees/one` where a worktree's clone is mounted.
- A holder:
  a process that keeps the clone mounted,
  because its working directory is in the clone or it has a file open there,
  so the unmount fails until it is ended.
- The claim:
  a small file that names which running command owns the removal of a slot,
  so two removals never act on one slot.
  The next command takes the claim over when the one that held it has gone.
- A carrier:
  the process that finishes the removal after the command has gone.
  It ends the remaining holders,
  asks for the unmount,
  writes the destruction plan and destroys the clone.

Why a carrier is needed at all.
A two-force removal must end every holder of the clone.
If one holder is the shell you typed the command in,
or something above it,
ending it ends the command too,
so another process has to finish the removal.
On 2026-12-01 you took an option whose text said the command "ends in place what it may,
or starts the wrapper again as a new program for the rest and exits 1 after that program's first line",
and your rule of 2026-11-03 says the wrapper never starts itself,
with one exception:
the ZED hook's file name,
answered on 2026-11-24.
You then asked "Don't we already have the service?".

Each option below says how it works,
what it stores or changes for good,
what it gives up,
and one example.
Nothing in this question has been measured on a real removal;
where an option rests on a read fact the text says so,
and this page's "What nobody measured" lists what no command produced.

### Question one: which process carries the rest wherever the commit service is not there

Ranking:
D > C > B > J > F.
D first because it finishes on any account that can fork,
and asks neither for a new installed program nor for a decision changed,
where C asks for a second installed program and B lets the wrapper start itself;
C over B because the program C starts is not the wrapper's executable,
so the self-started chain that broke release 0.5.26 cannot run through it;
B over J because B keeps the line on your terminal that names what carries the rest,
and J cannot print anything once its shell is gone;
J over F because J finishes the removal by itself and F does not finish one whose holder is the shell you typed it in.
If the round named in "What nobody measured" shows that a fork can be taken before the removal builds its first thread,
D becomes that shape without a further decision,
because only the moment of the fork changes.

- **D:
  the command forks and its child carries the rest,
  with no new program (Recommended).**
  How it works:
  the command takes the claim,
  reads the holders,
  ends the ones it may,
  forks;
  the child starts a session of its own,
  changes to a folder outside the clone,
  ignores the hang-up signal,
  takes the claim over,
  ends the remaining holders including your shell,
  asks for the unmount,
  writes the plan,
  destroys the clone and files its answer;
  the command prints one line naming the child and exits 1.
  This is what the child you chose on 2026-11-28 already does after the plan,
  moved to before the plan.
  Stores for good:
  nothing new;
  the same two files that child writes today,
  and the claim's record of the moment it took over.
  Gives up:
  the child is a copy of a program that may have several threads,
  and after such a fork it may only call a few functions until it starts a new program;
  the crate already runs its act that way and no failure has been seen,
  a control plants a stand-in for the fault,
  and how many threads the removal has at the fork is not measured;
  the child also stays in your terminal's control group,
  and a whole control group has been killed under memory pressure before,
  which leaves a claim and a plan the next command recovers from.
  Example:
  you type `git worktree remove --force --force .claude/worktrees/one` in a shell whose own working folder is `.claude/worktrees/one`,
  with `make -j4` running beside it;
  the command prints one line naming its child and exits 1;
  the child ends `make` and your shell,
  the terminal window closes,
  and the clone is gone.
- **C:
  a second program installed beside the wrapper.**
  How it works:
  as D,
  except that the child starts a second installed program,
  which takes the claim over and carries the rest.
  Stores for good:
  a second shipped program,
  its place in the install,
  and the rule that the two are always installed together.
  Gives up:
  your 2026-11-04 decision that the release ships one program ("Bazel doesn't need to distribute as 2 bins.");
  and a removal refuses when the helper is missing or belongs to another release,
  which D cannot meet.
  How the command finds the helper's path is still undecided.
  Example:
  the same removal;
  the install now holds two files;
  after a partial upgrade the helper is missing and the command prints a refusal naming the file it could not start.
- **B:
  one more exception to your rule,
  and the wrapper starts its own executable once.**
  How it works:
  as D,
  except that the child starts the wrapper's own executable in a hidden mode instead of carrying on.
  Stores for good:
  the hidden mode word,
  a guard that refuses a second start from the copy,
  a way of naming the file to start,
  and a changed row in the source scan whose row today says "nothing is started from it".
  Gives up:
  this would be the first time the wrapper starts its own executable;
  the 2026-11-24 exception lets ZED start it by a file name,
  and nothing else;
  you stated the rule on 2026-11-03,
  kept it on 2026-11-24 with two "Never" answers about the wrapper's own program,
  and on 2026-12-01 you took no option when this one was marked recommended;
  the rule exists because release 0.5.26 started copies of itself until a control group's task limit stopped them,
  and this option has to keep that from happening again.
  Example:
  the same removal;
  the command starts a fresh copy of the installed wrapper with a hidden word;
  the copy ends `make` and your shell and destroys the clone;
  if the installed file moved between the two steps,
  the start fails with a refusal.
- **J:
  the command stays in place,
  ignores the hang-up and finishes the removal itself.**
  How it works:
  no fork and no new program;
  the command ignores the hang-up signal,
  ends the holders,
  asks for the unmount,
  writes the plan and destroys the clone itself.
  Stores for good:
  nothing.
  Gives up:
  the act's own refusal,
  which today makes a holder that is the command,
  its session leader or an ancestor of it endable only by a detached child,
  so this option needs that refusal excepted for the command itself;
  and the terminal,
  because a command that survives its shell has nothing to print the hand-over line on,
  so its answer is read from the receipt afterwards.
  A guest measured that a process ignoring the hang-up survived its session leader's death,
  and no arm ran a whole removal this way.
  Example:
  the same removal;
  the command ignores the hang-up,
  ends `make` and your shell,
  destroys the clone,
  and the terminal that ran it is gone,
  so its answer is read from the receipt.
- **F:
  no carrier;
  you run the command again.**
  How it works:
  the command ends what it may,
  names each holder it may not end,
  exits 1,
  and starts nothing;
  you end those holders yourself and run the same command again,
  which finishes from the claim.
  Stores for good:
  nothing.
  Gives up:
  a two-force removal no longer ends what stops the unmount by itself,
  and the clone stands mounted with no plan between the two runs.
  For an agent the build's own sentence names a route,
  running the removal in a scope of its own,
  and no arm read whether that finishes for an agent.
  Example:
  the same removal;
  the command ends `make`,
  refuses because your shell is a holder,
  exits 1;
  you close that shell,
  open another,
  and run the same command;
  it finishes.

### Question two: where your commit service answers, does it carry the rest as well?

This question stands beside question one and does not replace it:
your answer to question one carries the rest wherever the service is not there.
The commit service is the program your service manager starts for each worktree when a commit needs it;
you asked whether we already have it.

Ranking:
the slot's own service > the main checkout's service > not yet measured,
ask again > no.
The slot's own service first because it needs no change to the check that keeps one service per worktree;
the main checkout's service below it because that check would have to be changed;
"not yet measured" below both because the two measured facts that matter are not in,
and a removal carried by the service has never been run;
"no" last because it gives up the way you pointed at,
and because a carrier in a unit has a control group of its own,
which a forked child does not have.

- **Yes,
  the removed worktree's own service (Recommended).**
  How it works:
  the command sends one new message to the service of the worktree being removed and exits 1;
  the service takes the claim over,
  answers,
  ends the holders,
  asks for the unmount,
  writes the plan,
  destroys the clone and files its answer where the removal's own records live;
  with no manager or no answer,
  question one's carrier runs instead.
  Stores for good:
  a protocol version above 12,
  one more message and its answers,
  the place the answer is filed,
  and a rule for which of the service's own tasks it may end (question three).
  Gives up:
  a service that exists only if a commit in that worktree once needed it,
  so the command must set up the socket first;
  a carrier whose stop the manager decides,
  up to the unit's own stop bound;
  on an account without lingering,
  a manager that stops about ten seconds after the last login session ends,
  which is the case in which your shell is the holder;
  and the older wrapper that meets a newer service is refused.
  If your answer here is yes,
  the decision that systemd is no hard dependency is satisfied only as long as question one's carrier stays,
  so say if you want that decision's base read any other way.
  Example:
  the same removal;
  the command sends the message and exits 1;
  the service ends `make` and your shell,
  destroys the clone and files its answer;
  on a machine with no manager,
  question one's carrier runs instead.
- **Yes,
  the main checkout's service.**
  How it works:
  as above,
  but the service of the main checkout takes the claim and acts on the other worktree.
  Stores for good:
  the same,
  plus a change to the check that makes a service refuse a message about another worktree's Git folder.
  Gives up:
  that check,
  which keeps one service per worktree meaningful today,
  and the main checkout's own landing thread,
  which would be busy while a removal runs.
  Example:
  the main checkout's service ends `make` and your shell in `.claude/worktrees/one` and destroys it,
  and its answer is read from the main checkout's records.
- **Not yet:
  measure it first,
  then ask again.**
  How it works:
  one round starts a real service manager and a real service,
  sends it a stand-in message for a worktree being removed,
  and records what the service meets and how long the removal takes.
  Stores for good:
  a measurement record;
  nothing in the wrapper.
  Gives up:
  no change to the carrier until that result is in.
  Example:
  the measurement shows the service takes the claim and ends the holders,
  but is stopped ten seconds after a logout on an account without lingering;
  you then decide with that figure in hand.
- **No:
  the service only lands commits.**
  How it works:
  nothing changes;
  question one's answer is the only carrier.
  Stores for good:
  nothing.
  Gives up:
  the way you pointed at,
  and the control group of its own that a service has and a forked child does not.
  Example:
  every removal is carried by question one's answer,
  on every machine.

### Question three: if the service carries it, which of the service's own tasks may it end?

This question is asked only if question two answers yes.
A holder inside the service's own unit is a Git the service started,
which includes a landing or a push it is running.
The removal's rule today spares the requester's own unit in the command,
and lets the child the act detaches end what holds the clone there,
and a service that carries the removal is the requester,
so that rule would let it end its own branch write.

Ranking:
refuse and name it > end it only when nothing is in flight > end it.
Refusing first because it keeps your "Never cut a branch write" answer whole and loses only the removal,
where the second loses a write whenever the service is busy at the moment the carrier reads it,
and the third loses a write every time;
the second over the third because its read makes the loss rarer and its race is stated.

- **Refuse the removal and name the Git that holds the clone (Recommended).**
  How it works:
  the service reads its own unit's tasks,
  finds the one that holds the clone,
  and refuses the removal with a sentence naming it,
  so nothing is ended and the clone stands as it was.
  Stores for good:
  one refusal sentence and the read that names the holder.
  Gives up:
  the removal,
  whenever a Git the service started holds the clone;
  a person then runs it again after that Git ends.
  Example:
  a push in `.claude/worktrees/one` is running while you remove that slot;
  the service refuses and names the push's Git;
  the push ends,
  and your next command finishes the removal.
- **End it only when the service is not in the middle of a branch write.**
  How it works:
  the service reads its own record of what its landing thread is doing,
  and ends its own holders only when that record says nothing is in flight;
  otherwise it refuses and names the holder.
  Stores for good:
  the same,
  plus a rule that reads the busy record before any ending.
  Gives up:
  a removal that has to wait for the landing thread to be free,
  and a race between that read and the next landing.
  Example:
  the same removal with a push running:
  the service refuses as above;
  the same removal with the service idle:
  it ends its own Git,
  which is a Git the service started for something else and has finished.
- **End it,
  as the fork child does in the command's own unit.**
  How it works:
  the service ends the tasks of its own unit that hold the clone,
  exactly as a detached child ends the command's.
  Stores for good:
  nothing beyond the rule already in the act.
  Gives up:
  your "Never cut a branch write" answer,
  because a landing or a push in flight is ended with the rest.
  Example:
  the same removal with a push running:
  the push's Git is ended,
  the push fails,
  and the clone is destroyed.

## What this page did not verify, and what it did not run

- No build,
  no test,
  no container and no guest ran for this revision or for the first.
  Neither compiled anything,
  changed no source file,
  and rented no machine.
- No command of either round asked this account's own commit service,
  its units or its service manager for anything,
  and no `systemctl` or `systemd-run` verb was run at all.
  What the service does is read from its source and from the README,
  the SPEC,
  the manuals and the records this page cites.
- What ran:
  `git` with reading,
  merging and committing verbs,
  `rg`,
  `wc`,
  `sed`,
  `grep`,
  `date`,
  `gh issue view` for issue 6805,
  `man` for the three manual pages the page quotes,
  `python3` on the two checkers kept in the evidence folder beside this page,
  and the repository's linter.
- The claims about the kernel and the pool rest on the guest arms the unmount page reports;
  neither round ran one.
- `systemd.service(5)`,
  `systemd.exec(5)` and `setns(2)` were read on this machine,
  and the sentences the page quotes are kept whole in
  `cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-manual-sentences-this-page-quotes-2026-12-01.txt`.
- Issue 6805 was read with `gh issue view 6805`,
  and its whole page and its one comment are kept in
  `cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/issue-6805-and-its-comment-2026-12-01.txt`.
- Three checkers stand beside this page,
  and their runs are in
  `cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-checkers-run.txt`.
  `check-the-quotations.py` compares each fenced quotation with the range its marker cites,
  finding the quoted words with every run of whitespace read as one space.
  `check-the-inline-quotations.py` does the same for every quotation inside a sentence,
  against every range this page cites and against the page as it stood at `328036081b`,
  so a passage the gate-read section quotes from the revision it corrects is checked too;
  a quotation that is the name of one of this page's own sections is a cross-reference and is counted apart.
  `check-the-citations.py` resolves every `path:line` citation,
  checks that its last line exists in that file,
  and reads every number in the tree the run stands in.
- Every claim that is inferred rather than read says so where it stands.

## Revisions

- First revision,
  written at 2026-12-01 from `main` at `3247ad8457`,
  with the commit service laid out as the first way and five ways beside it:
  unapproved and non-final.
- Second revision,
  commit `3a186ea7ef`,
  after a read by a model of another vendor:
  six findings folded in,
  each checked against the source before it was taken.
  A service of a newer release whose protocol this build reads is retired and re-reached,
  while only a protocol this build cannot read answers `NoCommonVersion`,
  and the two are now said apart.
  A manager stop is stated with the unit's own stop bounds,
  and that no measurement shows a removal fits them.
  The spared-unit rule is stated the right way round:
  a service as requester spares its own unit,
  so the unit that asked sits outside the spared half,
  which is the mechanism the way rests on and does not have.
  The provisioning a removal would have to do is stated once,
  and the main checkout's instance is said to share that state.
  The post-plan child's claim takeover is one change every carrier but the person's next command meets,
  and is stated once.
  And the owner is said to have left the three ways unchosen,
  in the record's own words,
  rather than to have declined the exception.
- Third revision,
  after `origin/main`'s `c0809408c7` merged into this branch as `47e727e62d`:
  the Status says which read happened and when,
  the two questions say they go to the owner next,
  and the service's option in question one now names the spared-unit cost it has to answer.
- Fourth revision,
  corrected at 2026-12-01T21:38:12-05:00,
  in a worktree made from `main` at `328036081b`,
  against the gate read of 2026-12-01:
  the review is kept beside this page and its words are unchanged;
  each of its 24 findings is answered by number under "What the gate read of 2026-12-01 found,
  and what this revision did with each",
  and every finding held against the source,
  with two made in another shape and why said there;
  the rule against self-starting is stated with what it protects against,
  and every way is counted against the same four owner decisions;
  way A's spared-unit rule is stated the right way round and the service's own children become a cost and a question;
  way D gains the owner's 2026-11-28 answer and the measured survival,
  and the fork hazard is stated as read and never observed,
  with the controls named as stand-ins;
  the manager's stop on an account without lingering is a cost of ways A and E;
  the shared control group is a cost of ways B,
  C,
  D,
  E,
  G and J;
  the reader is round C7's for every way;
  five ways the read named as left out are laid out as ways G to K,
  and every mechanism the removal already has is weighed in a section of its own;
  the ranking is rebuilt with every reason graded and a second ranking with inferred and unmeasured reasons set aside,
  where it differs from the read's order and why is said;
  the two questions become three,
  written whole and with their terms defined;
  every unmeasured item names the pairs it bears on,
  and the two rounds measuring beside this one are named with the file their records will be in;
  evidence that lived in scratch is kept in the evidence folder,
  issue 6805's page and the manual sentences whole;
  and every `path:line` citation is brought to this tree by a checker written for it,
  whose run and the quotation checker's run are kept beside this page.
  The work is unapproved and non-final;
  the owner declares completion.
