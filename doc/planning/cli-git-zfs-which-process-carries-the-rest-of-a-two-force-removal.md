# Which process carries the rest of a two-force removal: the commit service weighed beside three other ways

## Status

Unapproved and non-final.
The owner declares completion.
Written by a Pi run on DeepSeek,
on 2026-12-01,
in a worktree made from `main` at `3247ad8457`
(`git log --oneline -1 origin/main` before the first commit of this page).
It builds nothing and changes no source file,
no README,
no SPEC and no other page.
A reader of another model read it before any question in it is put to the owner:
a model of another vendor than the writer,
asked at some moment between this page's first commit `c808af86e6` and its second `3a186ea7ef`
(`git log --format=%cI` for both).
Its six findings each held against the source and are folded in;
"What this page did not verify" lists what the read could not reach,
and "Revisions" names what each finding changed.
A reader of the owner's choosing may still read it,
and the two questions wait for that if the owner wants one.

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
[read `package/git-policy/cli/README.md:10572-10579`].
A release archive holds that one executable,
"which is the only `[[bin]]` the crate declares" [read `package/git-policy/cli/README.md:10584-10585`].

A command reaches it by connecting to a socket whose name is made from the runtime directory and the instance
name of one worktree's Git directory [read `package/git-policy/cli/SPEC.md:21813-21865`,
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
against `package/git-policy/cli/README.md:10581`,
"the wrapper never starts it"].
One service runs per worktree,
and each worktree's instance is named by a hash of its own Git directory [read `service/service_provision.rs:19-22`].

The wrapper makes that start possible.
The first commit that needs the service writes two template units into `$XDG_RUNTIME_DIR/systemd/user`,
points a per-user program link at the release it is running,
and asks the user manager,
through the session bus,
to start the worktree's socket instance [read `service/service_provision.rs:1-8`,
`package/git-policy/cli/README.md:10751-10760`].
The manager starts the service when the first connection arrives [read `package/git-policy/cli/README.md:10758-10759`].

The service ends three hours after its last client [read `IDLE_EXIT`,
`service/service_server_batch_and_idle_limits.rs:86-88`].
It asks every sixty seconds whether the worktree whose units are its own is still there [read `OWN_WORKTREE_CHECK`,
`service/service_server_batch_and_idle_limits.rs:105-109`],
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
and the limit on open files [read `package/git-policy/cli/SPEC.md:21866-21911`].
"There is no other writer to fall back on:
the service is the only writer,
so a commit with no way to reach it changes nothing and stops" [read `package/git-policy/cli/SPEC.md:21907-21909`].

A service of another release is asked to retire first,
and one that outlasts the bound is ended once,
said once,
and waited for again [read `service/service_client_reach_service.rs:100-180`].

The owner's decision on the service manager is "Remove systemd as a hard dependency.
Bazel doesn't need it.",
and then "Progressively enhance.
You can also test on Alpine."
[read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:86-92`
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
  outside every worktree [read `package/git-policy/cli/SPEC.md:21813-21865`].
- Its own working directory is the account's home directory,
  because the template sets no `WorkingDirectory=` and a user unit's default is the user's home
  [read the template's own lines against `systemd.exec(5)`,
  "If not set,
  defaults to the root directory when systemd is running as a system instance and the respective user's
  home directory if run as user";
  the manual was read on this machine at 2026-12-01 and its text is kept in this run's `keep/` folder].
- Its Git children run with the working directory set to the worktree root:
  a landing's Git starts take `cwd` from the repository the request names
  [read `landing/held_commit_replay.rs:186-196`,
  `landing/held_commit_settle_move.rs:66-72`],
  and a push the service runs takes `cwd` from the record's own repository
  [read `landing/service_work_git_handlers.rs:234-240`].
- Its scratch trees and its compiled-rule cache live in the worktree's Git directory or the common Git directory,
  which for a linked worktree is inside the main checkout and not inside the clone
  [read `package/git-policy/cli/SPEC.md:21954-22010`,
  "Private preparation"].
- Its review log is one file per repository inside the common Git directory
  [read `package/git-policy/cli/README.md:10865-10875`].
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
"If set to simple (the default if `ExecStart=` is specified but neither `Type=` nor `BusName=` are ...);
the manual was read on this machine at 2026-12-01 and kept in this run's `keep/` folder].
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
`lock/single_owner_claim_liveness.rs:128-181`].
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
[read `worktree_clone_forced_removal/the_never_end_set.rs:153-176` and `:153-170`,
`worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:386-404`].
A holder above the requester's unit,
the account's own manager and the machine's first process are refused in the command and in the child alike
[read `worktree_clone_forced_removal/the_never_end_set.rs:296-400`,
`worktree_clone_forced_removal/the_acts_shapes_and_endings.rs:96-110`].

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
`management-word` and `spawn-own-executable` [read `source_guard/no_self_invocation_rules_tests.rs:12-105`],
with four allow-list rows,
each naming a file and why nothing is started from it [read `source_guard/no_self_invocation_rules_tests.rs:116-150`].

The exception of 2026-11-24 is a start-*name* exception and nothing more:
its answer is "Lift it for the ZED hook only (Recommended)".
Its consequences begin "Only the zedlet's file name ... selects a root mode".
[read `doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md:40-50`].

## The ways worth weighing

Six ways are laid out.
The first four are the three the owner was offered and the one the owner pointed at;
the fifth and the sixth are the widening the repository's rule on options asks for
(`AGENTS.md` rule `YKZ`,
"each program and service the repository already runs,
an unconstrained resource").
Each way has the same subsections,
so a reader can compare them in the same order.

One note holds for all six,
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
  within sixty seconds the service stops its own socket and ends [read `OWN_WORKTREE_CHECK`,
  `service/service_server_batch_and_idle_limits.rs:105-109`,
  `service/service_server_own_worktree_question.rs:1-22`],
  and the journal of an instance whose units were stopped goes with them
  [read `service/service_units_of_removed_worktrees.rs:28-52`].
  So the record of how the removal came out dies with the instance that wrote it,
  unless the service writes that record where the removal's own folder names it.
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
  because its Git runs in the main checkout [read the four source lines in "What the service keeps open" above].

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
That is not today's shape:
the act hands the requester's own unit to a child of its own session,
and the arm the crate root builds answers the endings through `before_the_removal_acts`.
The seam is the same one [read `foundation/the_holders_a_forced_removal_hands_over.rs:200-262`,
`worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:386-404`].
A service that carries the rest is the requester of its own order,
and the rule spares the requester's own unit [read `worktree_clone_forced_removal/the_never_end_set.rs:153-176`].
That makes the spared half the service's own unit,
which is the service and every Git it starts,
a push among them [read `landing/service_work_git_handlers.rs:234-240`].
The unit that asked,
which is the command's own,
then sits outside the spared half,
so the service ends those tasks by a count.
That is what a removal of the command's own shell needs,
and no record has decided it:
the spare exists to keep a removal from ending the unit that asked,
and here the carrier is not in that unit.
The recorded ancestry the fork child is given is the command's,
so the service would need that ancestry handed to it in the message to spare what it must spare
[read `worktree_clone_forced_removal/the_detached_child.rs:47-52`,
`worktree_clone_forced_removal/caller_chain_walk.rs:1-18`].
This is the mechanism the way rests on and does not yet have.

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

The service's answer.
Where that answer is written is this way's own open choice,
and A1 makes it the hard one:
the child's answer is filed in the wrapper's record home today,
not in the service's journal [read `worktree_clone_forced_removal/the_detached_child.rs:745-770`,
`foundation/the_holders_a_forced_removal_hands_over.rs:316-336` for the two files' own doc].
A removal handed on before any plan has nothing that reads its answer today,
so this way must add a reader as well as a writer
[read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2213-2220`].

#### What happens when the carrier is not there

- Nothing listening:
  the command first makes the socket exist the way a first commit does,
  which is the provisioning four bullets back,
  then asks the manager for the instance and waits [read `service/service_client_reach_service.rs:1-80`,
  `service/service_provision.rs:1-8`].
  A2's instance is equally unprovisioned when the main checkout's commits have never needed one,
  so this is not a cost of A1 alone.
- No service manager:
  the sentence is "no service manager could be asked about this worktree's commit service,
  so nothing started it" [read `landing/service_messages_of_a_start_that_was_asked_and_did_not_come.rs:58`],
  and a commit there "changes nothing and ends with exit `1`" [read `package/git-policy/cli/SPEC.md:21866-21872`].
  A removal would inherit exactly that,
  which is what the owner's "no hard dependency" forbids as the base.
- A service of another release:
  it is asked to retire,
  and a service still there at the bound is ended once and waited for again
  [read `service/service_client_reach_service.rs:100-180`].
  A service whose protocol version is greater than this build's cannot be asked at all:
  the client answers `NoCommonVersion` and ends the command [read `service/service_client_reach_service.rs:163-166`,
  against `service/service_client.rs:12-20`,
  whose words cover a release whose protocol this build does read].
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
by its Git children and only while one runs [read the five source lines in "What the service keeps open" above].
For A1 the service is the worktree's own,
so its journal and its socket are the instance's own records and not the clone's.
It is inside its own never-end set,
because it is the requester,
and its unit is the unit the rule spares [read `worktree_clone_forced_removal/the_never_end_set.rs:153-176`].

#### What is stored for good

A protocol version above 12,
one more `ClientMessage` and its answers,
the claim's record with the moment the service took it over,
and the answer's file.
Under A1 the service's journal goes when its units are stopped
[read `service/service_units_of_removed_worktrees.rs:28-52`],
so the answer must not be kept there.

#### What it gives up

- The base the owner's decision names:
  an account with no service manager cannot carry a removal this way at all,
  so a second carrier must exist beside it,
  which makes two ways of carrying the same rest.
- A service whose protocol this build does not read cannot be asked,
  so a person who upgrades between two commands meets a refusal where the other ways meet nothing.
  The same holds of a build that serves a newer protocol than the running wrapper,
  which answers `NoCommonVersion` [read `service/service_client_reach_service.rs:163-166`].
- A destructive act inside a process whose stop the manager's stop,
  the service's three idle hours and `Restart=on-failure` decide.
- New work in a service that has never unmounted a dataset,
  asked a handler for anything,
  written a destruction plan or destroyed a clone.
- The spared-unit rule answered from the service's own requester identity,
  which puts the unit that asked outside the spared half and needs an ancestry the command holds.
- The order's own-claim refusal worked around in a second process that is not the fork child.

#### What it has in common with issue 6805's open question

Issue 6805 is open on the owner's decision between two ways of answering one question:
whether a command asks the service what it holds with a message of its own,
or says only what that command can prove.
Its round took the second way and left the first to the owner,
costing it as "a new client message and its answer,
a service that must hold the values for a repository no round has looked at yet,
and a command reaching the service on every command that meets such a record" [read `gh issue view 6805 --comments`,
kept in this run's `keep/` folder as `issue-6805-comments-2026-12-01.txt`].
The built reading is named `reading_in_the_service`,
and the command's reading `reading_in_a_command` [read `package/git-policy/cli/SPEC.md:18814-18820`,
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

```sh
# terminal one, in the checkout's root: a shell standing in the clone
cd .claude/worktrees/one
# terminal two, in the checkout's root: a build job beside it
( cd .claude/worktrees/one && exec make -j4 ) &
# terminal three, in the checkout's root
git worktree remove --force --force .claude/worktrees/one
```

In order:
terminal three takes the claim and reads the three holders
(terminal one's shell,
the build job,
and terminal three's own process),
weighs them,
finds that terminal one's shell and the build job are in its own unit and its own control group,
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
Terminal one's window is gone;
terminal three's output ended at the hand-over line and its exit was `1`.
A later command in any worktree prints the service's answer once,
if this way adds the reader the removal's record needs.

#### What the two records allow

The rule on self-invocation allows this way completely:
the wrapper starts no executable of its own,
and the process that acts is the one the manager starts from a unit the wrapper provisioned,
which is the shape the service already has [read `service/service_provision.rs:1-8`,
`package/git-policy/cli/README.md:10572-10579`].
No allow-list row of the scan is needed [read `source_guard/no_self_invocation_rules_tests.rs:116-150`].

The decision that systemd is no hard dependency allows it only as an enhancement,
since a carrier that exists only where a manager runs is a condition
[read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:137-147`].
So this way needs a second carrier beside it,
and that second is one of the other ways.

No decision exists for:
the message of its own,
the protocol version above 12,
the answer's home,
a destructive act in the service,
and the requester-unit half answered without a child.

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
which names `setns` as the call and the capabilities it needs;
the manual was read on this machine at 2026-12-01 and kept in this run's `keep/` folder].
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
[read `worktree_clone_forced_removal/the_never_end_set.rs:153-176`].
Because it has left the session and its parent is the command,
ending the shell that typed the command does not end it [read the guest arms,
`doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:1566-1589`].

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
No new home and no new reader:
it is the same pair of files,
written by a different process.

#### What happens when the carrier is not there

- No service listening:
  this way asks no service and no manager,
  so nothing of that state reaches it.
- No service manager:
  nothing of that state reaches it either.
  This is one of the ways the owner's base sentence allows unconditionally.
- Another release:
  the word is the wrapper's own,
  so the child is this release by construction,
  and no retirement path is needed.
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

#### What is stored for good

The hidden word in the wrapper's own argument grammar,
and one line and one exit status per hand-over.
Nothing else.

#### What it gives up

The owner's rule,
unless the owner gives a second exception:
the text of 2026-11-03 is "never" with one exception,
and a second makes it two [read `doc/planning/cli-git-no-self-invocation.md:49-64`].
One allow-list row follows in the scan,
for the file that starts the process,
and `clippy.toml`'s ban on `std::env::current_exe` can stay as it is because the file to start is already known
from the launcher's resolution inputs,
which is an identification use the scan allows in another file
[read `source_guard/no_self_invocation_rules_tests.rs:116-150`].
The word has no dispatch point in `main.rs` today and must be routed inside `invocation/management.rs`,
which may not use the removal's folder under the layout rule
[read `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1141-1146`].
And the order's own-claim refusal must be worked around.

#### Example

The same slot and the same three holders as way A's example.
Terminal three takes the claim,
reads the three holders,
forks,
execs itself with the hidden word,
waits for the line,
prints the line naming the new process,
and exits `1`.
The new process starts its own session,
takes the claim over,
reads again in the same namespace,
ends the build job and terminal one's shell,
asks the handler for the unmount,
writes the plan,
asks the act,
destroys the clone,
settles,
files its answer,
and ends.
Terminal one's window is gone before the unmount is asked;
the terminal three window shows the hand-over line,
and its prompt returns with status `1`.

#### What the two records allow

The rule on self-invocation forbids it as the rule stands:
"The wrapper never starts its own executable,
whether as a child ...",
with one exception for the ZED hook's name and nothing else [read `doc/planning/cli-git-no-self-invocation.md:49-64`].
This way needs a decision that does not exist:
a second exception,
for this one start.
The owner was offered that exception on 2026-12-01,
chose none of the three ways,
and asked for the service instead,
so nothing is decided about a second exception either way
[read `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6020-6045`].

The decision that systemd is no hard dependency allows it without condition,
because no manager and no unit takes part
[read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:86-147`].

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
because `clippy.toml` bans that call [read `doc/planning/cli-git-no-self-invocation.md:1504-1523`].
The wrapper already has one answer to "where is my file":
the launcher record the install writes,
which the service's own provisioning reads [read `package/git-policy/cli/README.md:10740-10750`,
`service/service_provision.rs`'s list of its parts].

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
which the account owns.

#### What happens when the carrier is not there

- No service listening,
  no service manager:
  nothing of those states reaches this way.
- Another release:
  a helper of another release beside this wrapper is a broken install,
  and there is no protocol and no retirement to tell the two apart.
  A missing helper is the same failure:
  the exec fails and the command must answer a refusal where way B cannot fail this way.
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

#### What is stored for good

A second installed program,
a second `[[bin]]` or a shipped file the archive carries,
its place in the install,
and the rule that the two are always shipped and installed together.

#### What it gives up

The one-executable decision:
the owner said "Bazel doesn't need to distribute as 2 bins.",
and the README states the archive holds that one executable,
"which is the only `[[bin]]` the crate declares" [read `package/git-policy/cli/README.md:10584-10585`,
`service/service_main.rs:1-12` for the same decision's words].
An install through `mise` or `cargo install` installs the crate's binaries;
a file that is neither would need an install step of its own,
and the repository says there is no install step to remember [read `service/service_provision.rs:16-18`].
Two programs also age against each other:
a helper of one release beside a wrapper of another is a state no protocol here names.

#### Example

The same slot and the same three holders.
The command ends nothing,
forks,
execs the helper,
waits for the line,
prints it,
exits `1`.
The helper takes the claim over,
leaves the session,
reads the same three holders,
ends the build job and terminal one's shell,
asks for the unmount,
writes the plan,
asks the act,
destroys the clone,
settles,
files its answer,
and ends.
Everything a person sees is way B's,
and what differs is what the machine has installed.

#### What the two records allow

The rule on self-invocation allows it:
the wrapper starts a program that is not its own executable,
so neither `own-executable` nor `spawn-own-executable` matches
[read `source_guard/no_self_invocation_rules_tests.rs:12-45` and `:90-106`].
The helper must still find its own path to report it,
which the launcher record answers.

The decision that systemd is no hard dependency allows it without condition,
as way B's section says.

No decision exists for a second shipped program,
and the one-executable decision of 2026-11-04 stands against it [read `service/service_main.rs:1-12`].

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
[read `worktree_clone_forced_removal/the_detached_child.rs:745-770`].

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

#### What is stored for good

Nothing new:
the same two files,
the same claim record,
the same line.

#### What it gives up

The hazard its own doc names:
the child is a copy of a threaded process,
so until an `execve` it "can safely call only async-signal-safe functions",
and this crate already carries that risk for the act after the plan
[read `worktree_clone_forced_removal/the_detached_child.rs:57-64`].
Way D puts the same risk on the whole rest,
which includes the unmount,
the plan and the destroys.
Its own controls show what a held allocator lock or a slow flush costs a child before it takes the claim over,
and the parent's bound answers that only by refusing
[read `worktree_clone_forced_removal/the_detached_child.rs:340-430`].

#### Example

The same slot and the same three holders.
The command takes the claim,
reads the three holders,
forks,
waits for the line,
prints it,
exits `1`.
The child starts its own session,
takes the claim over,
reads the same three holders,
ends the build job and terminal one's shell,
asks for the unmount,
writes the plan,
asks the act,
destroys the clone,
settles,
files its answer,
and ends.
The person sees way B's outcome,
and the machine runs a copied image instead of a fresh one.

#### What the two records allow

The rule on self-invocation allows it,
because no executable is started:
the child is the command's own copy,
and the rule's listed shapes are a child started from the executable,
a hook command,
a shim and a start-name dispatch [read `doc/planning/cli-git-no-self-invocation.md:49-64`].
The rule's own words do not reach a `fork`,
and the design page that adopted the start-again shape over a `fork` did so for the fork hazard and not for the rule
[read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2661-2690`].

The decision that systemd is no hard dependency allows it without condition.

No decision is missing,
which is this way's one advantage over ways A,
B,
C and E.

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
read on this machine at 2026-12-01 and kept in this run's `keep/` folder].
A pipe does not survive the manager's own start,
so the command would have to poll a file the carrier writes,
or the unit would have to be `Type=notify`,
which the wrapper's program does not speak today.

#### What ends the holders, and in which process

The unit's main process,
in place,
and its own unit is the spared half,
so the requester-unit question is answered in a process the manager started.

#### What the command prints, and with which status

The line round C4 proposes,
with the unit's name in place of a process number if the manager's answer names none,
then exit `1`.

#### What a later command reads

The carrier's answer and lines,
in the same pair of files the child writes,
if the carrier writes them there.

#### What happens when the carrier is not there

- No service manager:
  this way does not exist at all,
  and the removal has no carrier.
- A manager that answers slowly or refuses:
  the record's own reading says a defect of systemd is never a reason for a wrapper command to fail,
  to wait,
  or to tell a person to act
  [read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:16-30`].
- The unit stopped:
  a transient unit is not restarted,
  and a stop ends the carrier mid-removal.

#### Whether the carrier can be a holder, or inside the never-end set

Its working directory is the account's home,
because a user unit's default is that and this unit would set none.
It holds the clone only through whatever Git it starts.
It is the requester,
so its own unit is the spared half.

#### What is stored for good

A unit text or a transient unit's own name and properties,
and the hidden word,
which makes this way need way B's exception as well.

#### What it gives up

Everything way A gives up about a manager,
everything way B gives up about the rule,
and the pipe through which the command learns the claim was taken.

#### Example

The same slot and the same three holders.
The command takes the claim,
reads the three holders,
asks the manager for the unit,
waits for the file the carrier writes,
prints the line,
exits `1`.
The manager forks the carrier outside the command's tree;
the carrier takes the claim over,
reads the same three holders,
ends the build job and terminal one's shell,
asks for the unmount,
writes the plan,
asks the act,
destroys the clone,
settles,
files its answer,
and ends.
If the manager is not there,
nothing of this happens and the holders stand.

#### What the two records allow

The rule on self-invocation is grey here and must be read,
not assumed:
the wrapper writes a unit text that names its own program,
which is what provisioning already does with `@SERVICE_BINARY@` and a link,
and the manager starts it.
The rule's words are "The wrapper never starts its own executable",
and the scan's row for starting one is `Command::new` on the wrapper's own path
[read `doc/planning/cli-git-no-self-invocation.md:49-64`,
`source_guard/no_self_invocation_rules_tests.rs:90-106`].
A unit text is neither.
But the hidden word is the word way B needs,
and the scan's `management-word` row is about passing the management words to a process
[read `source_guard/no_self_invocation_rules_tests.rs:74-90`],
so whether a word written into a unit text counts is a question no record answers.
This page does not claim it does or does not.

The decision that systemd is no hard dependency allows it only as an enhancement,
and this way is a condition,
so it fails the base as way A does.

No decision exists for:
the hidden word,
the file the command polls,
and a unit the wrapper writes for anything but the commit service.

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

The promise the owner's 2026-12-01 answer rests on:
a two-force removal ends what stops the unmount.
Way F leaves the holder standing and asks a person to end it.
For an agent it is no way at all:
the shell an agent's command is typed in is a task of its own unit,
and the agent cannot close it and continue in the same run.
And the two steps are not atomic:
between them the clone stands mounted with no plan and a claim with no owner.

#### Example

The same slot and the same three holders.
The command takes the claim,
reads the three holders,
ends the build job in place if it may,
refuses with a sentence naming terminal one's shell and its own shell,
and exits `1`.
The person closes terminal one and the terminal they typed the command in,
opens a terminal,
and runs the same command.
It takes the claim,
finds no holder,
asks the unmount,
writes the plan,
asks the act,
and destroys the clone.

#### What the two records allow

The rule on self-invocation allows it trivially:
nothing is started.

The decision that systemd is no hard dependency allows it,
and it needs no manager.

No decision is missing,
and none is needed for the thing this way does not do.

## Every other process this package runs, and whether it could carry the rest

The rule on options asks for every program and service the repository already runs to be weighed
(`AGENTS.md` rule `YKZ`).
Below is each one this package runs or has started for it,
and whether it could be the carrier.

- The commit service of one worktree,
  `monochromatic-git-policy-cli@<instance>.service`,
  started by the manager when a connection arrives.
  Weighed as way A.
- The commit service of the releases before one service per worktree,
  `cli-git.service`.
  A command asks it to retire and waits for it to be inactive [read `package/git-policy/cli/README.md:10764-10771`].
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
- The event filter and the merge device [read `package/git-policy/cli/README.md:3393-3430`].
  Neither is a process:
  one is a rule the handler reads,
  the other is a run claim and a mark under `/run`.
  They cannot carry anything.
- The folder of unanswered requests,
  and the nudge,
  which is off [read `package/git-policy/cli/README.md:3430-3500`].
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
  the shadow pool and the rule warm [read `package/git-policy/cli/README.md:10865-10875`,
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
- `doctor`'s root-once commands [read `package/git-policy/cli/README.md:3374-3384`].
  It prints them and runs none.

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

What no way changes:
the child after the plan is reached only from the act,
which is asked only after the entry's unmount and plan,
so a holder that stops the unmount is met by no child today
[read `worktree_clone_forced_removal/the_act_the_removal_asks_for.rs:386-404`,
`worktree_clone_removal_proof_and_plan/removal_completion.rs:185-196`,
`worktree_clone_forced_removal/the_childs_act.rs:250-266`].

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
Effort to build is a cost and never a reason to rank a way lower.

**Ranking:
B > D > C > A > E > F.**

- B above D:
  both carry the whole rest,
  neither needs a manager,
  a service or a new installed file,
  and both file their answer in the same place.
  B's carrier is a fresh image of the program,
  so the hazard D inherits goes:
  D's child is a copy of a threaded process that may call only a few functions until an `execve`
  [read `worktree_clone_forced_removal/the_detached_child.rs:57-64`],
  and the crate's own controls show a held lock or a slow flush stopping such a child before it takes the claim
  over [read `worktree_clone_forced_removal/the_detached_child.rs:340-430`].
  D wins on cost,
  which is not what ranks it,
  and B wins on what it delivers:
  the same removals without that hazard.
- D above C:
  both deliver the removal on an account with no manager,
  and D needs nothing installed that is not installed today.
  C makes the archive and the install carry a second program,
  so a person meets a new failure the tool cannot repair:
  a helper missing,
  or a helper of another release beside this wrapper,
  refuses a removal that D and B always carry.
  D's cost is the fork hazard;
  C's is a shipped artifact and a new person-facing refusal.
- C above A:
  both give a fresh process of the same program with no forked-lock hazard.
  C works on an account with no service manager and A does not,
  and the owner's decision makes that base the one that must work
  [read `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:137-147`].
  A's carrier is also a process whose stop the manager decides,
  whose life ends after three idle hours,
  and which would have to answer the spared-unit rule from a requester identity that is not the command's,
  a mechanism this page states and no record decides.
  C answers all three with a plain fork and an exec:
  its carrier is the command's own child,
  it is the requester the rule expects,
  and nothing outside the removal decides its stop.
- A above E:
  both need a manager,
  so both fail the base the same way.
  A needs no exception to the rule on self-invocation,
  and its carrier is already provisioned by the first commit and speaks a protocol with a version and a
  retirement path for another release [read `service/service_client_reach_service.rs:100-180`].
  E needs the hidden word,
  which is way B's rule exception,
  and it has no pipe through which the command can learn that the claim was taken over,
  because a `Type=simple` unit's start is the manager's fork and nothing more
  [read `systemd.service(5)`'s `Type=simple` paragraph].
- E above F:
  E ends the holders and finishes the removal with no person in the loop,
  which is what the owner's 2026-12-01 answer rests on.
  F ends nothing a person would have to end,
  writes a refusal instead,
  and asks for a second command whose state between the two steps is a clone mounted with no plan
  and a claim with no owner.
  For an agent F is no way at all.

Two facts the ranking does not weigh,
and the owner may:
the commit service is the way the owner pointed at,
and it is the only way that needs nothing new installed and no exception to the rule.
The ranking weighs delivery,
and its reason is that the owner's base sentence is a condition on delivery.

## What nobody measured

Each of these is a fact a way's cost rests on and no command or arm produced.
None is filled from memory.

- Whether the service's Git children hold the clone in a way that refuses the handler's unmount.
  The five source reads say they run in the worktree;
  the guest arms show a holder in one namespace refusing an unmount in that namespace,
  and no arm ran a service
  [read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:1427-1496`].
- Which session a service process sits in.
  Its parent and the absence of a PAM session are read from the manuals;
  the session's identity is stated nowhere this round read,
  and the correction of 2026-12-01T16:15:17-05:00 leaves that to a design round
  [read `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6024-6045`].
- How long a whole two-force removal takes,
  and so whether it fits inside the service's `TimeoutStopSec=` and its sixty-second worktree check.
- Whether a transient unit the manager starts would run in the command's mount namespace.
  The manual's default for a user unit is no private mount namespace,
  and no arm read a unit's namespace on this machine.
- Whether the removal's rest can run at all in a process that is not the command's child:
  no arm ran the removal from a unit,
  a service or a helper.
- Whether a service can take the claim over inside the bound a command would wait under.
  `take_claim_over` reads folders and writes a file;
  the fork child's own controls measure a bound for that read and not for a service's.
- Whether a message of its own,
  a protocol version above 12 and an answer's file are the right shape for a removal.
  Issue 6805's round weighed the same question for a read-only message and measured neither way's cost.
- How a command learns that a manager-started carrier holds the claim,
  short of a file to poll.
- Whether the manager would start a unit whose `ExecStart=` is the wrapper with a hidden word,
  and how long that takes.
- The size of the holder read the removal makes,
  which the design page already lists as unmeasured
  [read `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2358-2372`].
- Whether a forked carrier is killed when the command's own unit or scope ends.
  A transient scope ends with its last member,
  and no arm read what a manager does with a member that outlives the command.
- Whether the post-plan fork child can take the claim over from a carrier rather than from the command.
  No arm exists.

## The questions for the owner

Two questions.
The second is asked only if the first answers the service,
which is what makes it separate and not a bundle.
Neither has been put to the owner.
The reader of another model this page's Status names has read the page and its findings are folded in,
so the two questions go to the owner next,
each written whole so it can be asked without this page.

### Question one: which process carries the rest

Asked:
your 2026-12-01 answer says a two-force removal "ends in place what it may,
or starts the wrapper again as a new program for the rest and exits 1 after that program's first line",
and the round that came to build it stopped at your rule that the wrapper never starts itself.
You then asked "Don't we already have the service?".
Six ways are laid out and ranked in the page this comes from.
Which holds for this one start?

The options,
best first.

- **B:
  one more exception to your rule (Recommended).**
  How it works:
  the command forks and starts its own executable with a hidden word naming the slot,
  the two forces and the claim;
  the new process starts its own session,
  takes the slot's claim over,
  ends the holders the command may not,
  and makes the rest of the removal with no manager and no new program.
  Stores for good:
  the hidden word in the wrapper's argument grammar,
  and one line and one status per hand-over.
  Gives up:
  your rule's "never" becomes two exceptions,
  the source scan gains one allow-list row,
  and the word has a route of its own.
  Example:
  a shell standing in `.claude/worktrees/one` and a build job beside it are the holders;
  you run `git worktree remove --force --force .claude/worktrees/one`;
  the command prints one line naming the new process and exits 1,
  and that process ends both holders and destroys the clone.
- **D:
  a fork with no exec,
  as the child after the plan is today.**
  How it works:
  the command forks,
  the child starts its own session,
  takes the claim over,
  and makes the rest,
  exactly as the child after the plan does today.
  Stores for good:
  nothing new;
  the same two files the child already writes.
  Gives up:
  the child is a copy of a threaded program and may call only a few functions until it starts a new program,
  which is a hazard the crate already carries once and would carry twice.
  Example:
  the same slot and holders;
  the command prints the line naming the child and exits 1,
  and the child ends both holders and destroys the clone.
- **C:
  a helper program installed beside the wrapper.**
  How it works:
  the command forks and starts a second installed program,
  which takes the claim over and makes the rest.
  Stores for good:
  a second shipped program and the rule that the two are always installed together.
  Gives up:
  the one-executable decision ("Bazel doesn't need to distribute as 2 bins."),
  and a person meets a new refusal when the helper is missing or of another release.
  Example:
  the same slot and holders,
  with the same output as B,
  and two programs in the install.
- **A:
  the commit service carries the rest,
  by a message of its own.**
  How it works:
  the command sends the slot's own commit service one new message and exits 1;
  the service takes the claim over,
  answers,
  ends the holders,
  and makes the rest.
  Stores for good:
  a protocol version above 12,
  one more message and its answers,
  and the file the answer is kept in.
  Gives up:
  the rule that spares the unit that asked would have to be answered from the service's own identity,
  which puts that unit outside the spared half and needs an ancestry the command holds,
  and no record decides that;
  an account with no service manager has no carrier at all,
  which your "no hard dependency" answer makes the base that must work;
  and a destructive act runs in a process whose stop the manager decides.
  Example:
  the same slot and holders,
  where that worktree's service is running because a commit once needed it;
  the command prints one line naming the service and exits 1,
  and the service ends both holders and destroys the clone.
  On a machine with no manager,
  nothing ends and nothing is destroyed.
- **E:
  a unit of the account's own service manager.**
  How it works:
  the command asks your service manager for a unit that runs the wrapper with a hidden word,
  and waits for a file that unit writes.
  Stores for good:
  a unit the wrapper writes for something other than the commit service,
  and the hidden word.
  Gives up:
  what A gives up about a manager,
  plus what B gives up about the word,
  plus the pipe that tells the command the claim was taken.
  Example:
  the same slot and holders,
  where the manager forks the carrier outside your terminal;
  with no manager,
  nothing ends and nothing is destroyed.
- **F:
  the person's next command.**
  How it works:
  the command ends what it may,
  names each holder it may not end,
  exits 1,
  and starts nothing;
  you close that shell and run the command again.
  Stores for good:
  nothing.
  Gives up:
  the promise that a two-force removal ends what stops the unmount,
  and for an agent it is no way at all.
  Example:
  the same slot and holders;
  you close the shell standing in the clone,
  open a terminal,
  and run the same command again,
  and it finishes.

### Question two: if the service carries it, which worktree's service

Asked only if question one answers the service.
The service is one per worktree and refuses a message about another worktree's Git directory,
so the choice changes where the answer is kept and what the carrier's own unit is.

- **The service of the slot being removed (Recommended).**
  How it works:
  the removed worktree's own service takes the claim and makes the rest.
  Stores for good:
  the answer,
  in a file the removal's own folder names,
  because that instance's journal is removed when its units are stopped.
  Gives up:
  an instance that exists only if a commit in that worktree once needed it,
  and an answer that must be written outside the instance's own journal.
  Example:
  `.claude/worktrees/one`'s service ends the holders and destroys `.claude/worktrees/one`.
- **The service of another worktree of the same repository,
  such as the main checkout's.**
  How it works:
  the main checkout's service takes the claim and makes the rest,
  and its units and journal outlive the removal.
  Stores for good:
  the same message and answer,
  and one rule changed:
  a message about another worktree is allowed.
  Gives up:
  the check that keeps one service per worktree meaningful,
  which refuses a message about another worktree's Git directory today.
  Example:
  the main checkout's service ends the holders and destroys `.claude/worktrees/one`,
  and its answer is read from the main checkout's journal afterwards.

## What this page did not verify, and what it did not run

- No build,
  no test,
  no container and no guest ran for this page.
  It compiled nothing,
  changed no source file,
  and rented no machine.
- No command of this round asked this account's own commit service,
  its units or its service manager for anything,
  and no `systemctl` or `systemd-run` verb was run at all.
  What the service does is read from its source and from the README,
  SPEC,
  the manuals and the records named above.
- What ran:
  `git` with reading and committing verbs,
  `rg`,
  `awk`,
  `sed`,
  `wc`,
  `head`,
  `grep`,
  `date`,
  `gh issue view` for issue 6805,
  `man` for the two systemd pages and `setns(2)`,
  `python3` on this page's own quotation checker and on the script that printed each cited range,
  and the repository's linter.
- The claims about the kernel and the pool rest on the guest arms the unmount page reports;
  this round ran none of them.
- `systemd.service(5)`,
  `systemd.exec(5)` and `setns(2)` were read on this machine on 2026-12-01,
  and the two systemd pages' text and issue 6805's page are kept in this run's `keep/` folder so a reader can
  check the sentences this page quotes.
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
  The quotation checker compares all three quoted blocks with their sources,
  the citation checker holds on every one of its rows,
  and the linter answers no finding at this tree.
