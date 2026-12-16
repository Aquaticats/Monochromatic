VERDICT:
NOT READY

# Gate read of the page "Which process carries the rest of a two-force removal"

A second pass by a Claude model,
not an independent review.

Page read:
`doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal.md`,
all 1,951 lines,
at the tree `faa9d91cd6` (main at the time of this read).
Written by Claude Sonnet 5.5 for the gate the owner asked for;
read only,
nothing was built,
run or changed.

How I checked the citations.
The page names its base as `3247ad8457`,
and `main` has moved 209 commits since,
so cited line numbers in the package sources only match at that commit.
I read every cited source file with `git show 3247ad8457:<path>` and every record under `doc/` at `main`.
Where I give `path:line` for a package file below,
it is the line at `3247ad8457` unless I say HEAD.

## What held

- The three quote blocks (page lines 348-374) match `the_detached_child.rs:62-64`,
  `:57-58` and `doc/planning/cli-git-no-self-invocation.md:36-41`.
- The seven `ClientMessage` variants and their lines (`service_protocol_messages_and_name_checks.rs:436,439,445,452,487,500,514`),
  `PROTOCOL_VERSION` 12,
  `Welcome` at `:588-597`,
  `IDLE_EXIT` at `service_server_batch_and_idle_limits.rs:88`,
  `OWN_WORKTREE_CHECK` at `:109`,
  the instance check at `service_server_connection_handling_whose_message_it_is.rs:48-62`,
  and the unit template's lack of `Type=`,
  `PAMName=` and `WorkingDirectory=` all hold.
- `take_claim_over` (`single_owner_claim.rs:388-435`) refuses in the three cases the page names.
- The owner's two quoted answers (`owner-answers-of-2026-11-29-...md:5998-6000` and `:6020`) are quoted exactly.
- The page keeps its own inference labels in most places;
  the corrections below are where it does not.

## Corrections

### C1. The one reason that puts B above D is a hazard nobody has seen, and the page says the controls show it

- Page line 1148 to 1150:
  "Its own controls show what a held allocator lock or a slow flush costs a child before it takes the claim over".
- Page line 1609 to 1610:
  "the crate's own controls show a held lock or a slow flush stopping such a child before it takes the claim over".
- Source,
  `worktree_clone_forced_removal/the_detached_child.rs:343-356`:
  "a held allocator lock or a slow flush cannot be produced on demand on this machine,
  so a control plants the wait that fault would cost";
  and `:370-372`:
  "a child forked from a multi-threaded process may wait on a lock a thread of the parent held:
  that is the fault this hold stands in for".
- So the controls plant a stand-in wait to test the parent's bound.
  They do not show a lock or a flush stopping a child.
  The fault has never been produced.
- Also unmeasured and not on the page's list:
  whether the removal command is multithreaded at the moment it would fork.
  The process builds its multi-thread runtime lazily (`foundation/the_build_of_the_process_runtime.rs:1-20`,
  "`lazy_runtime.rs` asks for one runtime in a process's life");
  the page does not say whether it exists before the hand-over.
- The crate already forks from this process and runs act code in the child:
  `worktree_clone_forced_removal/mount_namespace_child.rs:10-23` ("the act forks one single-threaded child per namespace"),
  and the owner chose a fork with no exec on 2026-11-28 (see C10).
- The page names an "allocator lock".
  The crate sets `mallopt(M_ARENA_MAX)` under glibc (`the_build_of_the_process_runtime.rs`,
  `cap_malloc_arenas`).
  I did not check whether glibc's own fork handling covers its allocator locks;
  that is my guess to verify,
  not a finding.
  The page should check it before describing this particular lock to the owner.
- Should say:
  the fork hazard is read from `fork(2)` and the child's module doc,
  the crate already carries it twice,
  no failure has been observed,
  the controls use a stand-in,
  and the thread count at the fork is unmeasured.
  Add it to "What nobody measured".
  B above D then cannot be a ranking reason;
  it is a stated cost of D.

### C2. The page never says what the owner's rule protects against, or whether B has that hazard

- Page lines 364 to 405 quote the rule and list the scan;
  no sentence says why the rule exists.
  Lines 869 to 884 ("What it gives up" for B) name only the rule itself,
  one allow-list row and a routing problem.
- The records say why:
  - `doc/planning/cli-git-no-self-invocation.md:497-508`:
    release 0.5.26,
    "the wrapper ran itself as the real Git and each copy did the same,
    a chain of wrapper processes ... It reached the 100 tasks its control group allowed",
    caused by a launcher file that led back to the wrapper.
  - `doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md` (Symptom):
    a test hung "for more than twelve minutes",
    two copies at different paths each picked the other as the real program;
    the owner's rule is quoted at the top of that record.
  - `doc/planning/cli-git-no-self-invocation.md:42-45`:
    "There are clean ways to have extensive explanatory error messages even with the ban."
    and "we don't have to use any shell!".
- B's exposure is not argued.
  To start its own executable without `current_exe`,
  B must find a path that names the wrapper,
  through launchers,
  links and copies of other releases:
  the identification problem behind both incidents.
  The design page the build plan rests on says so:
  `doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2670-2671`,
  "the removal gains a start shape it must refuse to repeat";
  and the build plan lists "a refusal to repeat itself" as
  part of round C3 (`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1049-1060`).
  The page's B lists neither the guard nor the path problem under "What is stored for good" or "What it gives up".
- Page line 877 to 880:
  "`clippy.toml`'s ban on `std::env::current_exe` can stay as it is because the file to start is
  already known from the launcher's resolution inputs,
  which is an identification use the scan allows in another file".
  The allow-list row says the opposite of starting from it:
  `source_guard/no_self_invocation_rules_tests.rs:130-134`,
  file `invocation/real_git.rs`,
  rule `own-executable`,
  why:
  "identification only:
  the path is excluded from the search for the real Git,
  and nothing is started from it".
  `clippy.toml:6` says "each remaining use is identification only".
  B turns an identification use into a start use,
  which is the first step the scan's `own-executable` reason names
  ("the first step of starting the wrapper again",
  `no_self_invocation_rules_tests.rs:17`).
- Should say:
  the rule's recorded purpose (an unbounded chain of self-started copies,
  observed twice and bounded only by a control group's task limit),
  what B needs so its start cannot repeat (a guard,
  a way to name the file),
  that neither is built or measured,
  and that B changes the use the allow-list row describes.

### C3. "One more exception" and "two exceptions" understate what B asks

- Page title of way B (line 756),
  line 873 to 874:
  "the text of 2026-11-03 is 'never' with one exception,
  and a second makes it two";
  question one,
  line 1743:
  "your rule's 'never' becomes two exceptions".
- The page itself says at line 402 that the 2026-11-24 exception "is a start-*name* exception and nothing more".
  In it ZED starts the wrapper by the zedlet's file name;
  the wrapper starts nothing
  (`doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md:40-50`;
  `doc/planning/cli-git-no-self-invocation.md:49-64`).
- No exception has ever allowed the wrapper to start its own executable;
  the service is started by the manager
  (`service_provision.rs:9-12`;
  `cli-git-no-self-invocation.md:139-157`,
  "the wrapper ... starts nothing").
- Should say:
  B would be the first exception to the rule's first clause (the wrapper starts its own executable),
  of a different kind from the one on record.
  "Two exceptions" invites the owner to read it as a small increment.

### C4. B is the option the owner passed over on 2026-12-01, the page recommends it again, and says it sets the owner's pointer aside

- Page line 1730 to 1731 ("B:
  one more exception to your rule (Recommended)") and lines 1658 to 1663 ("Two facts the ranking does not weigh,
  and the owner may:
  the commit service is the way the owner pointed at").
- Owner record `owner-answers-of-2026-11-29-...md:6007` and `:6015-6018`:
  the question's own ranking was "One more exception > A helper program > Fork,
  no exec";
  its option was "One more exception (Recommended)";
  "The owner chose none
  and wrote instead:
  Don't we already have the service?";
  `:6023-6025`:
  "nothing is decided about the start,
  and the rule
  that the wrapper never starts itself stands as it is."
  The owner has also answered "Never (Recommended)" for the wrapper's own program as `SSH_ASKPASS` and as `GIT_SSH_COMMAND`
  (`doc/decision/cli-git-typed-network-command-next-step-at-a-new-host-key.md:47-60`),
  and chose the narrowest form of the 2026-11-24 exception.
  The rule has been stated,
  narrowly excepted or kept on at least four occasions (2026-11-03;
  2026-11-24 as the narrow ZED exception;
  2026-11-24 as the two "Never" answers;
  2026-12-01 as the reply that took no option).
- The page's order differs from the question's own order only by moving D above C;
  its new reasons for B rest on C1 and C12.
- Should say:
  B is the option the owner took no step toward on 2026-12-01 with the same recommendation,
  the rule has been kept or narrowly excepted on several occasions,
  and what is new since is the service as an option,
  which the page's own ranking leaves unmeasured.
  The page's Revisions note (lines 1941 to 1943) is right that the owner did not decline the exception in so many words;
  it still has to say the same recommendation was put and not taken.

### C5. The one recorded failure of a manager-unit carrier on exactly this workload is missing

- Page:
  no occurrence of "linger" or "UserStopDelaySec" (checked with `rg`).
  Way A's "What happens when the carrier is not there" (lines 566 to 614) and way E's (1247 to 1259) do not mention it.
- The earlier design the page's own build plan rests on:
  `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:889-898`:
  "with lingering off,
  the account's manager stops after `UserStopDelaySec` (ten seconds by default,
  `man logind.conf`) once the last login session ends,
  which is exactly what this route does by ending that session.
  A manager that is there when the route starts and gone ten seconds later stops the transient unit mid-act".
  Its ranking,
  `:2081-2085`:
  "A over B because A finishes on any account that can fork,
  and B needs a manager and lingering,
  which a server account and a container do not have and a desktop does not have by default".
  The owner then chose "Detach first" (the fork),
  `owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1057-1075`.
- This is the same hazard for way A:
  the commit service is a unit of the user manager.
  I did not re-read `logind.conf(5)`;
  the design page states it as read.
- Should say:
  for A and E,
  a removal that ends the shell of the last login session on an account without lingering has its manager,
  and the carrier with it,
  stopped about ten seconds later;
  B,
  C and D do not depend on the manager's lifetime.
  Add whether lingering is on at the owner's machines to what nobody measured (it is one `loginctl` read away).

### C6. "Nothing outside the removal decides its stop" is contradicted by a recorded failure and by the page's own list

- Page line 1634 to 1637:
  "C answers all three with a plain fork and an exec:
  its carrier is the command's own child,
  it is the requester the rule expects,
  and nothing outside the removal decides its stop."
- Page line 1701 to 1703 (What nobody measured):
  "Whether a forked carrier is killed when the command's own unit or scope ends.
  A transient scope ends with its last member,
  and no arm read what a manager does with a member that outlives the command."
- Evidence:
  `doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md` (Root cause):
  everything a session starts is "all accounted to one cgroup,
  because a shell's children inherit its cgroup and nothing moved them out",
  and `systemd-oomd` "killed some process(es) in this unit".
  The project instructions (`CLAUDE.md:105`,
  "every session's Bash commands share one `claude-code-bash` cgroup") record the
  same for every Bash command of an agent.
  `the_detached_child.rs:14-49` makes the child leave the session and the directory;
  it does not leave the cgroup.
- This is a recorded case where a forked carrier dies with the command's scope,
  on the agent half of the page's stated workload (line 1584 to 1594).
  The service and a transient unit have a cgroup of their own and are not in that kill.
  The page weighs A's lifetime hazards and omits the equal-class hazard of B,
  C and D.
- Should say:
  B,
  C and D carriers share the command's cgroup,
  a recorded kill reaches that cgroup,
  and the state a kill leaves is the recoverable one the page describes at lines 418 to 424;
  A and E avoid this particular kill and take on C5.

### C7. The "no hard dependency" decision is used as a live ranking reason, though the thing the owner pointed at already breaks it

- Page lines 579 to 580:
  "A removal would inherit exactly that,
  which is what the owner's 'no hard dependency' forbids
  as the base.";
  638 to 641;
  743 to 747;
  1628 to 1629 (C above A);
  question one,
  option A,
  lines 1801 to 1802:
  "an account with no service manager has no carrier at all,
  which your 'no hard dependency' answer makes the base that must work".
- Source:
  `package/git-policy/cli/SPEC.md:21876` ("where Linux without user services names `loginctl enable-linger` and
  the requirement of a systemd user manager") and `:21907-21909` ("There is no other writer to fall back on:
  the service is the only writer,
  so a commit with no way to reach it changes nothing and stops");
  README `:10581` ("the wrapper never starts it").
  So today every commit on Linux already needs a user manager.
  The 2026-11-12 record's design (the wrapper starts the service itself,
  `...needs-no-service-manager-owner-answers-2026-11-12.md:94-97`) is not what shipped.
- The page itself calls one clause of that record "overtaken by the built service" (lines 181 to 185) and keeps the first
  sentence live without saying the built service also overtakes it.
- The ZFS route is built on system units too:
  `checkout_boot_units/boot_unit_names.rs:34-47`
  (`/etc/systemd/system`,
  `reconcile-git-worktree-clone-mounts.service`,
  `zfs-mount.service`).
  The page does not say whether a two-force removal runs anywhere that has no manager.
- Option A's sentence in question one adds a fact its source lacks (rule QNF):
  the owner's answer is about the commit service,
  and the page applies it to a removal.
- Should say:
  the shipped service already requires a user manager;
  whether the 2026-11-12 base still holds for the service is an open fact the owner can settle,
  not a settled ground for ranking A and E lower;
  whether any ZFS-route machine lacks a manager is unmeasured.

### C8. Question one bundles decisions and offers complements as alternatives

- Page lines 639 to 641:
  "so a second carrier must exist beside it,
  which makes two ways of carrying the same rest";
  page lines 1709 to 1711 treat only question two as the separable one.
- The owner's own sentence is progressive:
  "the base is the wrapper whole with no manager;
  where a manager is present the wrapper may use it to do better,
  never as a condition" (`...needs-no-service-manager-owner-answers-2026-11-12.md:137-147`,
  quoted by the page at lines 168 to 175).
  The earlier design's manager route also "falls to the detach or the plan" where the manager is missing
  (`two-forces-holders-own-ancestors-...-design.md:898`).
- "A where the service answers,
  else D" is exactly "both,
  in this order",
  and question one's single-choice list of six makes it unreachable (rule QSP).
  Question one also bundles three separable decisions into its options:
  may the wrapper start its own executable (B),
  may a second program ship (C),
  may a removal use the manager (A,
  E).
- Should say:
  split into the base carrier (works with no manager) and the enhancement (the service,
  where it answers);
  see "Replacement questions".

### C9. Way A's spared-unit mechanism is described the wrong way round against the source

- Page lines 523 to 535:
  "A service that carries the rest is the requester of its own order,
  and the rule spares the requester's own unit ... That makes the spared half the service's own unit,
  which is the service and every Git it starts,
  a push among them.
  The unit that asked,
  which is the command's own,
  then sits outside the spared half,
  so the service ends those tasks by a count.";
  line 624;
  question one option A,
  lines 1798 to 1800.
- Source,
  `the_never_end_set.rs:21-29`:
  the requester-unit half is the half "which the command does not end in place and hands to the child it detaches,
  and that child ends where a read shows the task holds the clone";
  `the_acts_shapes_and_endings.rs:78-82`:
  "the one half that is a route is the requester's own unit read by the child the command detached";
  `:107-116`:
  a spared holder refuses unless `detached && half == SparedBy::RequesterUnit`.
- So "spared" holds for the command only.
  A detached carrier ends the tasks of its own unit that hold the clone.
  For a service that means its own Git children (the page says a service holds the clone only through them,
  lines 223 to 226),
  which includes a landing or push Git:
  the service would signal its own branch write.
  The page cites the owner's "Never cut a branch write" at lines 612 to 614 (`service_busy.rs:12`) and does not meet it
  here.
- Should say:
  with the code as written,
  a service that carries a removal as a detached requester ends the tasks of its own unit that hold the clone,
  which includes a Git it started;
  keeping them spared needs a rule no record decides.
  The unit that asked is then not the problem;
  the service's own children are.

### C10. D's strongest recorded fact is missing, and "the only way" is false

- Page line 1660 to 1661:
  "the commit service is the way the owner pointed at,
  and it is the only way that needs nothing new installed and no exception to the rule."
- Page lines 1177 to 1192 say D "allows it" and "No decision is missing",
  and lines 1424 to 1431 say F allows it "trivially".
  So A is not the only way,
  and the page contradicts itself.
- D's section never cites the owner's answer that chose its mechanism:
  `owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1057-1075`,
  "Detach first (Recommended)":
  "after writing the destruction plan the wrapper forks;
  the child starts its own session,
  changes to a directory outside the clone,
  ignores SIGHUP,
  records itself as the requester and makes the act;
  the parent exits."
  The design adds "No manager,
  no lingering and no second holder of the authority"
  (`two-forces-holders-own-ancestors-...-design.md:113-114`) and measured the survival
  (`...unmount-before-the-plan-design.md:1566-1589`:
  "The child that ignored `SIGHUP` wrote its file and survived").
- The same design page adopted the start-again shape unasked ("adopted rather than asked",
  lines 2663 to 2683 of the design),
  so the owner has made one informed choice about this mechanism (fork),
  and the 2026-12-01 option text that says
  "starts the wrapper again" was taken before the owner was told it breaks the rule (`owner-answers-...md:6001`).
- Should say:
  D reuses a mechanism the owner chose on 2026-11-28 and no round measured failing;
  its advantage is more than "no decision is missing" (line 1189).

### C11. E "needs B's exception" is asserted as fact and left open in the same page

- Page line 1273:
  "which makes this way need way B's exception as well";
  line 1644 to 1646:
  "E needs the hidden word,
  which is way B's rule exception";
  question one option E,
  lines 1820 to 1822:
  "plus what B gives up about the word".
- Page lines 1316 to 1320:
  "whether a word written into a unit text counts is a question no record answers.
  This page does not claim it does or does not."
- The rule's own record classifies the nearest case:
  `cli-git-no-self-invocation.md:139-157`,
  the commit service's generated unit names the wrapper's own path and its mode words,
  "This is identification:
  the wrapper writes the path into a file the user's service manager reads,
  and starts nothing;
  the manager starts the service.
  The mode is chosen by those arguments ... Veto-open."
  E has that shape.
  The `management-word` row (`no_self_invocation_rules_tests.rs:79-88`) matches `.arg("monochromatic-git-policy-cli"` in
  Rust source,
  which a unit text does not contain;
  a bus call building an `ExecStart` vector in Rust might.
- E's "no pipe" reason (lines 1646 to 1648):
  the claim file itself records the taker and the moment
  (`single_owner_claim_liveness.rs:130-145`,
  page lines 275 to 277),
  so the command can read it;
  the page lists the same fact as unmeasured (line 1694).
- Should say:
  E's rule status is open,
  not "B's exception";
  remove it as a reason for A above E.

### C12. B's start is claimed to be of "this release by construction" and unable to fail as C can

- Page lines 843 to 846:
  "the word is the wrapper's own,
  so the child is this release by construction,
  and no retirement path is needed."
- Page lines 995 to 996 (C):
  "the exec fails and the command must answer a refusal where way B cannot fail this way";
  lines 1620 to 1622:
  "refuses a removal that D and B always carry".
- B's path comes from the identification value (page line 877),
  and the program link that names the install can be moved by any wrapper:
  README at `3247ad8457` `:10721-10732`,
  "Any wrapper program may move that link".
  An upgrade between the command's start and the exec,
  or a pruned release folder,
  makes the path name another release or nothing.
  The page's own text for A at lines 581 to 588 handles the same skew with a retirement path;
  it says B has none and needs none.
- Should say:
  B's exec can meet a missing file or another release,
  as C's can;
  whether the start uses a path or a held descriptor is undecided and decides this.
  "D and B always carry" holds for D only.

### C13. "For an agent F is no way at all" is stated and the repository's own sentences name a route

- Page lines 1398 to 1400,
  1656,
  option F lines 1840:
  "the shell an agent's command is typed in is a task of its own unit,
  and the agent cannot close it and continue in the same run".
- `worktree_clone_forced_removal/the_childs_act.rs:368` (at `3247ad8457`):
  "or run the removal from a unit or scope of its own (`systemd-run --user --scope`)";
  `the_refusal_sentences.rs:441`:
  "run it under `systemd-run --user --scope` from the shell that wants it,
  which names the removal's own scope,
  or run it from inside the unit whose tasks the removal must spare";
  `two-forces-holders-own-ancestors-...-design.md:609`.
  Whether such a route reaches the command's ancestors is not shown either way;
  a scope run is still a child of the shell,
  a `systemd-run --user` service run is not.
- Should say:
  unmeasured whether an agent can finish a removal through a unit of its own;
  the shipped sentences say a person can try.
  The E-above-F reason (lines 1649 to 1656) rests on E's delivery,
  which items 4,
  5,
  8 and 9 of the page's own list leave unmeasured.

### C14. Way A1's journal claim cites a passage that says the opposite for a service that stops itself

- Page lines 441 to 449:
  "within sixty seconds the service stops its own socket and ends ...,
  and the journal of an
  instance whose units were stopped goes with them [read `service/service_units_of_removed_worktrees.rs:28-52`].
  So the record of how the removal came out dies with the instance that wrote it";
  lines 632 to 634 and question two lines 1857 to 1863
  ("that instance's journal is removed when its units are stopped").
- Source,
  `service_units_of_removed_worktrees.rs:47-52`:
  "A service that stops its own socket never removes its own journal,
  because it is still one of that journal's writers ... It keeps the note and the socket file instead,
  so the sweep that asks the manager whether its service is gone removes the journal once that is over."
- Should say:
  the journal is removed later,
  by the sweep,
  once the manager reports the service gone;
  the answer still needs a home that does not depend on it,
  but not because the service removes it within a minute.

### C15. The reader and answer-file accounting is one-sided

- Page lines 562 to 564 (A):
  "A removal handed on before any plan has nothing that reads its answer today,
  so this way must add a reader as well as a writer";
  line 558 to 559,
  "A1 makes it the hard one";
  B lines 831 to 833:
  "No new home
  and no new reader";
  D lines 1133 to 1136:
  "Nothing new".
- The build plan's round C7 builds "a reader that tells a person how a removal handed on before its plan came out"
  for every hand-over (`...laid-out-in-rounds.md:1403-1451`),
  including a record "from a small record the command writes
  before it hands on,
  keyed by the slot's name" (`:1411-1413`).
  That reader is new for B,
  C,
  D and E as well.
- The service runs as the same account and its unit has no filesystem sandboxing (`monochromatic-git-policy-cli@.service`
  has no `ProtectHome=` or `ReadWritePaths=`;
  read in full at `3247ad8457`),
  so it can file the same two files the child files.
  The answer's home is not harder for A1 than for the others,
  and "adds a reader" is a cost every carrier meets in C7.
- Should say:
  the reader is round C7's for all ways;
  A's only extra is that the answer must be filed by a process other than the one the person's command started,
  which the page does not show to be hard.

### C16. A claim about upgrades has the direction reversed

- Page lines 642 to 645:
  "A service whose protocol this build does not read cannot be asked,
  so a person who upgrades between two commands meets a refusal where the other ways meet nothing."
- Source,
  `service_client_reach_service.rs:164-166`:
  `version > PROTOCOL_VERSION` gives `NoCommonVersion`;
  an older service is asked to retire (`:104-127`).
  After an upgrade the new wrapper meets the older service and retires it;
  the refusal is for an older wrapper meeting a newer service (a downgrade,
  or two checkouts at two releases).
  The page's own Revisions note (lines 1928 to 1930) says this.
- Should say:
  the refusal belongs to an older wrapper meeting a newer service.

### C17. Pair reasons use effort, incumbency or an undecided design, which rule RBE says to state as costs

- C above A,
  lines 1630 to 1633:
  "whose life ends after three idle hours,
  and which would have to answer the spared-unit rule from a requester identity that is not the command's,
  a mechanism this page states and no record decides."
  A removal in progress is not idle (a message is a client,
  `IDLE_EXIT` counts from the last client),
  and "no record decides" is an undecided design,
  not delivery.
- A above E,
  lines 1641 to 1643:
  "its carrier is already provisioned by the first commit and speaks a protocol with a version and a retirement path":
  incumbency;
  the page says at 450 to 456 that the instance may not exist.
- D above C,
  line 1617 to 1618:
  "D needs nothing installed that is not installed today":
  incumbency.
- B above D is the only pair the page labels "D wins on cost,
  which is not what ranks it" (line 1611),
  correctly;
  the same discipline is missing in the three pairs above.
- Should say:
  move these to the cost lists,
  and rank on what each delivers:
  finishes the removal,
  ends what it must,
  no new failure,
  with and without a manager.

### C18. The twelve unmeasured items are not tied to the pairs, and the list misses facts the ranking uses

- Page lines 1665 to 1705.
  The page does not say which pair rests on which item;
  see "The ranking with unmeasured reasons set aside".
- Not on the list and used as a reason:
  the fork hazard's applicability (C1),
  whether a forked carrier is killed with the command's cgroup by a kill that is on record (C6),
  whether lingering is on (C5),
  and how often the shell the command was typed in is a holder at all.
- Item 4 (line 1682) says no arm read a unit's mount namespace;
  the design measured that a `PrivateMounts=yes` transient
  unit "had no mount namespace of its own" on a guest (`two-forces-holders-own-ancestors-...-design.md:1426-1429`).
  The page should cite it as measured on a guest and unmeasured on this machine.
- Item 12 (line 1704) says no arm exists for the post-plan child taking the claim from a carrier;
  lines 1546 to 1549 say
  "That is one change to the claim's hand-over" as fact.

### C19. The examples do not show the case that needs a carrier

- Page lines 699 to 706 and 714 to 716:
  the removal is typed in "terminal three",
  outside the clone;
  "finds that terminal one's shell and the build job are in its own unit and its own control group".
- In that example no ancestor of the command holds the clone,
  and whether the other shells share its unit is an assumed premise (each terminal is often its own scope).
  The central case the page opens with (lines 24 to 33:
  the shell the command was typed in,
  or an ancestor of it,
  holds the clone) is never shown;
  rule ODM asks for an example that demonstrates the concept compared.
- Should say:
  an example in which the typed-in shell's current directory is in the clone,
  so ending it ends the command,
  and say that terminals sharing a unit is a premise.

### C20. The two questions cannot be answered without the page

- Page lines 1719 to 1725:
  "Six ways are laid out and ranked in the page this comes from.
  Which holds for this one start?";
  the options use "the slot's claim" (1736),
  "the holders the command may not" (1737),
  "the rule that spares the unit that asked would have to be answered from the service's own identity,
  which puts that unit outside the spared half and needs an ancestry the command holds" (1798 to 1800),
  "hand-over" (1741),
  none defined.
  A reader does not learn why a command may not end some holders (it would end itself).
- B says "with no manager and no new program" (line 1738);
  the owner's own words for B are "starts the wrapper again as a new program" (`owner-answers-...md:6000`).
  It means no second installed program.
- The question text carries no adjacent-pair reasons (rule OPA,
  OPT):
  it points to a page the owner has not read.
  Question two marks the first option "(Recommended)" with no ranking sentence and no reason for the pair (the page's
  line 469 to 471 explains why it weighs A1,
  not why A1 outranks A2).
- Should say:
  see "Replacement questions".

### C21. A cited passage does not say what the page says it does

- Page lines 298 to 301:
  "A commit in the same worktree can land while a removal holds the claim,
  because the two take different files [read `lock/single_owner_claim.rs:1-30` for the claim,
  and `landing/service_land_attempt_index_lock.rs:1-20` for the index lock]."
- `service_land_attempt_index_lock.rs:1-20` is the doc of one landing attempt's index lock;
  neither passage states that a commit can land while a removal holds the claim.
- Should say:
  inferred from two different file names;
  no arm landed a commit during a removal.

### C22. Pointers by position (rule WR5)

- Line 467 and 619 "in 'What the service keeps open' above";
  570 "the provisioning four bullets back";
  1895 "the records named above";
  1437 "Below is each one";
  "Every way below" at 61,
  287,
  296,
  314, 346.
  Also "the four source lines" (467) against "those five reads" (224) and "the five source lines" (619) for one list.
- Should say:
  name the heading or the file and line.

### C23. Evidence the page cites lives in scratch that expires

- Lines 206,
  235,
  664,
  771,
  1222,
  1913:
  "kept in this run's `keep/` folder",
  including `issue-6805-comments-2026-12-01.txt`.
  No such folder is in the repository;
  scratch expires a day after its last change.
  A reader cannot check the manual passages or the issue comments after that.
- Should say:
  quote the sentence relied on in the page (the page does for `systemd.exec(5)` and `Type=simple`),
  or move the files to an evidence folder beside the page.
  I did not read the issue 6805 comments;
  `gh issue view 6805 --json state` answers OPEN at the time of this read.

### C24. Line numbers are at a base that has moved

- The page's base is `3247ad8457`;
  the status line says so,
  but its citations carry no commit,
  and `main` is 209 commits past it.
  For example README `:10572-10579` is at HEAD `:10600-10611`;
  `the_never_end_set.rs`,
  `the_acts_shapes_and_endings.rs` and `the_act_the_removal_asks_for.rs` all changed since.
- Page line 324 cites `the_never_end_set.rs:153-176 and :153-170`,
  two ranges that overlap.
- Should say:
  every `path:line` is at `3247ad8457`,
  or cite a symbol.

## How each way fares on the four things asked

- A:
  how it works is stated;
  what it stores omits the lingering and cgroup facts (C5,
  C6) and mis-states the journal (C14);
  gives-up omits the service's own Git children as endable (C9);
  the example is fine in shape (service present) but rests on C19's premise.
- B:
  how it works is stated except how the file to start is named (C2,
  C12);
  stores omits the repeat-guard and the allow-list row's changed meaning (C2);
  gives-up omits the chain hazard,
  the exec failure modes and the first-of-its-kind framing (C2,
  C3,
  C12).
- C:
  how it works and what it stores are adequate;
  how the helper's path is found is not.
  Page lines 955 to 958 say the launcher record is "one answer to 'where is my file'",
  cited to README `:10740-10750`
  (at `3247ad8457`,
  `:10744-10748`) and the list of parts in `service_provision.rs`.
  Those lines say the record names "the install" so the wrapper can say whether a program is not the install,
  and that a checkout whose launcher folder no install filled,
  a bare repository and a Git directory elsewhere "say nothing,
  because a program that cannot tell what the install is cannot say it is not it".
  So the record is absent in some checkouts and names the installed wrapper,
  not a neighbour file.
  The page should mark the helper's path as undecided.
- D:
  how it works and stores are right;
  gives-up is right but unmeasured (C1);
  it omits the owner's decision (C10).
- E:
  how it works is stated;
  how the command learns the claim was taken is weaker than the page says (C11);
  stores and gives-up omit lingering (C5);
  and if E writes a unit text (line 1271 leaves open whether it does),
  the manager reload
  stall recorded at `service_provision.rs:47-52` ("on 2026-11-12 one of those stalls ended a desktop session") applies.
- F:
  fine,
  except "no way at all for an agent" (C13).

## Alternatives the page left out (rule YKZ)

- D with the hazard removed,
  not avoided.
  The crate builds its multi-thread runtime once and lazily (`the_build_of_the_process_runtime.rs:1-20`).
  If the hand-over fork happens before any runtime exists,
  the child is a copy of a one-thread process and `fork(2)`'s restriction does not apply.
  Whether the removal command reaches the hand-over before its first runtime is a one-run measurement.
  This also answers the only reason the page gives for B above D.
- The root handler as carrier.
  The page dismisses it at lines 1465 to 1468 ("a root process cannot take the account's claim file without writing it as
  root").
  The earlier design ranked "the root mode,
  and a request that outlives your command" last,
  for a different reason:
  it breaks the owner's accepted rule that "the handler ends processes only while the very command that asked is still
  running" (`two-forces-holders-own-ancestors-...-design.md:810-816`,
  `:2087-2090`;
  `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
  "How long a forced request's authority lasts").
  The page should cite that rule as the reason,
  which is a recorded owner decision,
  not an inference about file ownership.
- The toolchain launcher as the "helper".
  A launcher program already sits beside the wrapper and starts it from a record (`cli-git-no-self-invocation.md:497-512`).
  Using it would satisfy the scan's text and recreate the 0.5.26 shape (a launcher leading back to the wrapper).
  It is worth listing so it is rejected on the record.
- The command surviving in place (ignore `SIGHUP`,
  no fork).
  The guest arm measured that a process that ignored `SIGHUP` survived its session leader's death
  (`...unmount-before-the-plan-design.md:1575-1580`).
  The order refuses it because the command may not end its own session leader or ancestors,
  which is a rule and not a physical limit;
  listing it makes the dismissal visible.
- "A where the service answers,
  else D" (C8),
  which the owner's own sentence prescribes.

## The ranking with unmeasured reasons set aside

The page's ranking:
B > D > C > A > E > F.

Pair by pair,
with the grade of each reason.

- B above D.
  The reason is the fork hazard.
  Grade:
  read from `fork(2)` and the module doc;
  never observed;
  the controls use a stand-in (C1);
  the thread count at the fork is unmeasured.
  It rests on none of the twelve listed items,
  and it is a thirteenth unmeasured fact.
  Everything else B and D share (items 5,
  10,
  11,
  12).
  Set aside,
  B and D deliver the same;
  D needs no change to a stated rule and reuses a mechanism the owner chose (C10),
  so D is above B.
- D above C.
  The reason is C's new refusal if the helper is missing or of another release.
  Grade:
  inferred from the one-executable decision (read:
  `service_main.rs:5-7`,
  "Bazel doesn't need to distribute as 2 bins.")
  and from install behaviour no arm ran.
  B has the same exec failure (C12).
  Set aside,
  D above C holds on one read fact,
  that C asks the owner to lift a decision and D does not.
- C above A.
  Reasons:
  no manager needed (read,
  SPEC;
  but the shipped service needs one,
  C7);
  A's carrier stop is decided by the manager and by three idle hours (read from the unit template,
  but the same class of hazard for C is on the unmeasured list,
  item 11,
  and is recorded,
  C6;
  "three idle hours" does not apply to a removal in progress,
  C17);
  A's identity mechanism
  (inferred,
  and C9 shows it is described wrongly).
  A's own delivery rests on items 1,
  2,
  3,
  5,
  6 and 7,
  six of the twelve,
  all about A alone.
  Set aside,
  nothing measured favours A,
  and nothing measured favours C over D;
  but C's delivery also has no measurement of its own beyond what D has (items 5 and 11).
  A is not shown to be below C and B;
  it is shown to be unmeasured.
- A above E.
  Reasons:
  E needs B's exception (asserted,
  left open at line 1316;
  C11) and has no pipe (the claim file answers it).
  E also rests on items 4,
  5,
  8, 9.
  Set aside,
  E is A plus those unknowns,
  so A above E survives,
  as a statement that E adds to A's unknowns and takes nothing away.
- E above F.
  The reason is that E finishes with no person in the loop,
  and F "is no way at all" for an agent.
  E's delivery rests on items 4,
  5,
  8,
  9;
  F's agent claim is unmeasured and the shipped sentences name a route (C13).
  Set aside,
  nothing orders E and F:
  F is the only way that is certain to do part of the work,
  and certain not to finish it in one command.

Does the ranking survive?
No.
Of five pair reasons,
one rests on an unobserved hazard,
one on an inference that applies to B too,
one on a decision the shipped service already breaks plus a one-sided hazard count,
one on an assertion the page leaves open elsewhere,
and one on unmeasured delivery.

The ranking I can defend from what is read or measured:

1. D.
   It is built,
   part of its survival is measured (`...unmount-before-the-plan-design.md:1575-1580`),
   the owner chose its mechanism,
   and it asks for no change to a rule or a decision.
   Its cost,
   the fork hazard,
   is recorded and unobserved.
2. B and C,
   tied.
   Each delivers what D delivers with a fresh image,
   and neither has a measurement behind that benefit.
   B asks the owner to lift a rule kept on several occasions and adds the chain hazard (C2);
   C asks the owner to lift the one-executable remark and adds a packaging failure.
   The two are separated only by which owner decision the owner would rather lift.
3. A.
   It is the only way with a cgroup of its own (against the recorded scope kill,
   C6),
   and it is the way the owner pointed at;
   against it stand lingering (C5),
   six unmeasured facts that touch only it,
   and a new message.
   Its order against B and C is not settled by anything read or measured.
4. E,
   which is A plus unknowns and a unit text.
5. F,
   which cannot finish a removal whose holder is the typed-in shell,
   whatever it costs elsewhere.

Positions 3 to 5 are my best order,
not a measured one.

## Does the page weigh the rule B needs lifted, and what it protects

Partly.
The page says B gives up the rule (lines 869 to 874,
911 to 924),
and that no decision exists for a second exception.
It does not say that the owner has kept the rule on several occasions (C4),
does not name what the rule protects (C2),
and does not ask whether B has that hazard (C2).
It then recommends B and sets the owner's pointer at the service among "two facts the ranking does not weigh" (lines 1658
to 1663).
The rule's recorded protection is an unbounded chain of copies that each start the next;
B starts one copy that does not start another only if a guard the page does not list is built and works.

## Does the page score delivery (rule RBE)

Mostly.
It says so (lines 1589 to 1595) and keeps B above D on delivery,
labelling D's cost advantage as not the reason.
It leaks in three pairs (C17),
and it treats the owner's "no hard dependency" as delivery against A and E (a population of
accounts where the removal cannot finish) while setting the owner's no-self-invocation rule aside for B (C4,
C7).
Both are owner decisions;
one is counted and one is not.
The page has to count both the same way,
or neither.

## Replacement questions

Both questions are for the owner and can be answered with no page.
Terms used in both,
as the questions should define them in plain words:

- The slot:
  the folder `.claude/worktrees/one` where a worktree's clone is mounted.
- A holder:
  a process that keeps the clone mounted (its current directory is in the clone,
  or it has a file open there),
  so the unmount fails until it is ended.
- The claim:
  a small file that says which running command owns the removal of a slot,
  so two removals never act on one slot.
- The carrier:
  the process that finishes the removal after the command is gone.

Why a carrier is needed,
in the question's first paragraph.
A two-force removal must end every holder.
If one holder is the shell you typed the command in (or something above it),
ending it ends the command,
so some other process has to finish:
end the rest of the holders,
ask for the unmount,
write the plan and destroy the clone.
On 2026-12-01 you took an option that said the command "ends in place what it may,
or starts the wrapper again as a new program for the rest and exits 1 after that program's first line".
Your rule of 2026-11-03 says the wrapper never starts itself,
with one exception (2026-11-24,
the ZED hook's file name).
You answered "Don't we already have the service?".

### Question one: when no service manager is involved, which process carries the rest?

Ranking:
D > C > B > F,
because:
D keeps both of your decisions and is the mechanism you chose on 2026-11-28,
where C needs a second installed program and B lets the wrapper start itself;
C over B because C does not start the wrapper's own executable,
so the self-started chains that broke 0.5.26 and the shadows cannot recur through it,
while both can fail to find the file to start;
B over F because F cannot finish a removal whose holder is the shell you typed in.
Nothing below was measured on a real removal;
the notes say which parts are read and which are not.

- **D:
  the command forks and the child carries on,
  with no new program (Recommended).**
  How it works:
  the command takes the claim,
  reads the holders,
  ends what it may,
  forks;
  the child starts its own session,
  changes to a folder outside the clone,
  ignores the hang-up signal,
  takes the claim over,
  ends the remaining holders including your shell,
  asks for the unmount,
  writes the plan,
  destroys the clone and files its answer;
  the command prints one line naming the child and exits 1.
  This is what the child you chose on 2026-11-28 already does after the plan;
  this option moves the fork before the plan.
  What it stores or changes for good:
  nothing new;
  the same two files the child writes today.
  What it gives up:
  the child is a copy of a program that may have several threads,
  and after a fork it may only call a few functions until it starts a new program (`fork(2)`);
  the crate already runs the act that way,
  and no failure has been seen,
  but a test plants a stand-in for the fault and the thread count at the fork is not measured.
  Also gives up:
  the child stays in the same cgroup as your terminal,
  and `systemd-oomd` has killed such a cgroup whole
  before (a recorded case);
  a kill mid-removal leaves a claim and a plan that the next command recovers from.
  Example:
  you type `git worktree remove --force --force .claude/worktrees/one` in a shell whose current directory is
  `.claude/worktrees/one`,
  with `make -j4` running there;
  the command prints one line naming the child and exits 1;
  the child ends make and your shell;
  the terminal window closes;
  the clone is gone.
- **C:
  a second program installed beside the wrapper.**
  How it works:
  as D,
  except the child starts a second installed program that carries the rest.
  What it stores or changes for good:
  a second shipped program,
  its place in the install,
  and the rule that the two are installed together.
  What it gives up:
  your 2026-11-04 decision that the release ships one program ("Bazel doesn't need to distribute as 2 bins.");
  a removal refuses when the program is missing or of another release.
  Example:
  same removal;
  the install holds two files;
  after a partial upgrade the helper is missing and the command prints a refusal that names the missing file.
- **B:
  one more exception to your rule;
  the wrapper starts its own executable once.**
  How it works:
  as D,
  except the child starts the wrapper's own executable in a hidden mode instead of carrying on.
  What it stores or changes for good:
  the hidden mode word,
  a guard that refuses a second start,
  a path to the file to start,
  and one more row in the source scan whose existing row says "nothing is started from it".
  What it gives up:
  this is the first time the wrapper starts its own executable (the 2026-11-24 exception lets ZED start it by name);
  you stated the rule on 2026-11-03,
  kept it on 2026-11-24 (a narrow ZED exception,
  and "Never" for the wrapper's own program as `SSH_ASKPASS` and as `GIT_SSH_COMMAND`),
  and on 2026-12-01 you took no option when this one was marked recommended;
  the rule exists because release 0.5.26 started copies of itself until the control group's task limit stopped them,
  and this option has to keep that from happening again.
  Example:
  same removal;
  the command starts a fresh copy of the installed wrapper with a hidden word;
  the copy ends make
  and your shell and destroys the clone;
  if the installed file moved between the two steps the start fails with a refusal.
- **F:
  no carrier;
  you run the command again.**
  How it works:
  the command ends what it may,
  names each holder it may not end,
  exits 1,
  starts nothing;
  you end those yourself and run the command again,
  which finishes from the claim.
  What it stores or changes for good:
  nothing.
  What it gives up:
  a two-force removal no longer ends what stops the unmount by itself,
  and the clone stands mounted with no plan between the two runs.
  Example:
  same removal;
  the command ends make,
  refuses because your shell is a holder,
  exits 1;
  you close the shell,
  open another and run the same command;
  it finishes.

### Question two: where your commit service answers, does it carry the rest instead?

The commit service is the program your service manager starts for each worktree to land commits.
You asked whether we already have it.
Ranking:
measure first > the removed worktree's own service > the main checkout's service > no,
because:
nothing has been
measured about a removal run in the service and six facts touch only it (whether its Git children hold the clone,
which session it is in,
how long a removal takes against its stop and sixty-second checks,
whether it can take the claim within the command's wait,
whether a new message is the right shape,
whether a service ends its own Git);
the own worktree's service over the main checkout's because it needs no change to the check that keeps one service per
worktree;
the main checkout's over no because its journal and units outlive the removal;
"no" is last because it gives up the way you pointed at.
This question is separate from question one:
your answer to question one is what carries the rest wherever the service does not.

- **Not yet:
  measure first,
  then ask again (Recommended).**
  How it works:
  one run on a guest sends a stand-in message to a service of a worktree that is being removed and records
  whether the service takes the claim,
  how long the removal takes,
  whether the service survives the end of the last login session with and without lingering,
  and what happens to the service's own Git children.
  What it stores or changes for good:
  a measurement record;
  nothing in the wrapper.
  What it gives up:
  no change to the way the carrier is chosen until the result is in.
  Example:
  the guest run shows the service takes the claim and ends the holders but is stopped ten seconds after a
  logout on an account without lingering;
  you then decide with that figure.
- **Yes,
  the removed worktree's own service carries it where it answers;
  question one's answer carries it elsewhere.**
  How it works:
  the command sends one new message (protocol version 13) to the service of the worktree being removed;
  the service takes the claim,
  ends the holders,
  asks for the unmount,
  writes the plan,
  destroys the clone and files its answer in the wrapper's own record folder;
  the command prints one line and exits 1;
  with no manager or no answer,
  the question-one carrier runs instead.
  What it stores or changes for good:
  a protocol version,
  one message and its answers,
  and a rule for which of the service's own tasks it may end.
  What it gives up:
  a service that exists only if a commit in that worktree once needed it,
  so the command must set up its socket;
  if the removal ends the last login session of an account without lingering,
  the manager and the service stop about ten seconds later (recorded in a 2026-11-28 design,
  not re-checked);
  the service ends itself within a minute of its worktree being gone,
  so the removal must finish its last steps first.
  Example:
  same removal;
  the command sends the message and exits 1;
  the service ends make and your shell,
  destroys the clone and files its answer;
  on a machine with no manager,
  question one's carrier runs.
- **Yes,
  the main checkout's service carries it.**
  How it works:
  as above,
  but the service of the main checkout takes the claim and acts on the other worktree.
  What it stores or changes for good:
  the same,
  plus a change to the check that makes a service refuse a message about another worktree's Git directory.
  What it gives up:
  that check,
  which keeps one service per worktree meaningful today;
  and the main checkout's service lands that checkout's commits on its one landing thread.
  Example:
  the main checkout's service ends make and your shell in `.claude/worktrees/one` and destroys it;
  its answer stays in the main checkout's journal.
- **No:
  the service only lands commits.**
  How it works:
  nothing changes;
  question one's answer is the only carrier.
  What it stores or changes for good:
  nothing.
  What it gives up:
  the way you pointed at,
  and the cgroup of its own that a service has and a forked child does not.
  Example:
  the removal is carried by question one's answer on every machine.

## What I did not verify

- Any `man` page (`logind.conf(5)`,
  `systemd.service(5)`,
  `systemd.exec(5)`,
  `setns(2)`,
  `fork(2)`);
  the page and the earlier design state them as read.
- The comments of issue 6805;
  only its open state.
- The page's claim that a reader of another vendor read it before this read,
  and that its quotation and citation checkers pass;
  I re-checked the three quote blocks only.
- The `service_provision.rs` "list of its parts" the page cites for C's helper path,
  beyond finding the launcher record text.
- Anything on a running machine;
  no unit,
  service or guest was started.
