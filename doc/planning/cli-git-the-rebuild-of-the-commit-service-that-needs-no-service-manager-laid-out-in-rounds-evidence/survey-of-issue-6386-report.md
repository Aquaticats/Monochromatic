# Report: the survey of issue 6386's unmerged commit-service branch

Unapproved and non-final:
a read-only survey for issue 6386,
written by a Pi run on 2026-12-02.
The owner declares completion.
Nothing was built,
run from source,
or changed.
`main` is this worktree's copy at `c5a6301791`.
The table is `keep/table.md`;
this report says what the table holds and what it could not reach.

## The count of states by verdict

Twenty-four state rows,
filed from the 132 test names the branch adds against its merge base `778c430235`:

- `KEPT`:
  10 rows,
  52 names.
- `ROUND`:
  12 rows,
  70 names.
- `SENTENCE`:
  2 rows,
  10 names.

Each number is measured,
not counted by eye:
`node keep/state-rows.ts` prints `listed 132 assigned 132`,
`missing: none`,
and the per-row and per-verdict sums,
and the verdict counts are also read from the table's own headings
(`rg --count '^### S[0-9]+.*\| KEPT$' keep/table.md` answers 10,
`ROUND` 12,
`SENTENCE` 2,
`^### S[0-9]+` 24).

## Each `ROUND`, in one line

The row's letters name the section of `keep/table.md` that gives its code paths and controls.

- `S1` (a commit with no manager starts the service itself and writes no unit file):
  lost is the commit where no session bus exists or where the bus is another directory's;
  reached by any commit in a container,
  a cron job,
  a service's own child,
  or a throwaway `HOME`/`XDG_RUNTIME_DIR`;
  cheapest safe change is the branch's base (the wrapper starts its own detached server),
  with the control `a_first_commit_starts_the_service_itself_and_writes_no_unit_file`.
- `S2` (one service per worktree:
  the next command finds it,
  two starts leave one):
  lost and reached as `S1`;
  the same base,
  with `the_next_command_finds_the_service_the_first_one_started`.
- `S3` (the start's marker names its owner,
  and a killed owner's marker is taken over):
  lost is a duplicated start and a start stuck for ever behind a killed command's marker;
  reached by two commands that both find no service;
  the same base,
  with `one_taker_of_the_marker_wins`.
- `S4` (the server is a detached process with its own session and its own log):
  lost is the service's life beyond the terminal and the record of why a start failed;
  reached by the first commit of a worktree with no manager;
  the same base,
  with `the_started_process_leaves_the_commands_session_and_writes_to_its_file`.
- `S6` (the service keeps its own bounded log,
  and the journal beside it):
  lost is the record of a service that did not come up where no manager captures standard error;
  reached by the same starts as `S1`;
  the same base,
  with `a_file_past_its_cap_is_emptied_and_one_under_it_is_kept`.
- `S9` (the pid note names the process,
  and only that process is ended):
  lost is nothing of the person's,
  and the change keeps a reused process number from being signalled;
  reached by a frozen service a commit must replace,
  or `service stop` on a wedged one;
  the same base,
  with `a_service_this_command_did_not_start_is_left_alone`.
- `S10` (`service stop` asks this worktree's service to leave and ends a wedged one):
  lost is nothing but the only way to end a wedged service on a machine with no manager;
  reached by a person following the failure text,
  which on `main` names `systemctl --user restart`;
  cheapest change is the subcommand and its four words,
  with `a_service_that_answers_is_asked_to_leave_and_the_command_says_so`.
- `S14` (a newer service is kept and serves,
  an older one is replaced):
  lost is the commit in the hours after an upgrade,
  where a client of the older release asks a healthy newer service to
  leave (the branch's page records an audit of `alpha.14` sending `retire` a hundred times in ten seconds and failing
  after ten seconds with the edit staged);
  cheapest change is the release comparison and one ask per service life,
  with `a_client_keeps_a_service_of_a_newer_release_and_asks_it_to_leave_not_once`.
- `S15` (a manager,
  where this session has one,
  is an enhancement only):
  lost is the commit where the manager is busy (a reload held it for 139,770 ms once,
  issue 6286);
  reached by every machine that has a manager;
  cheapest change is a 2 s probe and a plain fallback,
  with `with_a_manager_that_does_not_answer_in_time_the_base_starts_the_service`.
- `S16` (the route is the runtime directory,
  the worktree and the program;
  no bus takes part):
  lost is the commit with no `XDG_RUNTIME_DIR` or with a bus of another directory;
  reached by a container,
  a cron job,
  a service's own child,
  or issue 6293's throwaway session;
  cheapest change is the `~/.run` fallback and the bus-free route,
  with `a_command_with_no_runtime_directory_gets_one_under_its_home`.
- `S17` (`service status` names another account's address and a queue that is no answer):
  lost is a person's time:
  the report says "does not answer here" where another account's program holds the name;
  reached only by an abstract-named address,
  which has no mode bits;
  cheapest change is the `Reached::OtherAccount` arm in `asking` and one line of the report,
  with `the_status_of_an_address_another_account_holds_says_so`.
- `S18` (a commit whose service is frozen before its greeting still lands):
  lost is the commit,
  which `main` fails after `START_WAIT` with "this commit was not made";
  reached by a service stopped at an instruction (a debugger,
  a starved acceptor,
  a kernel stall),
  or a manager too busy to restart the unit;
  cheapest change is to end that process through its note and start this release's server,
  with `a_commit_whose_service_stopped_is_served_by_a_fresh_one`.

## Each branch, in one line

- `origin/refactor/git-policy-cli-commit-service-is-started-by-the-wrapper-itself-and-needs-no-service-manager`
  (tip `7683cdd75f`,
  116 commits ahead of `main`,
  180 files against merge base `778c430235`):
  it alone holds the whole no-manager base,
  the claim file,
  the pid note,
  the beat,
  the `~/.run` fallback,
  `service stop`,
  the release order,
  the manager enhancement,
  and the design page `doc/planning/cli-git-commit-service-without-a-service-manager.md`;
  it does **not** merge cleanly today:
  `git merge-tree --write-tree origin/main origin/<branch>` exits 1 with 121 conflicted paths,
  all under `package/git-policy/cli`.
- The four review checkpoints and the tip copy,
  all local refs under `refs/heads/test/` and none on `origin`,
  are ancestors of the tip and hold nothing it does not
  (`53726ade2d` 30 commits ahead,
  132 files,
  89 conflicts;
  `76a08c9fac` 52,
  145 files,
  99;
  `55f236a0a8` 59,
  147 files,
  99;
  `77f5d525e3` 64,
  150 files,
  102;
  `b896c60d97` 71,
  153 files,
  104),
  so each merges no better than the tip.

`main` moved 14,652 commits since the merge base,
1,699 of them under the branch's 180 paths,
54,323 insertions and 17,019 deletions in 143 of those files,
and 1,417 commits under the 121 conflicted paths alone.

## The decisions that bear on it, one line each

- `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:21` to `:23`,
  `:89` to `:100`,
  `:134` to `:143`,
  `:169` to `:187`:
  "Remove systemd as a hard dependency.
  Bazel doesn't need it.",
  the base needs no manager,
  a manager is an enhancement that writes no unit file and asks no reload,
  and the manager question is withdrawn.
  The branch's base and enhancement rest on it whole;
  this is the decision `main` does not meet.
- `doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md:36` to `:39`:
  the private runtime directory is the boundary and the service runs inside it,
  in line with the 2026-11-12 decision.
  The branch's `bus_is_ours` gate and `~/.run` fallback are this decision;
  `main` has the gate and not the served commit.
- `doc/decision/cli-git-wrapper-owner-answers-2026-11-05-to-2026-11-14.md:63` to `:66`:
  "Where no address can reach a commit service" … "Stop with the reason (Recommended)".
  Both `main` and the branch keep it:
  the service is the only writer and a commit stops named.
- `doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md:263` to `:276`:
  "The owner's answer of 2026-12-02:
  the hold is over",
  which is what allows this work to be picked up.
- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6850`:
  "Commits should never fail.",
  whose named exceptions do not cover a frozen service (row `S18`).
- Departing from `main`'s own planning page,
  `doc/planning/cli-git-resident-service.md:325` to `:326`
  ("The service is never started by the wrapper."
  / "The operating system starts it on demand through socket activation,")
  and `:935` to `:947` (the "turn on user services" sentence for a Linux without a user systemd):
  no decision on `main` has been rewritten to record that the 2026-11-12 answer replaces this page.

## What the table says for each of the three ways forward

- **Merged as it stands once brought up to `main`.**
  It is the only place the twelve `ROUND` states exist,
  each with a committed control;
  but the merge is 121 conflicted paths in a service layer `main` rewrote
  (1,699 commits,
  54,323 insertions under the branch's paths),
  and `main` already holds seven of the branch's states under other names,
  so a straight merge carries duplicate modules beside `main`'s.
- **Its states rebuilt on `main` by a fix round from the table.**
  Nine rows need nothing and `main` already holds most of the facts the base needs
  (`bind_path`'s refusal rule,
  `Reached::OtherAccount`,
  the `plain_file` reading,
  the sweep,
  the status);
  but the twelve `ROUND` rows reduce to four changes of which the first is not bounded:
  the base's own start is a second way to start a service beside `main`'s,
  or the removal of `main`'s provisioning,
  both unit templates and the D-Bus client
  (the branch's own 32 deleted files).
- **Left where it is.**
  Nothing on `main` breaks,
  its manager path works on this machine and its refusal is documented and controlled;
  but the recorded decision stays unmet,
  issue 6293 stays open,
  and the merge cost grows with every commit `main` takes under the package.

The choice is not the survey's and no recommendation is given.

## Verdicts I could not reach by reading, and what would settle each

- Whether the branch's tests pass at the tip:
  nothing was built or run.
  One run of the package's `check`,
  `clippy` and tests on a rented machine at the branch tip would settle it.
- Whether the 121 conflicts resolve without losing a behaviour:
  one real merge and its full suite would settle it;
  `merge-tree` says only that the paths conflict.
- Whether a real run of `main` has met `S13` (a frozen service) or `S17` (a foreign holder):
  no record names either;
  one run of `main` with a service stopped at an instruction,
  and one with another account's program holding an abstract name,
  would settle them.
- How much the branch's claim file and its `service stop` cost on a real start:
  the branch's page measures only the commit path;
  a timing of a start with and without the claim would settle it.
- Whether the branch's `service_that_wakes_after_the_commit_lands` control is green where a service wakes inside
  `START_WAIT`:
  read,
  not run;
  the same rented-machine run would settle it.

## Seen on the way

- `main`'s `binary_service_no_manager_tests.rs:97` to `:100` still prints the `LINGER_COMMAND` remedy for a state issue
  6815 showed the sentence to misname;
  6815 is closed and that test still asserts the remedy.
- `main`'s `bind_path` (`service_server_socket_binding.rs:156`) probes a stale socket with a plain blocking `connect`,
  which waits on a full queue;
  the branch's review found that shape and bounded it.
  On `main` no client takes an address over,
  so the wait is not on a commit's path.
- The branch's six review refs are unpushed,
  so the review's written answers exist only in this checkout's Git store
  and in two issue comments.

## What I chose that the brief did not decide

- The brief's step order is used (1 asks,
  2 branches,
  3 states,
  4 uncovered states,
  5 decisions,
  6 reading);
  the exemplar table it points at orders steps 2 and 3 the other way round.
- One branch is treated as the subject because the six are one line of ancestors,
  and the four review checkpoints are reported in one compact list rather than one section each.
- `S13` and `S21` are `SENTENCE` rather than `ROUND`:
  neither loses bytes,
  and the only runs that met them are the branch's own reviews,
  not runs of `main`.
- A row's verdict where `main` covers the *state* by the manager and the branch by its own records is `KEPT`
  (`S5`,
  `S11`,
  `S12`,
  `S24`),
  with the mechanism difference said in the row.
- The round's generic "commit each step and push" was not applied:
  the brief's own "What you do not do" says this round changes no file of the repository and commits nothing,
  and the two outputs live in `keep/`.
  The branch therefore holds no commit of this run;
  before ending,
  `origin/main` (`c5a6301791`) was merged in with `git merge --ff-only`,
  and every measurement and check was re-run against it.
- One linter output was written to `/tmp/lintout`,
  which the rules keep out of scratch;
  it was deleted at once and held one linter finding and no credential.

## What I did not read, and why

- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`:
  its table of contents only,
  as the brief says,
  because nothing was built or edited.
- The branch's `SPEC.md`,
  `README.md` and `Cargo.toml`/`Cargo.lock` diffs:
  they are text this survey's rows do not rest on,
  and the lock's diff would need a build to interpret.
- `main`'s 1,699 commits under the branch's paths:
  only their count and net diffstat,
  not their messages,
  except the commit that last touched each file a row cites.
- No issue was read beyond 6386,
  6293,
  6437 and 6815,
  which the rows cite.
- Nothing was probed in a throwaway repository:
  no point needed one,
  so none was made.

## State of the machine

No process,
`systemd-run` unit,
container or guest this run started is left running:
every lint scope it started is inactive
(four of them,
each a `--scope` of `monochromatic-lint` that ended with its command,
and `systemctl --user --no-ask-password is-active` answered `inactive` for each),
and every other process that names this run is the driver that started it,
which ends with the run.
Nothing was installed,
enabled,
masked,
loaded or removed;
no `sudo` and no service-manager request was made;
no machine was started or stopped.
The only commands run were `git`,
`gh`,
`rg`,
`sed`,
`awk`,
`grep`,
`node`,
`python3`,
`pandoc`,
the repository's linter,
and the usual file and text utilities (`cp`,
`mv`,
`rm`,
`diff`,
`jq`,
`sort`,
`wc`),
inside this worktree or the run's scratch folder.

## The outputs

- `keep/table.md`:
  the table (the count of states,
  then steps 1 to 6,
  then what could not be reached and what was seen).
- `keep/report.md`:
  this report.
- The measurements a reader needs:
  `keep/main-movement-under-branch-paths-after-the-last-merge-of-main.txt`,
  `keep/branch-diffstat-vs-merge-base.txt`,
  `keep/branch-files-vs-merge-base.txt`,
  `keep/merge-tree-main-vs-work-branch-after-the-last-merge-of-main.txt`,
  `keep/conflicted-paths-after-the-last-merge-of-main.txt`,
  `keep/added-test-names-by-file.txt`,
  `keep/missing-test-names.txt`,
  and the design page the branch adds,
  `keep/branch-planning-doc.md`.
- The checks a reader can re-run:
  `keep/testnames.ts` (the branch's added test names),
  `keep/state-rows.ts` (the names by state row and verdict),
  `keep/check-quotes.ts` with `keep/quotes.tsv` (every quotation against its file and line;
  92 checked,
  0 failed).
