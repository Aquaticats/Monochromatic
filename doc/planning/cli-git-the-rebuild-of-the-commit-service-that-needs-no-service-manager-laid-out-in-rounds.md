# The rebuild on `main` of the commit service that needs no service manager, laid out in rounds that share no file

## Status

Unapproved and non-final:
an unapproved proposal written by a Pi run on 2026-12-02 whose completion the owner declares.
It is a plan and builds nothing:
it changes no source file,
no test and no page of the package.
It lays out,
as rounds,
the rebuild of the twelve states of issue 6386 on `main`,
from the survey of the unmerged branch,
written on 2026-12-02 by a round that built nothing and changed nothing.
The branch is
`origin/refactor/git-policy-cli-commit-service-is-started-by-the-wrapper-itself-and-needs-no-service-manager`,
tip `7683cdd75f`.

The route it plans is the coordinating session's choice,
with the owner's veto open:
the branch is not merged,
and its states are built again on `main` in the rounds below,
using the branch's own tests as the specification of each state.

`main` was read at `1a9604afbb`,
the commit this worktree came with,
whose `package/git-policy/cli` tree is the same object as the survey's at `c5a6301791`:

```sh
# in the worktree, at the commit this page was written at
git rev-parse 1a9604afbb:package/git-policy/cli
git rev-parse c5a6301791:package/git-policy/cli
# 41aa63faaaadaefdaee34e0a73f3d2c00117b9ec for both
```

So no line of the package's code moved under the survey's citations.
That is a fact about the tree and not a substitute for reading the rows:
every path and line below was read again at that base,
and each says what it holds there.
Every line and control this page names still stood at `origin/main`'s `06267488ab`,
and once more at its `aac197c6b8`,
whose `package/git-policy/cli` tree is the same object as `06267488ab`'s
(`290683c70e`),
so nothing under the package moved between them.
Two kinds of exception the last section names:
`a_signed_commit_replaces_a_running_0_5_4_service_whose_program_was_deleted`
moved from `binary/binary_service_upgrade_tests.rs:133` to `:139` when a round on `main` began quoting the program
path its own words print,
and round C2's control names `:139`;
and the line numbers this page gives for `SPEC.md` and `README.md` are the base's,
while those two pages have moved in forty-six and forty-three commits since,
so round E1 finds each sentence by its text and not by its number.

## What a person needs to follow this page

Three records stand under the rounds and are read whole before the first brief:

- The decision:
  `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`.
  Its words are quoted in "What the decision's words decide about the first change".
- The survey of the branch,
  read on 2026-12-02 by a round that built nothing and changed nothing,
  and summarised in issue 6386's own comment of that day:
  it named twenty-four states,
  each with the branch's tests,
  `main`'s code and a control or `NONE`,
  and the rows are restated in this page's "Which survey rows still hold at this base" with the code path and the
  control read again at this base,
  so nothing here rests on the survey alone.
- The branch itself:
  `origin/refactor/git-policy-cli-commit-service-is-started-by-the-wrapper-itself-and-needs-no-service-manager`,
  tip `7683cdd75f`,
  whose design page is `doc/planning/cli-git-commit-service-without-a-service-manager.md` on that branch
  and whose tests are the specification of every state below.

The package's guide says how a round's code and tests are laid out,
how a control is shown to work,
and what the size budget asks of a change that touches an area:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
sections "The size budget,
and cutting as you go",
"Show that a guard works" and "One round's check,
clippy and tests run on a rented machine".
Every round below is a change of that package,
so every round runs its check,
its clippy and its tests on a machine it rents and destroys,
and compiles nothing of that crate on this workstation
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Demanding work goes to rented machines,
the firewall is opened beforehand,
and paused rounds resume by search").

## What the decision's words decide about the first change

The survey ends on the choice the first change turns on:
"the base's own start is a second way to start a service beside `main`'s,
or the removal of `main`'s provisioning,
both unit templates and the D-Bus client" (survey report,
"What the table says for each of the three ways forward").

Four passages of the decision bear on it.

The owner's direction:

> Remove systemd as a hard dependency.
> Bazel doesn't need it.

(`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:21` to `:22`.)

What the session read that direction to require:

> The commit service is started,
> found,
> replaced and stopped by the wrapper itself,
> as Bazel's client does with its server.
> The wrapper is whole on a machine with no systemd,
> and on one that has it,
> no commit depends on it.

(`:94` to `:100`.)

The owner's answer about the manager's own part:

> Progressively enhance.
> You can also test on Alpine.

and the session's reading of it,
recorded in the same record:

> the base is the wrapper whole with no manager;
> where a manager is present the wrapper may use it to do better,
> never as a condition;
> the base's behaviour is what happens whenever the manager is absent,
> slow,
> refusing or in error;
> no enhancement writes a unit file or asks for a reload.

(`:134` to `:143`.)

And the question that was withdrawn,
which settles that a manager is still asked where there is one:

> a manager is asked where there is one,
> as an enhancement,
> and the detached start follows with no message where there is none;
> what the branch removed is the manager watch with `zbus` and `bumpalo`,
> not the enhancement.

(`:180` to `:187`.)

### What those words decide

They decide the end state of the rebuild,
in three parts:

- The wrapper starts,
  finds,
  replaces and stops the service itself,
  so a commit is served on a machine with no manager at all (rows `S1` to `S4`,
  `S6`,
  `S9`).
- No enhancement writes a unit file and none asks for a reload,
  so `main`'s provisioning cannot remain in any form:
  its two templates,
  `service_provision*` and the D-Bus client are a way of starting a service that is only available where a manager is,
  and that writes the very files the decision names.
  That is the survey's second option become a requirement,
  not a choice.
- A manager is still asked where there is one,
  as an enhancement,
  so the base's start keeps a manager path and that path writes no file and asks no reload.

They therefore decide the removal,
and they decide that the enhancement exists.
They do not decide three things:

1. Whether the enhancement may create a transient unit (a scope) through the manager's own client program.
   "no enhancement writes a unit file" names a file,
   and a transient unit is a unit that has none;
   the branch read that as allowed and built it through `systemd-run --user --scope`,
   and no owner answer says so in words.
   This is the owner question "Whether the enhancement may create a transient unit" below.
   Only round C1 waits for it.
2. In what order the two may land in `main`'s tree.
   The words say what a release does,
   not what an intermediate merge may hold.
   This page decides that,
   in "The order,
   and what may run beside what",
   because a plan's order is the plan's own business and the release pass is the session's to schedule;
   no owner question is owed for it.
3. What `main`'s three management commands become when nothing provisions.
   `service settle-earlier-batches` and `service stop-units-of-removed-worktrees` keep working by reading the
   service's own records and by asking a manager of this session only to stop a unit an earlier release loaded,
   which is neither a unit write nor a reload.
   That costs the rounds below one file each and loses nothing,
   so by the project's rule for a state nobody has met it gets a sentence and no round of its own
   (`AGENTS.md`,
   "Size a remedy to its state:").
   Rounds B1 and C2 own those files.

### The order this page chooses, and why it is not the decision's to make

The removal and the base cannot land in one merge here:
one round holding the route,
the start,
the detached process,
the marker,
the log,
the note,
the deletion of nineteen release files and the two guards is not a change one agent can carry,
and the package's own rule for a guard says every control is shown red before its code
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"Show that a guard works").
So the rounds build the base beside `main`'s provisioning first (waves one to five),
then move every path that provisioned onto the base (round D1),
and then delete the manager-only code (round D2).
Between D1's merge and D2's merge `main` writes no unit file;
before D1's merge it does,
and the base already serves a machine with no manager.

The cost of that order,
stated plainly:

- Between A1's merge and D2's merge there are two ways to start a service,
  and a release cut from that window would carry both,
  which the decision's words forbid of a release.
  So no release is cut from `main` in that window;
  if a release must be cut there,
  D1 and D2 come first and the base waits,
  which costs the window its base and nothing else.
- The two ways are each other's test burden for as long as they both stand:
  `binary_service_no_manager_tests.rs` is reversed by A1 and proves the base,
  and `binary_service_provision_tests.rs` still proves the manager path until D2 deletes both it and that path.

## The recorded sentence on self-invocation, and how the base stands with it

The project recorded,
on 2026-11-03,
a sentence of its owner:

> "We should never invoke ourselves recursively.
> That's bad design.
> Audit,
> remove,
> and ban that design aggressively."

It is recorded in three places,
and each says what it was said about.

The first,
its home,
`doc/planning/cli-git-no-self-invocation.md`,
opens with the incident of release 0.5.26 and states the rule as built:

> The wrapper never starts its own executable,
> whether as a child,
> as a Git hook command or `-c` argument,
> as a shim it writes,
> or through dispatch on the name it was started as (`argv[0]`),
> with one exception the owner answered on 2026-11-24

and the exception named there is "the installed ZED history event's own file name"
(`doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md`).
The incident it answers is Git starting the wrapper from a path the wrapper wrote,
and a program the wrapper did not start being asked to explain a failure.

The second,
the specification's section "The wrapper never starts itself as Git",
`package/git-policy/cli/SPEC.md:18153`,
is about the search for the real Git:
"nothing it starts as Git may be a monochromatic-git-policy-cli wrapper".

The third,
`doc/decision/cli-git-typed-network-command-next-step-at-a-new-host-key.md:37` to `:43`,
is about a typed network command:
the owner was shown that a wrapper program used as OpenSSH's `SSH_ASKPASS`,
or as the ssh Git starts,
is that shape,
and answered "Never (Recommended)" to both.

The mechanical ban that stands beside them is
`package/git-policy/cli/src/native/source_guard/no_self_invocation_tests.rs`,
`the_release_code_never_starts_the_wrapper_or_writes_shell_text`,
which refuses `current_exe` and `/proc/self/exe` in release code,
except in two files whose exceptions say "identification only ... nothing is started from it"
(`no_self_invocation_rules_tests.rs`,
the `ALLOWED` list),
and refuses `Command::new(` over a path whose name reads as the wrapper's own.

### How the base stands with it

The base starts the wrapper's own executable as a child:
one command forks,
the middle process forks again,
and the server is `execv`'d from the wrapper's own path
(branch `service_server_start_spawns_a_detached_process.rs`,
`Detached { program, arguments, log }`).
That is the act the sentence bans,
in the sentence's own words:
"starts its own executable ... as a child".
Two records say so from the other side:

- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5991`
  quotes the same sentence while asking how a removal's rest is started,
  and the owner answered "Don't we already have the service?",
  after which the record says "the rule that the wrapper never starts itself stands as it is".
- The same record's 2026-12-01 note says a round "stopped at the guard" when it tried to start the wrapper again,
  and that the question went back to the owner with the commit service weighed in it.
  That question is still open.

The decision of 2026-11-12 says the opposite of the sentence for this one start:
"as Bazel's client does with its server" (`:96`),
and Bazel's client `execv`s `bazel` itself.
`main` today does not meet either reading cleanly:
its unit names the per-user program link,
not the release's absolute path,
and the manager starts that link,
so the wrapper writes a link to its own executable and another program starts it
(`service_provision_the_unit_texts.rs:57` to `:66`,
"the per-user link and never the absolute path").

As written,
the two cannot both hold:
one says the wrapper never starts its own executable as a child,
and the rebuild's base is exactly that act.
The plan does not decide it.
It says what each round waits for and writes the question whole.

The rescue the branch's code does not take,
and that a later round could:
the guard's exceptions exist for files that read the path and start nothing,
so a base that starts a server named by the *install* record
(`service_provision_which_program_the_install_is.rs`)
rather than by the running process's own path would still be the wrapper's own executable started as a child,
which the sentence bans by its first clause,
exception or not.
So no reading of the guard's code settles it:
only the owner can.

## Which survey rows still hold at this base

Twenty-four rows were surveyed:
ten are `KEPT`,
twelve are `ROUND` and two `SENTENCE`.
Each is read again here at `1a9604afbb`.
Since the package's tree is the same object at this base,
the survey's base and `origin/main`,
no row's code path could have moved,
and every line named below was read to confirm it.
No row changed.

### `S1`, a commit with no manager starts the service itself and writes no unit file | ROUND

Holds as surveyed.

- The refusal:
  `package/git-policy/cli/src/native/landing/service_route.rs:303` `choose_route_or_reason`,
  returning `Err(NoRoute::NoServiceAndNoManager)` at `:342`,
  with `NoRoute::NoRuntimeDirectory` at `:305` for the other cause.
- The provisioning:
  `service/service_provision.rs:401` `provision`,
  `service/service_provision_the_unit_texts.rs:65` `unit_texts`,
  `service/service_provision_the_calls_to_the_manager.rs:43` `ask_manager`,
  and `service/systemd_dbus.rs`,
  whose `Bus` speaks to `org.freedesktop.systemd1`.
- `main`'s control,
  asserting the refusal:
  `binary/binary_service_no_manager_tests.rs:83` `a_commit_with_no_service_manager_stops_plainly_and_changes_nothing`,
  `:95` the exit code 1,
  `:96` "this commit was not made",
  `:91` the removed `XDG_RUNTIME_DIR`.
- The branch's controls,
  which are the specification:
  `binary/binary_service_starts_tests.rs:76` `a_first_commit_starts_the_service_itself_and_writes_no_unit_file`,
  `:179` `a_start_that_cannot_greet_names_its_log`,
  `source_guard/no_start_at_login_tests.rs:153` `no_release_code_writes_a_unit_or_starts_a_service_manager`,
  `:183` `no_release_code_names_a_manager_member`.
- A control for the state on `main`:
  `NONE`.

### `S2`, one service per worktree | ROUND

Holds as surveyed:
the state is `main`'s through the manager and only there.

- `service/service_instance.rs:83` `instance_of` names one instance per worktree from its Git directory.
- Controls:
  `landing/service_route_tests.rs:329` `two_worktrees_are_routed_to_two_services`,
  and `binary/binary_service_provision_tests.rs`.
- `main` has no control for two simultaneous clients finding one service,
  because no client starts one.
- The branch's controls:
  `binary/binary_service_starts_tests.rs:101`,
  `:123`,
  `service/service_commit_starts_the_server_tests.rs:16`.

### `S3`, the start's marker names its owner | ROUND

Holds as surveyed:
`NONE` on `main`.

- `main` starts no service from a command,
  so it has no marker and no takeover.
- `source_guard/service_lock_inventory_tests.rs` names every lock-like mechanism of the tree and has no marker in it
  (its only `marker` is `REASON_MARKER`,
  the comment a kept lock must carry).
- The branch's controls:
  `service/service_server_start_by_the_wrapper_tests.rs:14`,
  `:27`,
  `:171`,
  `:209`,
  `:80`.

### `S4`, the server is a detached process with its own session and its own log | ROUND

Holds as surveyed.

- `main` starts the service as a unit,
  so no `setsid`,
  no log file and no start arguments exist:
  `rg --line-number 'setsid|pre_exec' package/git-policy/cli/src/native` answers only `start_probe/`,
  the ZFS start probe's own process groups.
- `main`'s greeting half:
  `service/service_client_listen_and_ask_to_retire.rs` reads a `Welcome`,
  `service/service_client_connect_within_a_bound.rs` bounds the connect
  (`service_client_connect_within_a_bound_tests.rs:254`).
- The branch's controls:
  `service/service_server_start_spawns_a_detached_process_tests.rs:31`,
  `:51`,
  `service/service_server_start_by_the_wrapper_tests.rs:38`,
  `:65`,
  `:128`,
  `service/service_commit_starts_the_server_tests.rs:39`.

### `S6`, the service keeps its own bounded log, and the journal beside it | ROUND

Holds as surveyed:
`NONE` on `main`.

- No release file names `LOG_BYTES_KEPT` or any log cap.
- `main`'s journal sink writes natively only when standard error is the journal's stream,
  which its control asserts:
  `service/journald_native_tests.rs:245` `standard_error_that_is_not_the_journal_keeps_the_plain_line`.
- The branch's controls:
  `service/service_server_log_file_of_an_instance_tests.rs:14`,
  `:22`,
  `:36`,
  `service/journald_native_tests.rs:572`,
  `:590`,
  `binary/binary_commit_timing_tests.rs:1406`.

### `S9`, the pid note names the process, and only that process is ended | ROUND

Holds as surveyed:
`NONE` on `main`.

- `main` ends a unit through the manager (`systemd_dbus.rs`,
  `StopUnit`) and asks its `ActiveState`
  (`service/service_is_gone_after_a_stop.rs:46`).
- `pidfd` appears in the tree only in `start_probe/probe_processes.rs:137`,
  the ZFS probe's own child.
- The branch's controls:
  `service/service_server_pid_note_of_an_instance_tests.rs:15`,
  `:29`,
  `:40`,
  `:53`,
  `service/service_ended_through_a_pinned_handle_tests.rs:38`,
  `:56`,
  `:78`,
  `:99`.

### `S10`, `service stop` | ROUND

Holds as surveyed.

- `main`'s service namespace is `status | settle-earlier-batches | stop-units-of-removed-worktrees`
  (`invocation/management_arguments.rs:77`),
  and its parser refuses any other word
  (`invocation/management_arguments_tests.rs:353`,
  `:373`).
- The failure text sends a person to `systemctl --user restart`
  (`binary/binary_commit_when_the_service_stops_tests.rs:499` asserts `words.contains("restart")`,
  and the words are built in `landing/service_messages_what_a_failure_gives_a_person.rs:36`,
  `:73`).
- The branch's controls:
  `invocation/management_service_stop_tests.rs:55`,
  `:89`,
  `:104`,
  `:122`,
  `:137`,
  `:187`,
  `invocation/management_arguments_tests.rs:326`.

### `S14`, a newer service is kept and an older one replaced | ROUND

Holds as surveyed:
`NONE` for the order.

- `service/service_client_listen_and_ask_to_retire.rs:528` `ask_to_retire` asks whatever answered to retire,
  and no file of `main` compares two releases (`service_release_order` answers no file).
- `main`'s nearest controls:
  `service/service_client_reach_service_tests.rs:657`,
  and the branch's own `:114` `a_service_of_another_release_is_asked_to_retire`,
  which is the branch's test and not `main`'s.
- The branch's controls:
  `service/service_release_order_tests.rs:8`,
  `:30`,
  `binary/binary_service_starts_tests.rs:292`,
  `:328`,
  `:162`.

### `S15`, a manager, where this session has one, is an enhancement only | ROUND

Holds as surveyed:
`NONE` on `main`.

- `main`'s manager is the only way a service starts:
  `service_provision.rs` and `systemd_dbus.rs`,
  as at `S1`.
- No release file names `systemd-run`,
  so there is no probe and no plain fallback.
  The `systemd-run` hits in release code are `checkout_boot_units/`'s boot units and advice strings
  (`worktree_clone_forced_removal/the_refusal_sentences.rs:450`),
  not a service start.
- The branch's controls:
  `service/service_server_start_through_the_manager_tests.rs:56`,
  `:73`,
  `:103`,
  `:129`,
  `:170`,
  `binary/binary_service_starts_tests.rs:233`,
  `:261`,
  `service/service_server_start_by_the_wrapper_tests.rs:231`,
  `:305`.

### `S16`, the route is the runtime directory, the worktree and the program; no bus takes part | ROUND

Holds as surveyed.

- `main`'s route requires the bus:
  `landing/service_route.rs:323` reads `session_bus_path`,
  `:342` is the no-service-and-no-manager refusal,
  `:305` the no-runtime-directory one.
- `main`'s two kept halves:
  `landing/service_route_tests.rs:207` `an_existing_socket_is_used_as_it_is`,
  `:286` `anything_less_has_no_route`,
  and the provisioning arm asserted at `:250` `the_bus_and_the_program_mean_provisioning`.
- `main` has no `~/.run` fallback:
  `RouteInputs` carries no such folder and
  `choose_route_or_reason` answers `NoRoute::NoRuntimeDirectory` without a runtime directory.
- The branch's controls:
  `landing/service_route_tests.rs:53`,
  `:70`,
  `:86`,
  `service/service_commit_starts_the_server_tests.rs:8`,
  `service/service_host_of_a_worktree_tests.rs:8`,
  `:27`,
  `:39`,
  `:50`,
  `landing/service_commit_input_notes_and_embedded_commit_tests.rs:25`.

### `S17`, `service status` names another account's address and a queue that is no answer | ROUND

Holds as surveyed:
two thirds of it is `main`'s.

- `landing/service_route_what_the_status_answers.rs:173` `service_status`,
  `:214` `Answered::Greeted`,
  `:219` `Answered::SaidNothing`,
  `:230` `Answered::Nothing`,
  and `:86` `asking`,
  which maps a foreign holder onto `Answered::Nothing`.
- `main`'s control:
  `landing/service_route_tests.rs:497` `the_status_of_an_unreachable_git_directory_says_the_cause`,
  and none for the two queue states.
- The branch's controls:
  `landing/service_route_tests.rs:290`,
  `:232`,
  `:263`.

### `S18`, a commit whose service is frozen before its greeting still lands | ROUND

Holds as surveyed:
`NONE` where no manager answers.

- `binary/binary_commit_when_the_service_stops_tests.rs:465`
  `a_commit_whose_service_stopped_names_the_wait_and_leaves_the_staged_work`:
  `SIGSTOP` at `:474`,
  exit 1 asserted at `:495`,
  the ten-second wait at `:499`,
  "was not made" at `:504` and "restart" at `:516`.
- With a manager that answers,
  `main` does better:
  `service/service_client_reach_service_tests.rs:974`
  `a_running_unit_that_greets_nothing_is_asked_to_restart_once_and_the_service_is_reached`,
  through `RestartUnit` (`systemd_dbus.rs`).
- The branch's controls:
  `binary/binary_commit_when_the_service_stops_tests.rs:333`,
  `:541`,
  `:588`.

### `S13`, a live-but-silent service is waited for, and a frozen one is told from it | SENTENCE

Holds as surveyed.

- `main` has a protocol heartbeat,
  not a beat file:
  `service/service_server_beats_while_recovering_tests.rs:279`,
  the assertion "a service that is recovering still proves it lives,
  once a second".
- No release file names `BEAT_PATIENCE` or a beat file.
- `main`'s answer to a silent service is the manager's one restart,
  `service_client_reach_service_tests.rs:974`.
- The branch's controls are `service/service_beat_of_an_instance_tests.rs:20`,
  `:41`,
  `:60`,
  `service/service_client_reach_service_tests.rs:448`,
  `:335`,
  `:92`,
  and `service/wait_ceilings_tests.rs`'s silence bound.
- Nothing is lost by not having the beat,
  and round A5 replaces what it was for with the pid note.
  Its sentence belongs in `SPEC.md` and round E1 writes it.

### `S21`, the bounds of a look, a hand-over and a stop | SENTENCE

Holds as surveyed.

- `service/wait_ceilings.rs:580` `CONNECT_CEILING` is five seconds,
  and its control is `service_client_connect_within_a_bound_tests.rs:254`.
- The hand-over bound:
  `service/wait_ceilings_tests.rs:308`.
- The stop's bounds:
  `process/stop_of_the_service_noticed_by_its_children_tests.rs:195`.
- The branch's one-second look belongs to its own start loop,
  which `main` does not have.
  Round A1 brings a look loop,
  so the number A1 uses is A1's to measure;
  the sentence about `main`'s five seconds belongs in `SPEC.md` and round E1 writes it.

## The rounds

### How to read a round

The rounds are named for their one thing,
and each says seven things:

- what it builds,
  in the decision's and the survey's own terms,
  with the rows it meets and the branch file that is its specification;
- the files it changes,
  which for a round that adds a release file includes the folder's `mod.rs`,
  because a new source file needs its line there,
  and for a round that adds only a test file includes no `mod.rs`,
  because each test file is declared by the `#[path]` attribute of the file whose name it carries;
- the files it must not touch,
  which is where another round's lines are;
- the code of `main` it removes,
  because the package lives under a size budget and a rebuild that leaves `main`'s manager-only code beside the new base
  is worse than one that takes it out
  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  "The size budget,
  and cutting as you go");
- the controls that show it,
  each red before the round's own change and green after it,
  named as the branch names them where the survey gives them;
- what it needs to run,
  which is the crate's fixtures for every round,
  and for the rounds whose state is the manager's absence or its presence,
  one container on the machine the round rents:
  an Alpine container with no manager for the base (the decision's own proof,
  "You can also test on Alpine"),
  and the package's own service-manager container (`mise run //package/git-policy/cli:test:service-manager`)
  for the two manager rounds.
  No round starts a guest or a container on this workstation;
- and the rounds it waits for,
  named by their labels,
  because a merge is what a round can wait for.

Every round that changes Rust runs the four checks that package requires on a machine it rents and destroys:
`mise run //package/git-policy/cli:native:rented:check -- --backend <backend> <machine>`,
`:native:rented:clippy`,
`:native:rented:test` and,
where it touches the binary's own tests,
`:native:rented:test:binary`,
then `:native:rented:destroy`.
A round runs the modules it touched and no whole container gate.

A round whose new release file is reachable without the crate says so with `pub(crate)`,
`pub(super)` or `pub(in path)` and adds no line to
`package/git-policy/cli/src/native/source_guard/items_nameable_from_outside_release.txt`,
so that file is written by round D2 alone.

### Round A1: the command starts its worktree's server itself

- Builds:
  the base,
  in the decision's words "the commit service is started,
  found,
  replaced and stopped by the wrapper itself"
  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:94` to `:96`):
  the route a fallback folder and a program name,
  one detached server per worktree that outlives the command and its terminal,
  the marker that makes exactly one command start it,
  and the log file the server's output goes to.
  It meets rows `S1` (the start and its two source guards are round D2's half),
  `S2` (one service per worktree),
  `S3` (the marker and its takeover),
  and `S4`'s detached process and log file (`S6`'s cap is A2's).
  Its specification is the branch's `service_server_start_by_the_wrapper.rs`,
  `service_server_start_spawns_a_detached_process.rs`,
  `service_server_log_file_of_an_instance.rs`,
  `service_host_of_a_worktree.rs` and their controls.
- Changes:
  new `service/service_host_of_a_worktree.rs` and `service/service_host_of_a_worktree_tests.rs`,
  new `service/service_server_start_by_the_wrapper.rs` and `service/service_server_start_by_the_wrapper_tests.rs`,
  new `service/service_server_start_spawns_a_detached_process.rs` and
  `service/service_server_start_spawns_a_detached_process_tests.rs`,
  new `service/service_server_log_file_of_an_instance.rs` and
  `service/service_server_log_file_of_an_instance_tests.rs`,
  `service/mod.rs` (the four files' lines and the folder doc),
  `landing/service_route.rs` and `landing/service_route_tests.rs`,
  `landing/service_commit_input_notes_and_embedded_commit.rs`,
  `service/service_journal_folder_of_an_instance.rs` (the doc that says the unit names the folder),
  new `binary/binary_service_starts_tests.rs`,
  `binary/binary_service_no_manager_tests.rs` (one control reversed in place),
  and the two files it deletes,
  `landing/service_messages_of_no_service_and_no_manager.rs` and
  `landing/service_messages_of_no_service_and_no_manager_tests.rs`.
- Must not touch:
  `service/service_provision*` and `service/systemd_dbus*` (round D2 deletes them),
  `service/service_main.rs` and `invocation/real_git_record.rs` (round A7),
  `landing/service_route_what_the_status_answers.rs` (round B3),
  `service/service_client_listen_and_ask_to_retire.rs` (round B2),
  `invocation/management_arguments.rs` (round A4),
  `service/service_client_reach_service.rs` (round A5),
  `service/service_units_of_removed_worktrees.rs` (round B1),
  `package/git-policy/cli/SPEC.md` and `package/git-policy/cli/README.md` (round E1).
- Removes:
  the state those two files name stops existing:
  a command that finds neither a service nor a manager starts one.
  The `NoRoute::NoRuntimeDirectory` sentence stays until round A6 gives that state a served commit.
  Nothing else of `main`'s is cut here;
  the manager-only layer is D2's.
- Controls:
  `a_first_commit_starts_the_service_itself_and_writes_no_unit_file` (the branch's
  `binary/binary_service_starts_tests.rs:76`),
  which asserts the commit lands,
  that `<instance>.sock`,
  `<instance>.log` and the real-Git record exist,
  and that no file under `runtime/systemd` was made;
  `a_start_that_cannot_greet_names_its_log` (`:179`);
  `the_next_command_finds_the_service_the_first_one_started` (`:101`);
  `two_starts_at_once_leave_one_service` (`:123`);
  `one_taker_of_the_marker_wins` and `a_marker_whose_owner_is_gone_is_taken_over`
  (`service/service_server_start_by_the_wrapper_tests.rs:14`,
  `:27`);
  `the_started_process_leaves_the_commands_session_and_writes_to_its_file`
  (`service/service_server_start_spawns_a_detached_process_tests.rs:31`).
  The reversed `a_commit_with_no_service_manager_stops_plainly_and_changes_nothing` is red before the round (it
  asserts exit 1) and green after it (it asserts the commit).
- Runs:
  the crate's fixtures;
  beside them one Alpine container on the rented machine,
  the decision's own proof:
  `/bin/sh` as process 1,
  no `systemctl`,
  `systemd-run`,
  `dbus-daemon` or `systemd`,
  `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` unset,
  a first commit,
  a second that finds the service the first started,
  and a third in a second worktree,
  with no unit file anywhere under `HOME`.
  The round keeps that run's whole output in its report.
  The branch's own run measured 80 ms,
  30 ms and a third commit with no manager
  (`doc/planning/cli-git-commit-service-without-a-service-manager.md` on the branch,
  part 6),
  and this round measures its own rather than citing that one.
- Waits for:
  the owner's answer to the question "Whether the base may start the wrapper's own executable as a child".
  It is the first round that does that act,
  and a no stops it and every round below that waits for it.

### Round A2: the server's log has a cap, and the journal keeps the same lines beside it

- Builds:
  row `S6`:
  the instance's log is emptied when it is past its cap and kept when it is under it,
  and each line the journal takes is also written to the plain file,
  with a file that takes nothing costing the journal nothing.
  Its specification is the branch's `service_server_log_file_of_an_instance.rs` (`LOG_BYTES_KEPT`)
  and `journald_native_the_sink.rs`'s `also_plain`.
- Changes:
  `service/service_server_log_file_of_an_instance.rs` and `service/service_server_log_file_of_an_instance_tests.rs`,
  `service/journald_native.rs`,
  `service/journald_native_the_sink.rs`,
  `service/journald_native_where_an_entry_goes.rs` and `service/journald_native_tests.rs`,
  and `service/service_log_lines_off_the_calling_thread.rs` with
  `service/service_log_lines_off_the_calling_thread_tests.rs`
  if that is where the sink is built.
- Must not touch:
  `service/service_server_start_by_the_wrapper.rs` (rounds A1,
  C1,
  C2),
  `service/service_server.rs` and `service/service_main.rs` (rounds A3,
  A7),
  `service/mod.rs` (round A3 writes it this wave).
- Removes:
  nothing.
  The capture this replaces is the manager's own journal stream,
  which round D2 deletes with the units.
- Controls:
  `the_file_is_named_after_the_instance` (`service/service_server_log_file_of_an_instance_tests.rs:14`),
  `a_file_past_its_cap_is_emptied_and_one_under_it_is_kept` (`:22`),
  `a_file_that_is_not_there_is_not_a_failure` (`:36`),
  `a_line_the_journal_takes_is_also_written_to_a_plain_file` (`service/journald_native_tests.rs:572`),
  `a_plain_file_that_takes_nothing_still_lets_the_journal_have_the_entry` (`:590`),
  `a_service_whose_error_is_a_file_keeps_its_exit_beside_the_journal_entry`
  (`binary/binary_commit_timing_tests.rs:1406`).
  The branch's finding behind the last one is quoted in its doc comment:
  a log that held `started` and `ready` and no exit line.
- Runs:
  the crate's fixtures,
  on a machine it rents.
- Waits for:
  A1's merge.

### Round A3: the pid note names the process, and only that process is ended

- Builds:
  row `S9`:
  `<instance>.pid` holds `<pid> <birth identity>`,
  written by the server after it binds and removed as it ends,
  and the ending goes through a pidfd opened beside the identity the note was read with,
  so a reused process number is never signalled and another command's service is left alone.
  Its specification is the branch's `service_server_pid_note_of_an_instance.rs`
  and `service_ended_through_a_pinned_handle.rs`.
- Changes:
  new `service/service_server_pid_note_of_an_instance.rs` and
  `service/service_server_pid_note_of_an_instance_tests.rs`,
  new `service/service_ended_through_a_pinned_handle.rs` and `service/service_ended_through_a_pinned_handle_tests.rs`,
  `service/mod.rs`,
  `service/service_server.rs` and `service/service_server_tests.rs` (the note's write and removal).
- Must not touch:
  `service/service_main.rs` and `service/service_main_tests.rs` (round A7,
  this wave),
  `service/service_server_start_by_the_wrapper.rs` (rounds A1,
  C1,
  C2),
  `service/service_client_reach_service.rs` (round A5),
  `service/service_units_of_removed_worktrees.rs` and `service/service_is_gone_after_a_stop.rs` (round B1),
  `service/service_release_order.rs` (round B2),
  `service/mod.rs` in a later wave than this one,
  because this round writes it.
- Removes:
  nothing of `main`'s yet;
  `main` has no note and no pidfd ending,
  so there is nothing to cut here.
  What this note replaces is `service_is_gone_after_a_stop`'s question to the manager,
  cut by round B1,
  and the manager's restart,
  cut by round A5.
- Controls:
  `the_note_names_the_process_that_wrote_it` (`service/service_server_pid_note_of_an_instance_tests.rs:15`),
  `a_note_with_another_birth_names_nothing` (`:29`),
  `text_that_is_not_a_note_names_nothing` (`:40`),
  `two_writes_of_one_note_at_once_both_succeed` (`:53`),
  `the_service_the_note_names_is_ended_through_the_handle`
  (`service/service_ended_through_a_pinned_handle_tests.rs:38`),
  `a_service_this_command_did_not_start_is_left_alone` (`:56`),
  `a_service_without_a_handle_is_not_signalled` (`:78`),
  `a_note_that_names_no_living_process_is_gone` (`:99`).
- Runs:
  the crate's fixtures,
  on a machine it rents.
- Waits for:
  A1's and A7's merges.

### Round A4: `service stop` asks this worktree's service to leave and ends a wedged one

- Builds:
  row `S10`:
  a fourth word of the `service` namespace,
  which asks the service at this worktree's address to finish what it holds and leave,
  says so when it answers,
  says that an address nothing answers on is nothing to stop,
  and ends through the pid note a service that is there and does not answer or does not leave.
  Its specification is the branch's `invocation/management_service_stop.rs` and its controls.
- Changes:
  `invocation/management_arguments.rs` and `invocation/management_arguments_tests.rs`,
  new `invocation/management_service_stop.rs` and `invocation/management_service_stop_tests.rs`,
  `invocation/mod.rs`,
  and `invocation/management_tests.rs` if the namespace's own control lives there.
- Must not touch:
  `invocation/management_service_stop_units_of_removed_worktrees.rs` (round B1),
  `landing/service_messages_what_a_failure_gives_a_person.rs` (round A5),
  `landing/service_client_listen_and_ask_to_retire.rs` (round B2),
  `package/git-policy/cli/SPEC.md` and `package/git-policy/cli/README.md` (round E1).
- Removes:
  the advice that a person run `systemctl --user restart` for a service they must end by hand,
  once round A5 has the sentence that replaces it:
  `landing/service_messages_what_a_failure_gives_a_person.rs:73`'s `RESTART_ONE_UNIT_COMMAND`
  and the words it feeds at `:36` stay until A5 and are A5's to cut.
- Controls:
  `a_service_that_answers_is_asked_to_leave_and_the_command_says_so`
  (`invocation/management_service_stop_tests.rs:55`),
  `an_address_nothing_answers_on_is_nothing_to_stop` (`:89`),
  `an_unresolvable_git_directory_stops_nothing` (`:104`),
  `an_account_with_nowhere_to_listen_stops_nothing` (`:122`),
  `a_service_that_is_there_and_does_not_answer_is_ended_by_the_note_that_names_it` (`:137`),
  `a_service_that_greets_and_does_not_leave_is_ended_by_the_note_that_names_it` (`:187`),
  `the_service_command_takes_only_its_four_words` (`invocation/management_arguments_tests.rs:326`),
  which is red before the round because the parser refuses a fourth word
  (`main`'s `:373` asserts exactly that refusal).
- Runs:
  the crate's fixtures,
  on a machine it rents.
- Waits for:
  A1's and A3's merges.

### Round A5: a commit whose service is frozen is served by a fresh one

- Builds:
  row `S18`:
  where the address accepts and greets nothing and no manager can restart the unit,
  the command ends that process through its note,
  starts this release's server and sends the request again,
  at most once per command;
  and rows `S13` and `S21` are answered by the sentence round E1 writes rather than by a beat file or a new look bound.
  Its specification is the branch's `binary/binary_commit_when_the_service_stops_tests.rs:333`,
  `:541`,
  `:588`.
- Changes:
  `service/service_client_reach_service.rs` and `service/service_client_reach_service_tests.rs`,
  `service/service_client_reach_service_the_waits_own_steps.rs`,
  `landing/service_messages_of_a_service_that_stopped.rs`,
  `service/service_client_settings_and_watches.rs` (the restart the round removes),
  `landing/service_messages_what_a_failure_gives_a_person.rs` (the restart advice becomes `service stop`),
  `binary/binary_commit_when_the_service_stops_tests.rs` (three assertions reversed in place),
  and `service/wait_ceilings.rs` with `service/wait_ceilings_tests.rs` only if a bound of this round lives there.
- Must not touch:
  `service/service_client_listen_and_ask_to_retire.rs` (round B2),
  `service/service_ended_through_a_pinned_handle.rs` (round A3,
  whose ending it calls),
  `service/service_units_of_removed_worktrees.rs` (round B1).
- Removes:
  the manager restart path,
  whose one call is `restart_unit` in `service/service_client_settings_and_watches.rs`,
  reaching `Bus::restart_unit` in `service/systemd_dbus.rs`,
  which is `main`'s answer and the decision's target:
  with no manager the state it repairs has another answer,
  and with a manager the ending through the note costs one signal rather than a manager call.
  `SERVICE_GREETING_SILENCE` is already gone on `main`:
  its own control asserts that no reach's words hold it
  (`service/wait_ceilings_tests.rs:399`,
  "nothing shorter than the start ceiling may stand in for it"),
  so there is nothing to cut there.
- Controls:
  `a_commit_whose_service_stopped_is_served_by_a_fresh_one`
  (`binary/binary_commit_when_the_service_stops_tests.rs:333`,
  which asserts exit 0 and the commit),
  `a_service_that_wakes_after_the_commit_lands_makes_no_second_commit` (`:541`),
  `a_commit_that_finds_a_dying_instance_ends_within_the_wait_a_live_service_is_given` (`:588`),
  and the reversed `main` control at `:465`,
  which asserts exit 1 before the round and the commit after it.
- Runs:
  the crate's fixtures;
  the frozen-service arm runs on the rented machine because it signals a fixture's own service and waits ten seconds.
- Waits for:
  A1's,
  A3's and A4's merges.

### Round A6: a command with no runtime directory gets one under its home

- Builds:
  row `S16`'s fallback:
  where the environment names no `XDG_RUNTIME_DIR`,
  the command makes a private folder under its home
  (`~/.run/monochromatic-git-policy-cli`,
  mode 0700),
  leaves room in it for a socket name,
  and the route asks nothing of a bus.
  Its specification is the branch's `service_host_of_a_worktree.rs`
  (`runtime_directory`,
  `the_fallback_folder_leaves_room_for_a_socket_name`).
- Changes:
  `service/service_host_of_a_worktree.rs` and `service/service_host_of_a_worktree_tests.rs`,
  `landing/service_route.rs` and `landing/service_route_tests.rs`,
  `landing/service_commit_input_notes_and_embedded_commit.rs` and
  `landing/service_commit_input_notes_and_embedded_commit_tests.rs`.
- Must not touch:
  `service/service_server_start_by_the_wrapper.rs` (rounds A1,
  C1,
  C2),
  `service/mod.rs` (round A3 writes it this wave).
- Removes:
  `NoRoute::NoRuntimeDirectory`'s refusal for a session that has a home;
  it stays for a session with neither a runtime directory nor a home,
  which is the sentence `landing/service_messages_of_a_platform.rs` already gives.
- Controls:
  `a_command_with_no_runtime_directory_gets_one_under_its_home`
  (`service/service_host_of_a_worktree_tests.rs:39`),
  `the_fallback_folder_leaves_room_for_a_socket_name` (`:50`),
  `the_paths_are_the_ones_the_unit_used_to_name` (`:8`),
  `the_state_folder_comes_from_the_environment` (`:27`),
  `the_program_and_the_runtime_directory_mean_a_route` (`landing/service_route_tests.rs:53`),
  `a_worktree_with_no_route_starts_nothing` (`service/service_commit_starts_the_server_tests.rs:8`),
  and `a_reachable_git_directory_names_the_runtime_directory_setting`
  (`landing/service_commit_input_notes_and_embedded_commit_tests.rs:25`).
- Runs:
  the crate's fixtures,
  on a machine it rents;
  the fallback is the folder the Alpine proof of A1 used,
  so no container is needed here.
- Waits for:
  A1's merge.

### Round A7: the real Git the service runs is recorded beside its socket

- Builds:
  row `S8`'s move:
  the record of the real Git leaves the unit's `ExecStart` line and becomes `<instance>.git` beside the socket,
  written by the server when it starts,
  read by the wrapper when `PATH` offers no real Git,
  with a first absolute line and a path that is not text both read as themselves.
  Its specification is the branch's `real_git_record` controls and
  `the real Git the service runs is recorded where the wrapper can read it` in the survey's row `S8`.
- Changes:
  `invocation/real_git_record.rs` and `invocation/real_git_record_tests.rs`,
  `invocation/real_git.rs` and `invocation/real_git_tests.rs`,
  `service/service_main.rs` and `service/service_main_tests.rs`.
- Must not touch:
  `service/service_server.rs` (round A3),
  `service/service_provision*` (round D2),
  `package/git-policy/cli/SPEC.md` (round E1).
- Removes:
  the unit-text reader in `invocation/real_git_record.rs`
  (`main`'s `the_path_after_git_on_the_exec_start_line_of_the_product_unit_is_read`,
  `the_unit_file_is_the_service_template_below_the_runtime_directory`),
  because after round D2 there is no unit text to read.
- Controls:
  `the_record_sits_beside_the_sockets`,
  `what_is_remembered_is_read_and_a_file_that_is_not_a_record_names_nothing`,
  `the_recorded_path_is_the_first_absolute_line_and_a_path_that_is_not_text_is_one_too`,
  `a_git_whose_path_is_not_text_is_remembered_as_itself`,
  `two_starts_that_remember_at_once_both_succeed` (the branch's five,
  in `invocation/real_git_record_tests.rs` and the wrapper's own reader test),
  and `main`'s `a_unit_file_is_read_with_a_bound_and_an_unreadable_one_names_nothing`
  (`invocation/real_git_record_tests.rs:114`) becomes the record's bound control.
- Runs:
  the crate's fixtures,
  on a machine it rents.
- Waits for:
  A1's merge.

### Round B1: the sweep and the "is it gone" question read the service's own records

- Builds:
  rows `S11` and `S12`'s mechanism on the base:
  a stopped instance is proven to serve nothing by its own note and its address's state rather than by the manager's
  `ActiveState`,
  and the sweep of a removed worktree's files removes what a killed service left and keeps a live one's.
  Its specification is the branch's `service_server_files_of_a_running_instance.rs`,
  its `a_gone_worktrees_instance_loses_its_claim_file_with_its_other_files`
  and `the_files_of_an_instance_whose_service_is_there_are_kept`.
- Changes:
  `service/service_units_of_removed_worktrees.rs` and `service/service_units_of_removed_worktrees_tests.rs`,
  `service/service_is_gone_after_a_stop.rs` and `service/service_is_gone_after_a_stop_tests.rs`,
  `service/service_files_of_a_stopped_instance.rs` with `service/service_files_of_a_stopped_instance_tests.rs`,
  `service/service_files_of_a_stopped_instance_journal_entries.rs`,
  `service/service_own_worktree_gone_and_the_stop_of_its_socket.rs`,
  `invocation/management_service_stop_units_of_removed_worktrees.rs` and
  `invocation/management_service_stop_units_of_removed_worktrees_tests.rs`,
  `worktree/worktree_removal_stops_units.rs` and `worktree/worktree_removal_stops_units_tests.rs`.
- Must not touch:
  `service/service_server_pid_note_of_an_instance.rs` (round A3,
  whose note it reads),
  `invocation/management_arguments.rs` (round A4),
  `service/mod.rs` (round B2 writes it this wave).
- Removes:
  the manager questions in those files:
  `Bus::active_state`,
  `Bus::stop_unit` and `Bus::stop_unit_alone` lose their callers here,
  and `service_is_gone_after_a_stop`'s `inactive`/`failed` reading goes with them.
  Round D2 then deletes the client those calls live in.
- Controls:
  `a_note_that_names_no_living_process_is_gone` (`service/service_is_gone_after_a_stop_tests.rs:41`),
  `a_gone_worktrees_instance_loses_its_claim_file_with_its_other_files`,
  `a_live_address_keeps_its_claim_file`,
  `the_files_of_an_instance_whose_service_is_there_are_kept`,
  `the_sweep_ends_a_service_that_takes_connections_and_greets_nothing`,
  `a_service_removes_only_the_note_that_names_it`,
  `a_worktree_that_came_back_keeps_its_service`,
  `the_sweep_stops_the_units_of_gone_worktrees_only` (`main`'s `_tests.rs:405`,
  kept),
  `a_refused_stop_is_reported_and_its_note_kept_for_the_next_sweep` (`main`'s `:845`,
  renamed to the note).
- Runs:
  the crate's fixtures,
  on a machine it rents.
- Waits for:
  A3's merge.

### Round B2: a newer service is kept and an older one replaced

- Builds:
  row `S14`:
  the client compares the release the greeting carries with its own build's,
  keeps a newer one and asks a lesser one to retire once,
  and the server honours one ask per life,
  so a client of an older release never asks a healthy newer service to leave.
  Its specification is the branch's `service_release_order.rs` and its controls.
- Changes:
  new `service/service_release_order.rs` and `service/service_release_order_tests.rs`,
  `service/mod.rs`,
  `service/service_client_listen_and_ask_to_retire.rs` and `service/service_client_listen_and_ask_to_retire_tests.rs`.
- Must not touch:
  `service/service_client_reach_service.rs` (round A5),
  `service/service_server_start_by_the_wrapper.rs` (rounds A1,
  C1,
  C2),
  `service/service_is_gone_after_a_stop.rs` (round B1).
- Removes:
  nothing;
  `ask_to_retire`'s unconditional call becomes a conditional one in the same file.
- Controls:
  `the_numbers_decide_first` (`service/service_release_order_tests.rs:8`),
  `a_text_that_is_not_a_release_is_not_ordered` (`:30`),
  `a_client_keeps_a_service_of_a_newer_release_and_asks_it_to_leave_not_once`
  (the branch's `binary/binary_service_starts_tests.rs:292`,
  carried into `service/service_client_listen_and_ask_to_retire_tests.rs`),
  `a_client_replaces_a_service_of_an_older_release`,
  `a_service_of_another_release_is_replaced_by_a_commit`,
  `a_service_of_another_release_is_asked_to_retire`,
  and `main`'s `a_service_of_another_release_that_outlasts_the_bound_is_ended_once_and_said_once`
  (`service/service_client_reach_service_tests.rs:657`),
  which must stay green.
- Runs:
  the crate's fixtures,
  on a machine it rents.
- Waits for:
  nothing.
  It is the one round of the rebuild that does not need the base:
  a service the manager started greets with its release too,
  and the ask is the same act.

### Round B3: `service status` names another account's address

- Builds:
  row `S17`:
  a foreign holder of the address is reported as another account's process rather than as "does not answer here",
  beside the two queue states `main` already tells apart.
  Its specification is the branch's `the_status_of_an_address_another_account_holds_says_so`.
- Changes:
  `landing/service_route_what_the_status_answers.rs`,
  new `landing/service_route_what_the_status_answers_tests.rs`.
- Must not touch:
  `landing/service_route_tests.rs` and `landing/service_route.rs` (rounds A1,
  A6),
  `package/git-policy/cli/SPEC.md` and `package/git-policy/cli/README.md` (round E1).
- Removes:
  nothing;
  one arm of `asking` (`landing/service_route_what_the_status_answers.rs:86`) changes its answer.
- Controls:
  `the_status_of_an_address_another_account_holds_says_so`,
  `the_status_of_a_service_that_queues_but_never_greets_says_it_does_not_answer`,
  `the_status_of_a_service_whose_queue_is_full_says_it_does_not_answer`
  (the branch's three,
  at `landing/service_route_tests.rs:290`,
  `:232`,
  `:263`),
  and `main`'s `the_status_of_an_unreachable_git_directory_says_the_cause`
  (`landing/service_route_tests.rs:497`) stays green.
- Runs:
  the crate's fixtures,
  on a machine it rents.
- Waits for:
  nothing.

### Round C1: the manager is an enhancement of the base's start

- Builds:
  row `S15`:
  where this session has a manager,
  the base's start asks it for a transient scope so the server has a cgroup of its own,
  and every way that ask can fail ends in the base's own plain start:
  a probe bounded at two seconds,
  a start given the base's wait plus one second,
  a refusal,
  a missing program,
  a bus of another directory and a manager still thinking all mean "no enhancement".
  Its specification is the branch's `service_server_start_through_the_manager.rs` and
  `The enhancement, built` in its design page.
- Changes:
  new `service/service_server_start_through_the_manager.rs` and
  `service/service_server_start_through_the_manager_tests.rs`,
  `service/mod.rs`,
  `service/service_server_start_by_the_wrapper.rs` and `service/service_server_start_by_the_wrapper_tests.rs`,
  `service/service_host_of_a_worktree.rs` and `service/service_host_of_a_worktree_tests.rs` (the named runtime
  directory and the bus address the gate reads).
- Must not touch:
  `service/service_provision*` and `service/systemd_dbus*` (round D2),
  `service/service_server_earlier_release_units.rs` (round C2),
  `package/git-policy/cli/mise.toml` and `package/git-policy/cli/bin/service-manager-proof.ts` (round D2,
  which rewrites the manager proof the units' removal makes untrue).
- Removes:
  nothing of `main`'s;
  this round is the one place a manager is still asked for a start,
  and it writes no file and asks no reload,
  which the two guards of round D2 then hold.
- Controls:
  `the_bus_is_ours_only_when_its_socket_sits_in_our_runtime_directory`
  (`service/service_server_start_through_the_manager_tests.rs:56`),
  `a_manager_is_asked_only_for_this_commands_own_session` (`:73`),
  `a_probe_that_does_not_answer_in_time_is_no_manager` (`:103`),
  `the_start_through_the_manager_wraps_the_bases_own_words` (`:129`),
  `a_probe_whose_child_cannot_be_reaped_answers_within_its_bound` (`:170`),
  `with_a_manager_of_this_session_the_service_is_started_as_its_scope`
  (the branch's `binary/binary_service_starts_tests.rs:233`,
  carried into this round's own test file),
  `with_a_manager_that_does_not_answer_in_time_the_base_starts_the_service` (`:261`),
  `a_scope_that_made_nothing_answer_ends_its_own_service_and_no_other`
  (`service/service_server_start_by_the_wrapper_tests.rs:305`),
  `a_scope_that_reports_no_process_number_does_not_hold_the_base_start_back` (`:231`).
- Runs:
  the crate's fixtures,
  on a machine it rents;
  beside them the package's service-manager container (`mise run //package/git-policy/cli:test:service-manager`
  as D2 will rewrite it,
  and the two-release proof `test:service-manager:install` until then),
  which shows the three arms the branch's design page proves:
  a manager of this session asked twice for one start,
  a bus of another directory asked nothing,
  and no bus at all asked nothing.
  The one second this round ships beside the probe is measured there and cited beside the constant,
  as the project's rule for a shipped bound asks.
- Waits for:
  A1's merge,
  and the owner's answer to the question "Whether the enhancement may create a transient unit".

### Round C2: an earlier release's units are retired without provisioning

- Builds:
  row `S23`'s branch half:
  at the first service of another release a command meets,
  the earlier release's unit files and notes folder lose only the files this program wrote,
  and the socket unit that holds this worktree's address is stopped with the manager's own client,
  bounded,
  and only when the runtime directory is the one the environment named and the bus is that session's own.
  Its specification is the branch's `service_server_earlier_release_units.rs` and its two-arm proof.
- Changes:
  new `service/service_server_earlier_release_units.rs` and `service/service_server_earlier_release_units_tests.rs`,
  `service/mod.rs`,
  `service/service_server_start_by_the_wrapper.rs` and `service/service_server_start_by_the_wrapper_tests.rs`,
  `service/earlier_unix_sockets_that_listen.rs` if the round reads whether the earlier unit listens.
- Must not touch:
  `service/service_provision_earlier_service_retirement.rs` (round D2 deletes it),
  `service/service_server_start_through_the_manager.rs` (round C1,
  whose gate it calls),
  `package/git-policy/cli/mise.toml` (round D2).
- Removes:
  nothing yet:
  provisioning still retires the earlier service on a machine that provisions,
  and its retirement file goes in D2 with the rest of provisioning.
  Cut here:
  nothing of `main`'s is reachable only from the old path once D2 runs,
  so the cut is D2's.
- Controls:
  `the_earlier_releases_files_go_and_nothing_else_does`,
  `the_notes_folder_keeps_what_this_program_did_not_write`,
  `the_socket_units_are_stopped_in_the_managers_own_words`,
  `the_stop_is_asked_only_for_this_sessions_own_bus`,
  `a_runtime_directory_without_an_earlier_release_does_nothing`,
  `a_stop_ask_whose_client_cannot_be_reaped_answers_within_its_bound`,
  `a_command_served_by_its_own_release_removes_no_earlier_releases_unit_file`,
  and `main`'s `a_signed_commit_replaces_a_running_0_5_4_service_whose_program_was_deleted`
  (`binary/binary_service_upgrade_tests.rs:139`) stays green.
- Runs:
  the crate's fixtures,
  on a machine it rents;
  the two arms in the package's manager container:
  with a manager's client answering,
  the files go and the stop is asked once;
  with no client at all,
  nothing is asked,
  the files still go,
  and the commit is served by this release.
- Waits for:
  A1's and C1's merges.

### Round D1: the paths that provisioned now ask the base

- Builds:
  the state in which no path of the wrapper provisions:
  the commit,
  the held push's wake,
  the auto-push trigger,
  the snapshot ahead,
  the trash hand-over and the worktree
  removal all ask the host and the base's start instead of `provision` and `provision_when_needed`.
  This is the round that makes `main` write no unit file.
- Changes:
  `landing/service_commit.rs`,
  `landing/service_commit_attempt_values.rs`,
  `landing/service_commit_input_notes_and_embedded_commit.rs` and
  `landing/service_commit_input_notes_and_embedded_commit_tests.rs`,
  `landing/held_push_release_wakes_the_service.rs`,
  `push/auto_push_trigger.rs`,
  `worktree/worktree_snapshot_ahead_asks.rs`,
  `worktree/worktree_remove_hand_over_queue_and_wake.rs`,
  `worktree/worktree_trash_hand_over.rs`.
- Must not touch:
  `service/service_provision*` (round D2 deletes them),
  `worktree/worktree_removal_stops_units.rs` (round B1),
  `package/git-policy/cli/SPEC.md` and `package/git-policy/cli/README.md` (round E1).
- Removes:
  the `platform_without_manager` sentences and every call of `provision` and `provision_when_needed`:
  `landing/service_commit.rs:104`,
  `landing/held_push_release_wakes_the_service.rs:40`,
  `push/auto_push_trigger.rs:81`,
  `worktree/worktree_snapshot_ahead_asks.rs:39`,
  `worktree/worktree_remove_hand_over_queue_and_wake.rs:40`,
  `worktree/worktree_trash_hand_over.rs:57`.
- Controls:
  one arm per path,
  each red before the round,
  that the path lands or hands over with no manager and writes no file under the runtime directory's `systemd` folder:
  the branch's `binary_service_starts_tests.rs` arm for a commit,
  `binary/binary_commit_when_the_service_stops_tests.rs`'s held-push arm,
  and the worktree removal's own control that the units of a removed worktree are never asked of a manager.
- Runs:
  the crate's fixtures,
  on a machine it rents;
  the Alpine container of A1,
  run again on this round's tree,
  because it is the one measurement that says every path needs no manager.
- Waits for:
  A6's,
  A7's,
  B2's and C2's merges.

### Round D2: provisioning, the unit templates and the D-Bus client are gone

- Builds:
  the removal the decision names,
  as one mechanical cut and one guard:
  no release file writes a unit,
  names a manager member or starts `systemctl`.
  The controls that held the old model are replaced by the branch's two:
  `source_guard/no_start_at_login_tests.rs`'s own two controls and the allow-list of manager members it holds
  (`ALLOWED_MEMBERS`),
  `service_provision_never_starts_at_login_tests.rs`'s unit-text readings,
  and `source_guard/service_lock_inventory_tests.rs`'s inventory,
  which gains the start marker and keeps its reason.
  This is the round that makes the decision of 2026-11-12 met by the tree.
- Changes:
  deletes nineteen release files,
  eight test files,
  the two unit templates and the two test-support files:
  `service/service_provision.rs`,
  `service/service_provision_earlier_service_retirement.rs`,
  `service/service_provision_host_and_manager.rs`,
  `service/service_provision_the_unit_texts.rs`,
  `service/service_provision_the_calls_to_the_manager.rs`,
  `service/service_provision_the_links_the_units_run.rs`,
  `service/service_provision_the_line_a_program_that_is_not_the_install_says.rs`,
  `service/service_provision_unit_file_ownership_and_writes.rs`,
  `service/service_provision_what_is_already_in_place.rs`,
  `service/service_provision_which_program_the_install_is.rs`,
  `service/service_provision_instance_unloaded.rs`,
  `service/service_provision_loaded_unit_texts.rs`,
  `service/service_provision_refusals_before_the_wait.rs`,
  `service/service_provision_slow_manager_notice.rs`,
  `service/systemd_dbus.rs`,
  `service/systemd_dbus_failures.rs`,
  `service/systemd_dbus_manager_calls_and_error_names.rs`,
  `service/systemd_dbus_wire_format.rs`,
  `service/systemd_dbus_session_address.rs` (keeping `session_bus_path` if round C1's gate still reads it,
  in a file named for what it does),
  the eight `*_tests.rs` files beside them,
  `service/service_units/monochromatic-git-policy-cli@.service` and `...@.socket`,
  `service/service_unit_manager_recorder_test_support.rs`,
  `service/service_units_fixture_test_support.rs`,
  `service/service_provision_never_starts_at_login_tests.rs`,
  `landing/service_messages_of_a_manager_that_did_not_answer.rs`,
  `landing/service_messages_of_a_start_that_was_asked_and_did_not_come.rs` with
  `landing/service_messages_of_a_start_that_was_asked_and_did_not_come_tests.rs`,
  `process/a_service_unit_stopped_through_the_accounts_manager.rs`,
  `binary/binary_service_provision_tests.rs`,
  `binary/binary_service_upgrade_tests.rs` and `binary/binary_service_upgrade_one_executable_tests.rs`
  (their subject is a unit text that no longer exists;
  the upgrade they prove becomes C2's control);
  and changes `service/mod.rs` and `landing/mod.rs` (the deleted lines and the folder docs),
  `source_guard/no_start_at_login_tests.rs` (the two guards become
  `no_release_code_writes_a_unit_or_starts_a_service_manager` and `no_release_code_names_a_manager_member`),
  `source_guard/service_lock_inventory_tests.rs` (the start marker's lock and its reason),
  `source_guard/items_nameable_from_outside_release.txt`,
  `source_guard/test_children_not_yet_owned.txt`,
  `process/stop_of_the_service_noticed_by_its_children.rs` (the `STOP_TIMEOUT_SECONDS` doc,
  whose constant moves to the process module that owns the stop),
  `package/git-policy/cli/Cargo.toml` (both `zbus` rows go:
  the dependency at `:142`,
  whose own comment names `service/systemd_dbus.rs`,
  and its workspace row at `:295`;
  the manifest is file-enforcer-managed for its keys,
  so the round runs `file-enforcer write` after the edit and commits its output as it stands),
  `package/git-policy/cli/Cargo.lock` (regenerated by the round's own build on the rented machine,
  never hand-edited),
  `package/git-policy/cli/mise.toml` and `package/git-policy/cli/bin/service-manager-proof.ts`
  (the manager proof's arms stop asking a reload and start proving the enhancement and the retirement instead).
- Must not touch:
  `package/git-policy/cli/SPEC.md`,
  `package/git-policy/cli/README.md` and `doc/planning/cli-git-resident-service.md` (round E1).
- Removes:
  the whole manager-only layer:
  4,770 lines in nineteen release files,
  the two unit templates,
  two test-support files,
  eight test files,
  four message and process files,
  and three binary test files.
  Measured:

  ```sh
  # in the worktree, at this page's base
  for f in package/git-policy/cli/src/native/service/service_provision*.rs \
           package/git-policy/cli/src/native/service/systemd_dbus*.rs; do
    case "$f" in *_tests.rs) ;; *) wc -l < "$f";; esac
  done | paste -sd+ | bc
  # 4770
  ```

- Controls:
  `no_release_code_writes_a_unit_or_starts_a_service_manager`
  (the branch's `source_guard/no_start_at_login_tests.rs:153`),
  which refuses `.wants`,
  `.requires`,
  `systemd/user`,
  `[Install]`,
  `WantedBy=` and every start of `systemctl`,
  and asserts that `service/service_units/` does not exist;
  `no_release_code_names_a_manager_member` (`:183`),
  which refuses `org.freedesktop.systemd1`,
  `StartUnit`,
  `ResetFailedUnit` and `ActiveState` in release code.
  Both are red on this round's tree before its cut,
  which is the only control of the rebuild that is red for a whole file's existence.
- Runs:
  the crate's fixtures,
  on a machine it rents;
  the Alpine container of A1 once more,
  on the tree with no manager layer at all.
- Waits for:
  D1's,
  C1's,
  C2's,
  A4's,
  A5's and B1's merges.

### Round E1: the package's words say what the build does

- Builds:
  the sentences the decision replaces,
  corrected:
  every one listed in "Every sentence of `main`'s pages that the decision replaces",
  the two sentences of rows `S13` and `S21`,
  and a status note on the planning page that sent the design down the manager's road,
  which says what superseded it and points at this page.
- Changes:
  `package/git-policy/cli/SPEC.md`,
  `package/git-policy/cli/README.md`,
  `doc/planning/cli-git-resident-service.md` (a status note and the sentences marked superseded).
- Must not touch:
  any source file:
  this round has no code,
  and a sentence its own round made false has already been corrected there.
- Removes:
  every sentence listed in that section,
  and the `loginctl enable-linger` remedy with the state that printed it.
- Controls:
  `main` has no control over the three pages' accuracy beyond the reach passages of
  `source_guard/spec_and_readme_reach_tests.rs`,
  which covers the ZFS route and not the commit service.
  So this round's controls are two readings:
  a whole read of each page with `pandoc --from=gfm --to=html5`,
  and one grep per removed remedy
  (`loginctl enable-linger`,
  `systemctl --user restart`,
  `socket activation`) answering no current-tense sentence.
  The round states that it has no red-first control,
  and why:
  a page is not code,
  and the repository's rule for showing a guard works has no shape for prose.
- Runs:
  no Rust and no container:
  the repository's linter on the three files,
  and the rendered read.
- Waits for:
  every round above,
  D2 last among them.

## The order, and what may run beside what

The rounds fall into eight waves.
A wave may run whole at once,
and no round of a wave is a prerequisite of another round of the same wave,
and no two rounds of a wave name one file.

- Wave one:
  A1,
  B3.
- Wave two:
  A2,
  A3,
  A6,
  A7.
- Wave three:
  A4,
  A5,
  B1,
  B2.
- Wave four:
  C1.
- Wave five:
  C2.
- Wave six:
  D1.
- Wave seven:
  D2.
- Wave eight:
  E1.

Why the waves fall where they do:

- A1 is wave one because every round of the base waits for it.
- B3 is wave one because nothing of it touches a start,
  a note or a route's answer;
  its one file is the status report.
- A2,
  A3,
  A6 and A7 are wave two because each waits for A1's merge:
  the log and the record are the server's own files,
  the note is written by the server A1 starts,
  and the fallback folder is the host A1 builds.
- A3 writes `service/mod.rs`,
  so no other round of wave two adds a release file to `service/`.
- A4,
  A5 and B1 are wave three because each needs A3's note,
  and A4 and A5 change the words a person reads beside a failed commit,
  which A4's own round must not leave half written.
- B2 is wave three because it is the one round that needs nothing,
  and it writes `service/mod.rs`,
  which no other round of wave three writes.
- C1 is wave four because it writes `service/mod.rs` and the start file,
  which wave two's A6 and wave three's A5 leave alone,
  and because it is the one round waiting for an owner answer.
- C2 is wave five because it writes the start file C1 has just changed and `service/mod.rs` again.
- D1 is wave six because it needs A6's,
  A7's,
  B2's and C2's merges:
  every path it changes must ask a base that already has the fallback,
  the record,
  the release order and the retirement.
- D2 is wave seven because it deletes what D1's merge left uncalled,
  and because A4,
  A5,
  B1,
  C1 and C2 each remove a caller of the files it deletes.
- E1 is wave eight because it corrects sentences that only the whole rebuild makes false.

Rounds of other work on `main` may merge into any wave and take no wave of their own;
what they must not do is change a file of a wave that is running,
which is "The rounds of other work on `main` today
that change the same files" below.

## The five details the earlier draft left for the owner

An earlier draft for issue 6386,
written on 2026-12-02 and never put to the owner,
wrote five details,
each with two options and a ranking.
It stands in no repository record,
so all five are restated here in its own words before they are answered.
Each is answered by a record or by the project's sizing rule,
and none of the five becomes a question:

1. A grace period for a scope's service that answers after `START_WAIT`.
   Round C1 meets it,
   and the sizing rule decides it:
   a grace period is a new shipped limit,
   and rule `LQM` asks a measurement or an owner decision beside such a value.
   None exists,
   and no recorded state loses work without one,
   so the round gives a service that answers after the start wait no further wait,
   and the scope's own extra second is the one bound it ships and measures (detail 5).
   One sentence in C1's module doc,
   no round of its own.
2. A new name for the claim file.
   No round meets it,
   because no round builds a claim file:
   the marker A1 builds is one exclusive publication per start,
   and the address's own bind is the second arbiter,
   since a bind of a socket that refuses a connection is the only
   one that succeeds (`service/service_server_socket_binding.rs:156` to `:167`,
   row `S5` kept).
   A claim file over two takers of a stale address is therefore a state nobody has met that loses nothing,
   and it gets one sentence in A1's module doc rather than a round.
3. A shorter bound for a service that is alive but stopped,
   which reads as recovering.
   Round A5 meets it,
   and the sizing rule decides it:
   `main` keeps an existing measured bound (`service/wait_ceilings.rs`),
   and no state on record loses work to it,
   so A5 keeps the bound it finds and states the sentence;
   a new value would need a measurement nobody has.
4. Whether the zero-byte `<address>.taking-over` claim file goes with the sweep of a worktree that is gone.
   Round B1's sweep is where it would be met,
   and it is moot for the reason in detail 2:
   there is no claim file to sweep.
   B1 states that sentence in its own module doc.
5. Whether one second is the right wait for a scope that reports no process number.
   Round C1 meets it,
   and rule `LQM` decides how:
   the round measures the probe and the scope's start on the rented machine's manager container and cites the
   measurement beside the constant,
   the way the branch's own design page cites its 2-second probe.
   If a round cannot make that measurement,
   the value is the one question this detail owes,
   and it is written here as
   that condition rather than as a question:
   the constant either carries a measurement of the round's own or the owner's decision,
   and a round that has neither does not ship it.

## The questions for the owner

Two questions are owed,
and no more.
Each is written whole,
in the form the questions draft of 2026-12-02 uses:
the question as the owner would read it,
the facts with their sources,
the options best first,
and the ranking with a reason for every adjacent pair.

### Whether the base may start the wrapper's own executable as a child

The question as the owner would read it:

> On 2026-11-03 you said
> "We should never invoke ourselves recursively.
> That's bad design.
> Audit,
> remove,
> and ban that design aggressively.",
> and on 2026-12-01 you answered a question about starting the wrapper again with
> "Don't we already have the service?",
> after which the record says the rule "stands as it is".
> On 2026-11-12 you decided the commit service needs no service manager and is
> "started,
> found,
> replaced and stopped by the wrapper itself,
> as Bazel's client does with its server".
> Bazel's client starts its own executable.
> A wrapper that starts its own commit server does the same:
> one command forks,
> the middle process forks again,
> and the server is the wrapper in its service mode.
> The two cannot both hold as written.
> Which holds for this one start?

The facts and their sources:

- The sentence,
  its home and its context:
  `doc/planning/cli-git-no-self-invocation.md`,
  the owner's words quoted above,
  the incident of release 0.5.26,
  and the rule as built:
  "The wrapper never starts its own executable,
  whether as a child ... with one exception the owner answered on 2026-11-24",
  which is the ZED hook's file name.
- The mechanical ban:
  `source_guard/no_self_invocation_tests.rs` `the_release_code_never_starts_the_wrapper_or_writes_shell_text`,
  with two exceptions that read the path and start nothing (`no_self_invocation_rules_tests.rs`,
  `ALLOWED`).
- The 2026-12-01 exchange,
  where a round stopped at that guard and the owner pointed at the commit service:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5991`
  and the note after it.
- The decision of 2026-11-12 and its words "as Bazel's client does with its server":
  `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:21`,
  `:94` to `:96`.
- What `main` does today:
  the unit names a per-user program link which the manager starts,
  and the wrapper writes
  that link (`service_provision_the_unit_texts.rs:57` to `:66`),
  so the wrapper already causes its own executable to start,
  through another program.
- The branch built the child start and its controls (`service_server_start_spawns_a_detached_process.rs`,
  `the_started_process_leaves_the_commands_session_and_writes_to_its_file`),
  and its Alpine run committed with no manager in 80 ms.

The options:

1. One exception for the commit service,
   written beside the ZED hook's,
   and named in a record (Recommended).
   How it works:
   the source guard's `ALLOWED` list gains one entry for the one file that `execv`s the server,
   the record says why (the server is a mode of the same program,
   named by an argument and never by `argv[0]`,
   and it is the process the wrapper owns,
   not a program Git or a hook starts),
   and a narrow control holds every other file to the ban.
   What it changes for good:
   the base can be built,
   and the ban keeps its force everywhere else.
   What it gives up:
   the sentence loses the word "never".
2. No exception,
   and the base starts the server through the manager's own client where a manager exists,
   refusing where none does.
   How it works:
   the wrapper runs `systemd-run --user --scope` (or nothing) and never `execv`s itself.
   What it changes for good:
   the ban stands as written.
   What it gives up:
   the decision's own requirement,
   since a machine with no manager then has no commit service,
   and issue 6386's twelve states are not rebuilt.
3. A second installed program that is the server,
   started by the wrapper.
   How it works:
   a small binary of its own is installed beside the wrapper and started as a child.
   What it changes for good:
   the wrapper starts a program that is not itself.
   What it gives up:
   the owner's rule that nothing of the wrapper starts at login and that the wrapper is one executable,
   the install's own story (a second file to install,
   to version and to link),
   and the service's identification of its own release.

Ranking:
1 > 2 > 3.
1 over 2 because 2 refuses the decision the owner made on 2026-11-12 and leaves the twelve states unbuilt,
and because the shape 2 permits (running `systemctl` and `systemd-run` for everything) asks a manager for what the
decision says must not depend on one.
2 over 3 because 3 buys the exception's absence at the price of a second installed program,
which the repository's own records have refused once already when a helper was weighed against an exception
(same record,
"One more exception > A helper program > Fork,
no exec").
1 over 3 for that same reason from the other side:
1 keeps one executable and one install.

What would settle it without the owner:
nothing.
No reading of the guard settles it,
because the guard implements the sentence and the decision contradicts the sentence;
and a probe cannot answer a question about what the owner wants.

### Whether the enhancement may create a transient unit

The question as the owner would read it:

> On 2026-11-12 you said the wrapper may use a service manager where there is one,
> as an enhancement,
> and the record you answered reads "no enhancement writes a unit file or asks for a reload".
> The one thing a manager gives that the wrapper cannot give itself is a cgroup of its own for the commit service,
> so a memory kill does not take the agent's shell with it.
> The way to get that without a file is a transient unit:
> `systemd-run --user --scope`,
> which asks the manager to
> create a unit that has no file anywhere and never exists after the process ends.
> Is a transient unit within "writes no unit file",
> or is it the thing that sentence forbids?

The facts and their sources:

- The words:
  `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:134` to `:143`
  ("no enhancement writes a unit file or asks for a reload"),
  and `:180` to `:184` (a manager "is asked where there is one,
  as an enhancement").
- What a transient unit is,
  from systemd's own source and manual,
  as the branch's page reads them:
  `systemd-run --scope` creates it with `StartTransientUnit` and it is not a file under the unit search path
  (`src/run/run.c` lines 1997,
  2620,
  2813;
  `man/systemd-run.xml` lines 76 to 81).
- What the base loses without it:
  the service lives in the cgroup of whatever started it,
  which on this machine is an agent's shell cgroup with a memory cap,
  and a kill under memory pressure ends that cgroup whole
  (`doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md`).
- The cost the branch measured:
  one probe and one call per start,
  both off the path a commit waits on,
  both bounded,
  and a reload on this machine once held the manager for 139,770 ms (issue 6286).

The options:

1. A transient scope,
   asked through the manager's own client,
   bounded,
   with the base's plain start as the fallback
   (Recommended).
   How it works:
   a two-second probe,
   then the same start words wrapped in `systemd-run --user --scope` with the start wait plus one second;
   every failure ends in the plain start once.
   What it changes for good:
   the service has a cgroup of its own wherever a manager answers,
   and no file is written.
   What it gives up:
   one program of the manager is started per service start,
   and a manager that is busy costs the first commit of a worktree that extra second.
2. No manager use at all:
   the base only.
   How it works:
   the wrapper always starts the server itself and never runs a manager's program.
   What it changes for good:
   the wrapper names no manager anywhere,
   and the two source guards are absolute.
   What it gives up:
   the service stays in the starter's cgroup,
   where a memory kill takes the agent's shell with it.

Ranking:
1 > 2.
1 over 2 because the cgroup is the one loss the base cannot answer,
the cost is bounded and off the commit's own path,
and the owner's direction was to use a manager as an enhancement rather than not at all;
and the one thing 2 buys that 1 does not,
the source guards' absoluteness,
is a test's shape rather than a state a person meets.

What would settle it without the owner:
nothing.
The words "unit file" are the owner's,
and whether a unit without a file is one is what they meant,
not what the tree does.

## Every sentence of `main`'s pages that the decision replaces

Each sentence below states the manager as the way the commit service is started,
found,
stopped,
logged or swept,
which the decision's words replace.
Each is given with its path and line at this base and the round that corrects it.
The lines of `SPEC.md` and `README.md` are the base's alone:
those two pages took forty-six and forty-three commits between this base and `origin/main`'s `06267488ab`,
so a round that corrects them matches each sentence by its text and never by its line number.
Round E1 is the writer for all of them;
the round named beside each is the round whose change makes it false,
so the reader can tell whether a sentence is already stale at a given merge.

What this list leaves out,
and why:
sentences about systemd as this machine's tooling
(the gate's transient scopes,
`native:gate`'s units,
the ZFS boot units,
the guest drivers),
sentences about the ZFS mount generator,
and every sentence about a manager that the enhancement will still ask
(the probe,
the scope,
the retirement's `systemctl --user stop`).
Those stay true after the rebuild.

### `doc/planning/cli-git-resident-service.md`

- `:325` to `:326`,
  "The service is never started by the wrapper."
  / "The operating system starts it on demand through socket activation,":
  replaced by the decision of 2026-11-12;
  corrected by E1,
  made false by A1.
- `:352` to `:353`,
  "Socket activation:"
  / "the manager (systemd on Linux,":
  made false by D2.
- `:1206`,
  "activation unit files for systemd and a development entry that binds the abstract socket,":
  made false by D2.
- `:1293`,
  "the client may not run `systemctl`.":
  still true of a start and of a reload;
  E1 says which words it keeps.
- `:1301`,
  "unit files are configuration,":
  made false by D2.
- `:1433` to `:1434`,
  "Real systemd socket activation (transient units,"
  / "`systemd-run --user --socket-property=ListenStream=...`):":
  made false by D2,
  whose address is bound by the server.
- `:1458`,
  "the install command that fills `@SERVICE_BINARY@` and `@GIT@` in the unit files and enables the socket;":
  made false by D2.
- `:1492`,
  "The unit files are configuration the service manager reads;":
  made false by D2.
- `:1498`,
  "the service is used when the socket unit file exists in the account's `systemd/user` directory,":
  made false by A1.
- `:1620` to `:1622`,
  "and `RestartSec=` defaults to 100 ms (`systemd.service(5)`,"
  / "systemd 262 on the owner's host,"
  / "read with `systemctl --user show -p DefaultRestartUSec`).":
  made false by D2,
  which ships no restart.
- `:1753`,
  "user manager's `systemctl --user set-environment` and a restart),":
  made false by A5,
  which names `service stop`.
- `:1771`,
  "which is the one the unit file gives it,":
  made false by D2.
- `:1777` to `:1778`,
  "The fix on the person's side is to make the variable part of the user manager's environment" /
  "(`systemctl --user import-environment`,":
  made false by D1,
  which starts the server from the command's own environment.
- `:2127`,
  "socket activation (OS starts it) or a loud,":
  made false by A1.
- `:2151`,
  "the first commit that needs the service makes socket activation":
  made false by A1.
- `:2162`,
  "1.
   Remove units of an earlier release from `~/.config/systemd/user` (they outrank runtime units in the
  unit search path),":
  replaced by C2's retirement;
  made false by D2.
- `:2168`,
  "2.
   Write the templates `cli-git@.socket` and `cli-git@.service` into
  `$XDG_RUNTIME_DIR/systemd/user` through a temporary file and a rename,":
  made false by A1.
- `:2179`,
  "3.
   Reload the manager only when a unit file that already existed changed or went away (an upgrade moved the program).":
  made false by A1.
- `:2188`,
  "errors ignored) when a unit file was already there,":
  made false by A1.
- `:2195`,
  "the daemon is in its own cgroup (`doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md`).":
  made false by A1 and restored by C1 for the machines where the enhancement runs.
- `:2198` to `:2199`,
  "else `$XDG_RUNTIME_DIR/bus`) as `org.freedesktop.systemd1`" / "on `/org/freedesktop/systemd1`:":
  made false by D2.
- `:2203`,
  "signatures in `org.freedesktop.systemd1(5)`.":
  made false by D2.
- `:2217`,
  "(`systemd_dbus.rs`):":
  made false by D2.
- `:2229`,
  "whole client was verified once against the real user manager with a uniquely named runtime-only probe unit
  (written,":
  made false by D2.
- `:2238`,
  "The retirement stops the earlier `cli-git.socket` and `cli-git.service` wherever their unit files are:":
  replaced by C2.
- `:2244`,
  "service with no unit file of that name anywhere also sends the stops,":
  made false by D2.
- `:2257`,
  "`systemctl --user stop` remedy;":
  made false by A5.
- `:2279`,
  "unit files by rename.":
  made false by A1.
- `:2281`,
  "(`systemctl --user stop 'cli-git@*.service' 'cli-git@*.socket'`) and to commit once with the older release
  only after they are":
  made false by A4,
  whose command ends a wedged service.
- `:2357`,
  "then fails with a message naming `systemctl --user restart cli-git.service`.":
  made false by A5.
- `:2378`,
  "no session bus or no user manager is the plain message with the remedy for the platform;":
  made false by A1.
- `:2395`,
  "What a machine without a user manager does:":
  made false by A1,
  which is what every machine now does.
- `:2431` to `:2433`,
  "Measured reload of the user manager (record,
  no claimed connection)" / "The first probe against the real user manager called `Reload` and then `StartUnit`.":
  made false by D2,
  which ships no such call.
- `:2514` to `:2520`,
  "cron (the default `crond` PAM stack has no `pam_systemd`),"
  through "the user manager runs (a login session,":
  made false by A1 and A6,
  which serve those states.
- `:2734` to `:2735`,
  "A systemd user service does not inherit the terminal's environment,"
  / "and no secret is written into a unit file.":
  made false by A1,
  whose server inherits the command's environment deliberately.
- `:2773`,
  "Only a machine with no user manager keeps the earlier path,":
  made false by D1.
- `:2967`,
  "and the earlier route in `commit_command.rs` once a machine without a user manager gets the":
  made false by A1 and D1.
- `:3127`,
  "Linux without user services names `loginctl enable-linger`) and changes nothing,":
  made false by A1.

### `package/git-policy/cli/SPEC.md`

- `:13097` to `:13103`,
  "and it writes no unit,"
  / "asks no manager for a start,"
  / "and starts no process."
  / "A service killed between that look and the connection is started by the connection itself:"
  / "the socket unit keeps listening,"
  / "which is what socket activation is for,":
  made false by A1,
  whose client starts the server.
- `:14603` to `:14610`,
  "and the restart and the manager-wide reload that followed ended the desktop session" through
  "(`src/native/service/systemd_dbus.rs`,"
  / "`RestartUnit`).":
  made false by A5,
  which ends the process through its note instead of asking a restart.
- `:14646` to `:14647`,
  "A socket unit the manager already holds at another address is asked about before this command starts anything,"
  / "so a runtime directory of its own leaves no unit listening for a worktree it never looks at.":
  made false by A1.
- `:15168` to `:15170`,
  "or install the release it belongs to and stop the newer service with `STOP_COMMAND`" /
  "(`systemctl --user stop 'monochromatic-git-policy-cli@*.service'`),"
  / "because a restart starts the program the manager's unit still names.":
  made false by B2 and A4.
- `:15174`,
  "Provisioning never asks the manager to re-read the units it holds.":
  made false by D2,
  which ships no provisioning.
- `:15221` to `:15231`,
  "The link the releases before this one named in every unit text they wrote" through "and it is
  dropped rather than reloaded (`service_provision_instance_unloaded.rs`):":
  made false by C2 and D2.
- `:15283` to `:15300`,
  "The wrapper's client of the manager has no `Reload` member at all (`systemd_dbus.rs`),"
  through
  "whose arm from `main` ends an unrelated `Type=dbus` service and its target and whose arm from this release keeps
  both.":
  made false by D2,
  which ships no client of the manager.
- `:15306` to `:15309`,
  "The record of the unit texts the manager last read is per unit instance" through "removed with
  the note of a stopped instance by the sweep of a removed worktree).":
  made false by D2.
- `:15529`,
  "a context with no route (a non-systemd session,":
  made false by A1 and A6.
- `:18153` and its section,
  "The wrapper never starts itself as Git":
  this one stays;
  A1 changes what it has to say about the wrapper's own executable,
  and E1 adds the sentence the owner's answer of 2026-12-02 gives.
- `:18406` to `:18407`,
  "The record is the `--git` option on the `ExecStart` line of the unit
  `monochromatic-git-policy-cli@.service` that the wrapper writes below" / "`$XDG_RUNTIME_DIR/systemd/user`
  (`service_provision.rs`) when it sets up the commit service.":
  made false by A7.
- `:20068` to `:20078`,
  "Every non-dry-run commit command line is landed by the resident commit service of the worktree:"
  through "the same resources plain Git gets.":
  made false by A1 and C1,
  which give the service a scope where a manager answers.
- `:20071` to `:20072`,
  "The wrapper never starts the service itself,"
  / "and it has no other way to land a commit.":
  replaced by the decision;
  made false by A1.
  This is the sentence the questions draft of 2026-12-02 quotes at `:19941`,
  a line number
  that has moved since.
- `:20094`,
  "and the note provisioning wrote beside the socket,":
  made false by A1,
  which writes the note from the server.
- `:20102` to `:20104`,
  "It stops its socket unit with the job mode that leaves the units requiring it alone,"
  through
  "and a stop of that unit from inside the service would signal it before it could stop its own socket and leave its
  files as the sweep finds them.":
  made false by B1.
- `:21042`,
  "the worktree has one systemd unit,":
  made false by A1.
- `:22049` to `:22051`,
  "The socket unit names it with `%t`,"
  / "the manager's own runtime directory,"
  / "and nothing about this form changed.":
  made false by A1.
- `:22060` to `:22075`,
  "The socket unit names it with `ListenStream=@…/%i`,"
  through "which the manager's own working directory is not.":
  made false by A1 and D2.
- `:22093` to `:22101`,
  "A commit on a machine where no socket answers and no user service manager can be asked to
  start one" through "where Linux without user services names `loginctl enable-linger` and the requirement of a systemd
  user manager,":
  made false by A1;
  the sentence's own state is what A1 removes.
- `:22118`,
  "(`ulimit -n` for this account and `systemctl --user show --property=DefaultLimitNOFILE` for the service),":
  made false by D2;
  the shell's own limit remains the one E1 names.

### `package/git-policy/cli/README.md`

- `:30`,
  "A unit file that an older program wrote starts the commit service with the earlier word,":
  made false by C2
  and D2,
  which retire that unit instead of reading it.
- `:95` to `:96`,
  "so an upgrade or a downgrade changes no unit text and nothing has to make the user manager re-read what it holds."
  / "A `systemctl --user status` of the service shows that link as its program.":
  made false by D2.
- `:177` to `:181`,
  "The service is started by the operating system on the first commit (socket activation),"
  through "and on a machine where no service can be reached or started a commit stops with a plain message and changes
  nothing.":
  replaced by the decision;
  made false by A1.
- `:2296` to `:2310`,
  "Each worktree has a commit service socket unit and a service unit,"
  through "and a manager that cannot be reached is logged and never fails the removal.":
  made false by B1 and D2,
  whose removal ends the service through its note.
- `:2324`,
  "it takes no options and looks at every unit instance of the user,":
  made false by B1.
- `:2326` to `:2327`,
  "Each commit service setup writes the worktree's Git directory into the folder it writes its unit
  files to" / "(`$XDG_RUNTIME_DIR/systemd/user/monochromatic-git-policy-cli-worktree-notes/<hash>.git-dir`),":
  made false by A1.
- `:2347`,
  "because the manager leaves the socket file of a stopped socket unit in place,":
  made false by B1.
- `:6333` to `:6334`,
  "An account without user services is still told `loginctl enable-linger`,"
  / "which is also what a session bus with no user manager behind it says.":
  made false by A1.
- `:6345` to `:6346`,
  "names `ulimit -n` for this account and `systemctl --user show --property=DefaultLimitNOFILE` for the service,"
  / "and keeps `loginctl enable-linger` among the ways forward.":
  made false by D2 and A1.
- `:6415`,
  "a restart of that one unit (`systemctl --user restart` and the name the status printed),":
  made false by A4 and A5.
- `:10939` to `:10952`,
  "It is started by the first command that needs it,"
  through "restart a unit it already holds,":
  made false by A1 and D2,
  which writes no unit and asks one thing only.
- `:10968` to `:10969`,
  "A service that never greets is restarted once at the whole start ceiling,"
  / "and a commit
  that ends there names the journal command.":
  made false by A5.
- `:10971` to `:10976`,
  "The first commit that needs the service sets up its socket activation itself,"
  through "only when they differ (a release changed the":
  made false by A1.
- `:11015` to `:11024`,
  "the link and the record of what the manager was told are right and the socket file is there it
  opens no connection to" through "the first connection arrives.":
  made false by A1 and D2.
- `:11025` to `:11034`,
  "Units that an earlier release wrote into `~/.config/systemd/user` are recognized by their"
  through "and fails naming it when" / "it will not stop.":
  made false by C2.
- `:11038`,
  "stop `monochromatic-git-policy-cli@*.service` and `monochromatic-git-policy-cli@*.socket` with
  `systemctl --user stop` before committing":
  made false by C2,
  which does it.
- `:11096`,
  "the commit says so and names `systemctl --user restart cli-git.service`.":
  made false by A5.
- `:11130`,
  "so a variable only your terminal has (an ssh agent address) must also be in the user manager's":
  made false by D1,
  which starts the server from the command's own environment.
- `:11467` and `:11498`,
  "# sh:
  the unit instance of the worktree you are in" and "`systemctl --user list-units --all
  'monochromatic-git-policy-cli@*.service'` lists the instances that exist.":
  made false by A1.
- `:11730` and `:11739`,
  "and neither the unit file nor the running process names that directory,"
  and "because a socket unit has no idle exit,":
  made false by A1 and B1.

## That no two rounds which may run beside each other name one file

Each round's file list above is the set of paths that round may write.
A wave is a set of rounds that may run at once.
The check reads this page,
takes each wave's rounds' file lists,
and looks for a path two of them share.

The lists are written above as one `- Changes:` bullet per round,
so the check reads this page itself and not a second copy of the lists.
It is kept as text beside this page,
where the exemplar plan keeps its own:
`doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds-evidence/check-file-lists.ts.txt`,
with its whole output beside it as `check-file-lists-output.txt`.
The page and the two evidence files are added in one commit when this proposal is taken up:

```sh
# in the worktree, from the repository's top level
cp doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds-evidence/check-file-lists.ts.txt ~/temp/agent/check-file-lists.ts
node ~/temp/agent/check-file-lists.ts doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds.md
```

Its last line of counts reads

```text
no path is named by two rounds of one wave
```

and its per-wave lines read:

```text
one A1: 17 paths
one B3: 2 paths
two A2: 8 paths
two A3: 7 paths
two A6: 6 paths
two A7: 6 paths
three A4: 6 paths
three A5: 9 paths
three B1: 12 paths
three B2: 5 paths
four C1: 7 paths
five C2: 6 paths
six D1: 9 paths
seven D2: 39 paths
eight E1: 3 paths
--- rounds with no wave: none
no path is named by two rounds of one wave
```

The command's output also lists every path two rounds of *different* waves share,
which is allowed only where the later round waits for the earlier one.
That list,
and this page's reading of it,
is:

```text
landing/service_commit_input_notes_and_embedded_commit.rs: A1 (wave one), A6 (wave two), D1 (wave six)
landing/service_commit_input_notes_and_embedded_commit_tests.rs: A6 (wave two), D1 (wave six)
landing/service_route.rs: A1 (wave one), A6 (wave two)
landing/service_route_tests.rs: A1 (wave one), A6 (wave two)
service/mod.rs: A1 (wave one), A3 (wave two), B2 (wave three), C1 (wave four), C2 (wave five), D2 (wave seven)
service/service_host_of_a_worktree.rs: A1 (wave one), A6 (wave two), C1 (wave four)
service/service_host_of_a_worktree_tests.rs: A1 (wave one), A6 (wave two), C1 (wave four)
service/service_server_log_file_of_an_instance.rs: A1 (wave one), A2 (wave two)
service/service_server_log_file_of_an_instance_tests.rs: A1 (wave one), A2 (wave two)
service/service_server_start_by_the_wrapper.rs: A1 (wave one), C1 (wave four), C2 (wave five)
service/service_server_start_by_the_wrapper_tests.rs: A1 (wave one), C1 (wave four), C2 (wave five)
```

Read against the "Waits for" of each later round:

- A6 waits for A1,
  which is the commit input notes,
  the route,
  its tests,
  the host and its tests.
- A2 waits for A1,
  which is the log file and its control.
- A3 waits for A1 and A7,
  which is `service/mod.rs` alone.
- C1 waits for A1,
  which is the host,
  the start and their controls.
- C2 waits for A1 and C1,
  which is the start and its control.
- D1 waits for A6,
  which is the commit input notes and its control.
- D2 waits for every wave above,
  which is `service/mod.rs`,
  the start and the host.
- B2 waits for nothing and shares `service/mod.rs` with four rounds that stand in four other waves:
  that file holds every release file's line,
  so no two rounds add one beside each other,
  and a wave is the unit that keeps them apart.

Three things the check cannot see and this page says instead:

- A round that adds a release file holds its folder's `mod.rs`,
  and a list that named a new file without its `mod.rs` would hide a collision from the check.
  So every round above that adds a release file names its folder's `mod.rs` in its own list,
  and no two rounds of one wave name one `mod.rs`.
  That is why A3,
  B2,
  C1,
  C2 and D2 stand in five waves:
  each writes `service/mod.rs`.
- A "must not touch" list is not part of the check,
  because it is a promise rather than a write;
  it is what keeps two rounds of different waves from colliding on a file one of them changes in a later wave.
- The check compares the paths the page writes as code spans inside the round's own `- Changes:` bullet,
  so a path named only in a round's prose is not seen.
  Each round above names every release file,
  every test file it adds,
  and every folder `mod.rs` it writes,
  and its prose names the rest.

## The rounds of other work on `main` today that change the same files

The session asked which rounds of other work on `main` today change the same files as these,
so that the two can be ordered.
Measured over `origin/main` since 2026-11-29,
for the paths each wave writes:

```sh
# in the worktree, at this page's base, from the repository's top level
git log --since=2026-11-29 --oneline origin/main -- package/git-policy/cli/src/native/service \
  package/git-policy/cli/src/native/landing package/git-policy/cli/src/native/invocation \
  package/git-policy/cli/src/native/binary package/git-policy/cli/src/native/source_guard \
  package/git-policy/cli/src/native/worktree | wc --lines
# 521
git rev-list --count --since=2026-11-29 origin/main -- package/git-policy/cli/src/native/service
# 31
git rev-list --count --since=2026-11-29 origin/main -- package/git-policy/cli/src/native/landing
# 83
git rev-list --count --since=2026-11-29 origin/main -- package/git-policy/cli/src/native/invocation
# 18
git rev-list --count --since=2026-11-29 origin/main -- package/git-policy/cli/src/native/binary
# 159
git rev-list --count --since=2026-11-29 origin/main -- package/git-policy/cli/src/native/source_guard
# 112
git rev-list --count --since=2026-11-29 origin/main -- package/git-policy/cli/src/native/worktree
# 108
```

Six folders,
521 commits in three days,
is the whole of the wrapper's service layer:
these rounds do not have the folders to themselves.
The digit is not stable and is not meant to be read as one:
the same command answered 524 three minutes earlier,
while `origin/main` was taking commits,
so the reader re-runs it rather than trusting this page's copy.

What is quieter is the files this plan names one at a time.
The same `git rev-list --count --since=2026-11-29 origin/main -- <path>` answers:

- 4 for `service/mod.rs`,
- 4 for `service/wait_ceilings.rs`,
- 4 for `landing/service_route.rs`,
- 2 for `binary/binary_commit_when_the_service_stops_tests.rs`,
- 348 for `SPEC.md` and 301 for `README.md`,
- and 0 for ten of the others,
  among them `service/service_client_listen_and_ask_to_retire.rs`,
  `service/service_is_gone_after_a_stop.rs`,
  `service/service_units_of_removed_worktrees.rs`,
  `landing/service_route_what_the_status_answers.rs`,
  `service/service_client_reach_service.rs`,
  `invocation/management_arguments.rs`,
  `invocation/real_git_record.rs`,
  `source_guard/no_start_at_login_tests.rs` and `source_guard/service_lock_inventory_tests.rs`.

The reading for the session:

- The two pages are the busiest files in the package and round E1 is their only writer here,
  so E1's merge is the one to place against whichever docs round holds `SPEC.md` that day,
  and E1 rebases before its first push.
- `landing/service_route.rs`,
  `service/mod.rs` and `service/wait_ceilings.rs` moved four times each in three days,
  so rounds A1,
  A6,
  A3,
  B2,
  C1,
  C2 and D2 want a rebase onto `origin/main` before their first push and again before their merge,
  not only after their last commit.
- The rest of the service layer has not moved,
  so a round whose files answer 0 above can be ordered anywhere.
- No round of this plan is itself listed in that log:
  the plan's own branch changes no file of the package.

## What this page did not verify

- No round was built and no test was run.
  Every statement about a round's code is a read of `main` at `1a9604afbb`,
  of the branch at `7683cdd75f`,
  and of the two records.
  A read says what the code says;
  only a build says whether a round's change compiles.
- Whether the branch's tests pass at its tip:
  not run,
  and no round should ever run them;
  each round writes its own against its own tree.
- Whether the base's start and its marker are small enough for one agent.
  A1 is the largest round here:
  four release files,
  five test files,
  six changed files and two deleted.
  If its brief's writer finds it too large,
  the split is the branch's own:
  the host and the detached process first,
  wired to nothing,
  then the start and the marker.
  This page does not take that split because a module wired to nothing has no state to show and the crate's own lint
  reads an unreachable `pub(crate)` item as dead code.
- Whether the Alpine container the decision names builds a musl wrapper inside the rented machine's own bounds.
  The branch's run took fifteen minutes and twenty-seven seconds to build and needed its own Containerfile;
  this page names the proof and not its recipe,
  and round A1's report must carry the recipe it used.
- Whether `test:service-manager` can be rewritten to prove the enhancement rather than the reload.
  Its shape is `main`'s,
  its premise is provisioning,
  and round D2 owns the rewrite.
  What would settle it is D2's own run of that task on a rented machine.

## What this page chose that the brief did not decide

- The round labels and their grouping (`A` the base,
  `B` the records,
  `C` the manager,
  `D` the removal,
  `E` the words) are this page's.
- The order of the base beside the removal,
  and the rule that no release is cut between A1 and D2,
  is this page's,
  for the reason given in "The order this page chooses,
  and why it is not the decision's to make".
- The claim file,
  the beat file and the grace period are not built,
  which the sizing rule decides rather than a record;
  the three sentences that replace them are A1's,
  B1's and C1's.
- `service settle-earlier-batches` and `service stop-units-of-removed-worktrees` stay,
  and keep asking a manager of this session only to stop a unit an earlier release loaded;
  the page weighs removing them and finds nothing on record
  that a person asked for their removal.
- The three pages are corrected by one round at the end rather than by each round beside its change,
  because a round that writes `SPEC.md` shares that file with every other round that writes it,
  so the rule that no two rounds running beside each other name one file would become a chain of every round.
  The cost is stated where it is paid:
  between A1 and E1 the pages describe the manager's model.

## Seen on the way

- `main`'s `binary_service_no_manager_tests.rs:97` to `:100` still prints the `loginctl enable-linger` remedy for a
  state issue 6815 showed it misnames;
  A1 removes both the state and the remedy.
- `main`'s `service_server_socket_binding.rs:167` probes a stale socket with a plain blocking `connect`,
  which waits on a full queue;
  on `main` no client takes an address over,
  so the wait is not on a commit's path,
  and A1 makes it one.
