# Report: the rebuild of the commit service that needs no service manager, laid out in rounds

Unapproved and non-final:
an unapproved proposal written by a Pi run on 2026-12-02 whose completion the owner declares.
This run was ended once by a provider's server error and resumed;
nothing of the task changed and nothing in it was lost.
It read and changed no file of the repository and committed nothing:
the plan is `keep/plan.md`,
written to stand at
`doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds.md`.
Nothing was built,
no test was run,
no container,
guest or rented machine was started,
and no command changed a repository of this account.

`main` was read at `1a9604afbb`,
the commit this worktree came with,
and every reading was checked once more at `origin/main`'s `06267488ab`,
and again after the last merge of `main`,
at its `aac197c6b8`,
whose `package/git-policy/cli` tree is the same object
(`290683c70e`).

## Which survey rows still hold on `main` at this base, and which changed

All twenty-four hold;
none changed.

The survey read `main` at `c5a6301791`,
and the package's tree is the same object there and at this base:

```sh
# in the worktree
git rev-parse 1a9604afbb:package/git-policy/cli
git rev-parse c5a6301791:package/git-policy/cli
# 41aa63faaaadaefdaee34e0a73f3d2c00117b9ec for both
```

So no line could have moved,
and every path and line each `ROUND` and `SENTENCE` row names was nevertheless read again.
The plan's "Which survey rows still hold at this base" carries the twelve `ROUND` rows and the two `SENTENCE` rows,
each with the code path at this base and the control or `NONE`:

- `S1`,
  `S2`,
  `S3`,
  `S4`,
  `S6`,
  `S9`,
  `S10`,
  `S14`,
  `S15`,
  `S16`,
  `S17`,
  `S18` are `ROUND` and `NONE` or mechanism-different on `main`,
  as surveyed.
- `S13` (the beat file) and `S21` (the connect bound) are `SENTENCE`,
  and `main` answers both another way:
  a protocol heartbeat (`service/service_server_beats_while_recovering_tests.rs:279`) and
  `CONNECT_CEILING` of five seconds (`service/wait_ceilings.rs:580`).
- Two of the survey's own citations are off by a line or two and were corrected here:
  `binary/binary_commit_when_the_service_stops_tests.rs` asserts `SIGSTOP` at `:474`,
  the exit code at `:495`,
  the ten-second wait at `:499`,
  "was not made" at `:504` and "restart" at `:516`
  (the survey wrote `:478`,
  `:499`,
  `:509`,
  `:522`).
- One citation moved after my base and before the tip:
  `a_signed_commit_replaces_a_running_0_5_4_service_whose_program_was_deleted` went from
  `binary/binary_service_upgrade_tests.rs:133` to `:139`,
  because a round on `main` began quoting the program path its own words print
  (`landing/service_messages_of_no_service_and_no_manager.rs`,
  changed in `1a9604afbb..origin/main`).
  Round C2's control names `:139`.
- `SPEC.md` and `README.md` took 46 and 43 commits between my base and the tip,
  so every line number the plan gives for those two pages is the base's,
  and round E1 is told to match each sentence by its text.

Every other file the plan cites answered zero commits between the base and the tip,
measured one at a time with `git rev-list --count --since=2026-11-29 origin/main -- <path>`,
except four lines of `service/mod.rs`,
`service/wait_ceilings.rs` and `landing/service_route.rs`,
which appear in the plan's "The rounds of other work on `main` today that change the same files".

## What the decision's words decide about the first change, and what they leave open

They decide the removal,
and they decide that an enhancement exists.

- "Remove systemd as a hard dependency.
  Bazel doesn't need it."
  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:21` to `:22`)
  with what the record reads it to require,
  "The commit service is started,
  found,
  replaced and stopped by the wrapper itself,
  as Bazel's client does with its server" (`:94` to `:100`),
  rules out the second way becoming the shipped design.
- "no enhancement writes a unit file or asks for a reload" (`:143`) rules out `main`'s provisioning in any form:
  its two templates,
  `service_provision*` and the D-Bus client write the very files the sentence names.
  That is the survey's second option become a requirement,
  not a choice.
- "a manager is asked where there is one,
  as an enhancement" (`:180`) keeps a manager path,
  and that path writes no file and asks no reload.

They leave three things open,
and the plan says what each costs:

1. Whether the enhancement may create a transient unit through the manager's own client.
   "no enhancement writes a unit file" names a file,
   and a transient unit has none.
   This is the owner question "Whether the enhancement may create a transient unit";
   only round C1 waits for it.
2. In what order the base and the removal may land in `main`'s tree.
   The words speak of what a release does,
   not of an intermediate merge.
   The plan decides that,
   and states it:
   the base is built beside `main`'s provisioning in waves one to five,
   every path that provisioned is moved onto the base in D1,
   and the manager-only code is deleted in D2,
   with no release cut between A1 and D2.
3. What `main`'s management commands become when nothing provisions.
   They keep working by reading the service's own records and asking a manager of this session only to stop a unit
   an earlier release loaded,
   which is neither a unit write nor a reload.
   That is a sentence and one file each,
   not a round,
   by the project's sizing rule.

## How the recorded sentence on self-invocation stands with the decision

They cannot both hold as written,
and the plan does not decide it.

The sentence,
recorded on 2026-11-03,
is quoted in `doc/planning/cli-git-no-self-invocation.md`
and built as:
"The wrapper never starts its own executable,
whether as a child,
as a Git hook command or `-c` argument,
as a shim it writes,
or through dispatch on the name it was started as (`argv[0]`),
with one exception the owner answered on 2026-11-24",
which is the ZED hook's file name.
Its incident is Git starting the wrapper from a path the wrapper wrote.
It is also recorded in `package/git-policy/cli/SPEC.md:18153` (about the search for the real Git)
and in `doc/decision/cli-git-typed-network-command-next-step-at-a-new-host-key.md:37` (about a typed network command),
and a source guard refuses the shape in release code
(`source_guard/no_self_invocation_tests.rs`,
`the_release_code_never_starts_the_wrapper_or_writes_shell_text`).

The decision of 2026-11-12 says the opposite for this one start:
"as Bazel's client does with its server" (`:96`),
and Bazel's client `execv`s `bazel` itself.
The rebuild's base is exactly the banned act:
one command forks,
the middle process forks again,
and the server is `execv`'d from the wrapper's own path.
`main` today already causes its own executable to start,
but through another program:
its unit names the per-user program link,
and the manager starts that link
(`service_provision_the_unit_texts.rs:57` to `:66`).
The owner's own answer of 2026-12-01 to a question about starting the wrapper again,
"Don't we already have the service?",
left the rule "stands as it is"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6018` to
`:6025`).

So one more owner answer is owed,
and the plan writes it whole with three options and a ranking:
an exception for the commit service,
no exception (which gives up the decision),
or a second installed program that is the server.

## The plan's rounds in order

Each line:
what it builds,
its files,
what it cuts,
what it waits for.

- Wave one,
  A1 "the command starts its worktree's server itself":
  rows `S1`,
  `S2`,
  `S3` and `S4`'s detached process;
  four new `service/` modules and their controls,
  `service/mod.rs`,
  the route,
  the commit input notes,
  the reversed `binary_service_no_manager_tests.rs` and a new `binary/binary_service_starts_tests.rs`;
  cuts the no-service-and-no-manager message (two files);
  waits for the owner's answer on self-invocation.
- Wave one,
  B3 "`service status` names another account's address":
  row `S17`;
  `landing/service_route_what_the_status_answers.rs` and a new test file;
  cuts nothing;
  waits for nothing.
- Wave two,
  A2 "the server's log has a cap,
  and the journal keeps the same lines beside it":
  row `S6`;
  the log module and the journald sink;
  cuts nothing;
  waits for A1.
- Wave two,
  A3 "the pid note names the process,
  and only that process is ended":
  row `S9`;
  two new modules,
  `service/mod.rs`,
  the server's note;
  cuts nothing;
  waits for A1 and A7.
- Wave two,
  A6 "a command with no runtime directory gets one under its home":
  row `S16`'s fallback;
  the host,
  the route and the commit input notes;
  cuts the no-runtime-directory refusal for a session with a home;
  waits for A1.
- Wave two,
  A7 "the real Git the service runs is recorded beside its socket":
  row `S8`'s move;
  the record,
  the fallback reader and the service's start;
  cuts the unit-text reader;
  waits for A1.
- Wave three,
  A4 "`service stop` asks this worktree's service to leave and ends a wedged one":
  row `S10`;
  the management grammar,
  a new stop module and `invocation/mod.rs`;
  cuts the restart advice with A5;
  waits for A1 and A3.
- Wave three,
  A5 "a commit whose service is frozen is served by a fresh one":
  row `S18`;
  the reach,
  its settings,
  the failure words and three assertions reversed in place;
  cuts the manager restart (`restart_unit`,
  `Bus::restart_unit`);
  waits for A1,
  A3 and A4.
- Wave three,
  B1 "the sweep and the is-it-gone question read the service's own records":
  rows `S11` and `S12`'s mechanism;
  the sweep,
  `service_is_gone_after_a_stop`,
  the files of a stopped instance,
  the management command and the worktree removal;
  cuts the manager's `ActiveState` and `StopUnit` callers;
  waits for A3.
- Wave three,
  B2 "a newer service is kept and an older one replaced":
  row `S14`;
  a new release-order module,
  `service/mod.rs`,
  the retire ask;
  cuts nothing;
  waits for nothing.
- Wave four,
  C1 "the manager is an enhancement of the base's start":
  row `S15`;
  a new manager-start module,
  `service/mod.rs`,
  the start and the host;
  cuts nothing;
  waits for A1 and the owner's answer on a transient unit.
- Wave five,
  C2 "an earlier release's units are retired without provisioning":
  row `S23`'s branch half;
  a new module,
  `service/mod.rs`,
  the start and the socket table;
  cuts nothing here (D2 cuts the old file);
  waits for A1 and C1.
- Wave six,
  D1 "the paths that provisioned now ask the base":
  the commit,
  the held push's wake,
  the auto-push trigger,
  the snapshot,
  the trash hand-over and the worktree removal;
  cuts every `provision` and `provision_when_needed` call and the `platform_without_manager` sentences;
  waits for A6,
  A7,
  B2 and C2.
- Wave seven,
  D2 "provisioning,
  the unit templates and the D-Bus client are gone":
  19 release files,
  8 test files,
  both unit templates and 2 test-support files deleted,
  two source guards installed,
  `zbus` removed from the manifest and the lock regenerated,
  the manager proof rewritten;
  cuts 4,770 lines in nineteen release files (measured by `wc --lines`,
  not by `tokei`);
  waits for D1,
  C1,
  C2,
  A4,
  A5 and B1.
- Wave eight,
  E1 "the package's words say what the build does":
  the sentences listed below,
  the two sentences of `S13` and `S21`,
  and a status note on the planning page;
  cuts every sentence the decision replaced and the `loginctl enable-linger` remedy;
  waits for every round above.

## Each question for the owner

- Whether the base may start the wrapper's own executable as a child.
  Recommended:
  one exception for the commit service,
  written beside the ZED hook's and named in a record.
- Whether the enhancement may create a transient unit.
  Recommended:
  a transient scope through the manager's own client,
  bounded,
  with the base's plain start as the fallback.

Both are written whole in the plan,
with the facts and their sources,
two or three options,
and a ranking whose adjacent pairs each carry a reason.

## Where the five details went

None of the five becomes a question;
each is answered by a record or by the project's sizing rule,
and the plan says which round meets it or which sentence replaces it.

- Detail 1,
  a grace period after `START_WAIT`:
  round C1,
  and rule `LQM` decides it,
  because a grace period is a new shipped limit with no measurement and no state on record loses work without it.
- Detail 2,
  a new name for the claim file:
  no round,
  because no claim file is built.
  The marker A1 builds and the address's own bind are the two arbiters,
  so a claim over two takers of a stale address is a state nobody has met that loses nothing;
  one sentence in A1's module doc.
- Detail 3,
  a shorter bound for a live-but-stopped service:
  round A5 keeps `main`'s measured bound and states the sentence,
  since a new value would need a measurement nobody has.
- Detail 4,
  whether the claim file goes with the sweep:
  moot for the reason in detail 2,
  and round B1 states it.
- Detail 5,
  one second for a scope that reports no process number:
  round C1 measures the probe and the scope's start on
  the rented machine's manager container and cites the measurement beside the constant,
  as rule `LQM` asks;
  a round that can make neither a measurement nor an owner decision does not ship the value.

## How I checked that no two parallel rounds share a file

The check reads the plan itself:
it takes each wave's rounds and each round's own `- Changes:` bullet,
extracts the code spans that are paths,
and looks for a path two rounds of one wave share.

The script is `keep/check-file-lists.ts`,
its whole output is `keep/check-file-lists-output.txt`,
and its last line reads `no path is named by two rounds of one wave`.
It also lists the eleven paths two rounds of different waves share,
and the plan reads each one back against the later round's "Waits for":
the route,
the commit input notes,
the host,
the start,
the log file and `service/mod.rs`,
each of which is exactly what the later round's wait names.
Its per-wave counts are A1 17 paths,
B3 2,
A2 8,
A3 7,
A6 6,
A7 6,
A4 6,
A5 9,
B1 12,
B2 5,
C1 7,
C2 6,
D1 9,
D2 39 and E1 3.

Two collisions were found by that check while I worked and were fixed before it passed:
A3 and A7 both named `service_main.rs` in wave two,
and an earlier draft had test files written as "its `_tests.rs`",
which the check cannot see,
so every test file is now named in full.

Three things the check cannot see and the plan says instead:
a round that adds a release file names its folder's `mod.rs`,
so A3,
B2,
C1,
C2 and D2 stand in five waves;
a "must not touch" list is a promise and not part of the check;
and a path named only in prose is not seen.

## Which commit of `main` the plan was read at

`1a9604afbb`,
whose `package/git-policy/cli` tree is the survey's own object,
and every line was checked again at `origin/main`'s `06267488ab` before the plan was finished.
The worktree's tip is that tip:
the branch holds no commit of this run,
because the brief says this round changes no file of the repository.

## What I did not verify, and why

- No round was built and no test was run,
  so no statement about a round's code is a statement about a build.
  Every one rests on reading `main` at this base,
  the branch at `7683cdd75f`,
  and the records.
- Whether the branch's tests pass at its tip:
  not run,
  as the brief says;
  each round writes its own.
- Whether A1 is small enough for one agent:
  it is the largest round here (four release files,
  five test files,
  six changed and two deleted) and the plan says where it would split if its brief's writer finds it too large.
- Whether an Alpine container builds a musl wrapper inside a rented machine's bounds:
  the branch's build took fifteen minutes and twenty-seven seconds;
  the plan names the proof and leaves its recipe to A1's report.
- Whether `test:service-manager` can be rewritten to prove the enhancement rather than the reload:
  its premise is provisioning and D2 owns the rewrite;
  D2's own run on a rented machine would settle it.
- The count of `main`'s commits under the service layer's six folders since 2026-11-29 wobbles while `main` takes
  commits:
  524 in one reading and 521 in another three minutes apart.
  The plan gives both and tells the reader to re-run the command rather than trust the digit.
- No probe ran in a throwaway repository:
  no point of this plan needed one.

## Seen on the way

- `main`'s `binary_service_no_manager_tests.rs:97` to `:100` prints the `loginctl enable-linger` remedy for a state
  issue 6815 showed it misnames;
  round A1 removes both the state and the remedy.
- `main`'s `service_server_socket_binding.rs:167` probes a stale socket with a plain blocking `connect`,
  which waits on a full queue;
  on `main` no client takes an address over,
  so the wait is not on a commit's path,
  and A1 makes it one.

## The two rules added today

Read in `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md` at `origin/main`,
section "Committing":
a branch that adds a workspace package or changes the dependencies a `package.json` names
regenerates `pnpm-lock.yaml` and commits it,
and no round changes any lint configuration.
Nothing in this round or in the plan's rounds adds a workspace package or changes a `package.json`,
and no round changes a lint configuration;
round D2 changes `Cargo.toml` and `Cargo.lock`,
which are not a `package.json` and the lock of a cargo build.

## State of the machine

No process,
`systemd-run` unit,
container or guest this run started is left running.
Every lint and `pandoc` run was a `--scope` with its own caps and ended with its command;
the containers list is empty;
no machine was started,
stopped or destroyed;
nothing was installed,
enabled,
masked,
loaded or removed;
no `sudo` and no request to the system's service manager was made;
nothing was probed in a throwaway repository.
The run was ended once by a provider's server error and resumed at 21:17 on 2026-11-30;
its worktree was clean when it resumed and its `keep/` folder was intact.

## The outputs

- `keep/plan.md`:
  the plan.
- `keep/report.md`:
  this report.
- `keep/check-file-lists.ts` and `keep/check-file-lists-output.txt`:
  the check that no two rounds of one wave name one file,
  and its whole output.
- `keep/check-quotes.ts`:
  the check of every quotation against its file,
  27 checked and none failed.
- `keep/check-listed-sentences.ts`:
  the check of every sentence the plan lists as replaced against its page,
  123 fragments checked and none failed.
- `keep/lint-of-plan-at-the-final-tip.jsonl` and `keep/lint-of-report-at-the-final-tip.jsonl`:
  what the repository's linter answered for each of the two files at the final tip,
  a scope of its own for each,
  exit 0 and no finding;
  each file was also rendered once with `pandoc --from=gfm --to=html5` and read.
- `keep/other-work-on-main-touching-these-folders.txt`:
  the commits of `origin/main` under the six folders since 2026-11-29,
  with the counts of the second reading.
