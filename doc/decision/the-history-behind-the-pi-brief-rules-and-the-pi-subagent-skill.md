# The history behind the Pi brief rules and the Pi subagent skill

Status:
unapproved and non-final.
The rules of today are in `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`
and `.agents/skills/pi-as-subagent/SKILL.md`;
this page holds the owner's quotes,
the incidents and the measurements that explain them.
Moved under rule `HZH` by a documentation round,
recorded 2026-12-17T00:04:39-05:00;
the owner declares completion.

## Scratch, failed outputs and load

- Rule `ATH` and the scratch folder were recorded on 2026-11-13 in
  `doc/decision/owner-instructions-of-2026-11-13-after-the-restart-the-cap-of-four-and-the-scratch-rules.md`.
- On 2026-12-01 a round reported one failure in a whole run of a suite and cited a log that a later run had
  written over.
  The log read `282 passed`,
  the run's feed held no failing line,
  and the failure could be confirmed neither as real nor filed as an issue.
- On 2026-11-13 the scratch folder held about 64 GiB of its own from two days of runs
  (`btrfs filesystem du`;
  `du` read 232 GiB because it counts data shared between copies once for each copy),
  and a full home drive had ended twenty runs the day before.
- On 2026-11-26 the round for issue 6518 ran one module 60,
  30 and 20 times,
  and the round for issue 6520 ran 30-run loops,
  although each brief quoted the ban
  (`doc/planning/pi-round-start-failures-and-what-would-stop-them.md`,
  "What rounds do inside").
- The remote-expansion rule and its status-reading clause are recorded at
  `doc/troubleshooting/systemd-run-expands-dollar-brace-in-the-command-it-is-given.md`.
- The literal-deletion rule and its hook are recorded at `doc/decision/literal-rm-guard-in-claude-code-and-pi.md`.
- The `agent-work.slice` requirement is recorded at
  `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`,
  "Swap capacity was never short;
  the writeback to disk was capped".

## Before editing, probes and service managers

- Rounds briefed without the language skill on 2026-11-25 left two tests sharing one fixture folder,
  a stand-in child that outlived its test,
  and a test that signalled its own test binary.
  The owner on that debt:
  "So pay the debt."
- A FUSE mount in the shared table whose server stopped once left another agent's `find` under `${HOME}/temp/agent`,
  and the probe itself,
  in uninterruptible sleep,
  and `timeout` could not end either.
- On 2026-11-11 a probe's nested `systemd --user` took the name `org.freedesktop.systemd1` on the session
  bus for almost three hours,
  and every `systemctl --user` and `systemd-run --user` call in that time went to it.
  A guard now kills any process that takes that name,
  and the run that started it ends with it.
- The short `$TMPDIR` socket rule is recorded at `package/pi-shared/subagent-driver/README.md`,
  "Why a run is handed a short path to its temporary folder".
- On 2026-11-22 a design run probed with `systemctl kill --signal=KILL systemd-random-seed.service`,
  and the authorization dialog stood for 25 seconds until the request timed out.
- On 2026-11-29 a round's own script built `systemd-run systemd-run --user --scope ...`,
  read `Connection timed out` as a busy manager,
  and ran it again on every refusal until eleven dialogs had stood on the owner's desktop
  (`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`).
- `package/pi-shared/subagent-driver/README.md`,
  "The system service manager a run may not ask",
  and "The names that end the machine",
  describe the driver's guards.
- The owner's words on OVH:
  "Do not provision OVH."
  On 2026-12-15 a run measured on an OVH machine,
  because no rule here forbade it.
- A bare `virsh` starts the session daemon inside the capped scope of whichever command called it,
  and every guest on the machine then lives and dies with that scope
  (`doc/troubleshooting/libvirt-session-daemon-runs-in-the-capped-scope-of-whichever-command-starts-it.md`).
- `doc/troubleshooting/mvm-ovh-destroy-answered-done-while-the-machine-stood.md` records a destroy that
  answered done while its machine stood and kept billing by the second.

## Host changes, ZFS and rented machines

- The owner's answer quoted for the ZFS rule is in `doc/decision/cli-git-zfs-start-probe.md`:
  "nothing here authorizes work on this host's pool".
- The scan,
  live-label and destroyed-label rules rest on
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  "A destroyed machine's label may stay in evidence".
  On 2026-11-30 six whole listings reached `main`,
  each passing a scan whose listing of live machines was empty at that moment,
  because a round gave a machine a name another round had used before.
- The Git wrapper round's rented machine rule is
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Demanding work goes to rented machines,
  the firewall is opened beforehand,
  and paused rounds resume by search",
  and the package's `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  "One round's check,
  clippy and tests run on a rented machine".
- AppArmor's rule and the profile repair are recorded at
  `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`.
- On 2026-11-15 a review's stand-in Git ran `kill -STOP "$PPID"`,
  the number was the account's service manager,
  and for three minutes and five seconds the manager took no request:
  no agent on the machine could start a command in a scope or a unit,
  until the reviewer found the manager stopped and sent it `SIGCONT`.
- On 2026-11-13 a measurement script that set a fixture's `HOME` and `XDG_RUNTIME_DIR` and left
  `DBUS_SESSION_BUS_ADDRESS` had this machine's user manager start two commit service units for throwaway repositories;
  the run noticed,
  stopped and removed them.
- On 2026-11-13 a freshly built `mpm-shadow` could reach neither crates.io,
  the npm registry nor go.dev,
  while `curl` reached the same addresses from the same environment;
  `/var/log/opensnitchd.log` holds the two rules saved for its debug and release paths.

## Worktrees, Git, credentials and verification

- Since 2026-11-27 the driver refuses an `edit` or `write` naming the main checkout,
  and since issue 6378 a shell command that writes it too.
- On 2026-11-21 an install started in the window right after `git worktree add` left two worktrees whose
  copy could never finish,
  with a warning on every `git` command of every session until they were removed
  (issue 6339).
- The main checkout's read-only mount,
  the reading of `edit`,
  `write` and `bash` calls,
  and the guards that refuse them are described in `package/pi-shared/subagent-driver/README.md`,
  "The main checkout is read-only for a run",
  and "A shell command that writes the main checkout";
  issues 6636 and 6378 record the rounds that found them.
- A branch made from `origin/main` without `--no-track` takes `main` as upstream;
  an older wrapper pushed such a branch to `main` at `55acf10414` on 2026-11-28.
  The wrapper's rule is in `package/git-policy/cli/README.md`,
  "a branch whose upstream has another name is not pushed".
- On 2026-11-30 nine files on `main` were found to hold this workstation's host name,
  machine id and boot id,
  committed between 2026-11-18 and 2026-11-29,
  five of them tests that used the boot id of the day as their fixture.
- On 2026-11-30 a merged plugin package without its lock entry stopped two release dry runs with
  `ERR_PNPM_PACKAGE_MANAGER_NO_IMPORTER`
  (`doc/troubleshooting/pnpm-frozen-install-validation-drift.md`).
- On 2026-11-30 a round committed two listings of the whole home folder to depth three as evidence,
  names and sizes of folders that had nothing to do with its task;
  they were reduced on `main` an hour later and are still in the history
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "The home folder listings that reached the public history").
- An agent's `env | rg` put a real GitHub token in its session,
  and all command output goes to the model provider.
  A scan on 2026-11-14 found secret values in the saved sessions of six Pi runs.
- On 2026-11-29 a round asked which `lfs.` keys this repository holds with `--name-only`,
  and the token of the LFS address went into its transcript and to the model provider.
- The masking rules,
  the credential sources and the run-start stops are recorded in `package/pi-shared/subagent-driver/README.md`,
  "What is masked before it reaches the model",
  and in `doc/decision/pi-driver-secret-masking-stays-narrow-and-nothing-is-rotated.md`.
- On 2026-12-16 two commands that asked for a folder's size held their runs for twenty and twenty-four minutes.
- On 2026-11-12 one `find` for a dependency's source ran twenty-eight minutes before it was ended,
  and on 2026-12-16 one `du -sh` for the size of `~/.cargo/build` held a run for twenty minutes.
  The folder is a file system of its own,
  which `df --human-readable ~/.cargo/build` reads at once.
- One `find ~/.local -path '*beam*'` read 33 GB from the disk in twenty-one minutes on 2026-12-16 and
  slowed every other agent until it was ended.
- The `uses/` folders of the Rust packages link source folders to one another:
  569 folders below
  `package/git-policy/cli/src` are more than 800 million paths to a walk that follows them (counted on
  2026-12-15 to a depth of 24).
  One `grep -R` there held a run for over an hour that day,
  and `oxlint --rules` started in the checkout held another;
  in an empty folder it prints its list at once
  (`doc/troubleshooting/oxlint-rules-walks-uses-symlinks-before-listing-rules.md`).
- Some tracked pages hold one line of twenty million characters;
  on 2026-12-15 a `git grep` with `.*` over `doc` and `package` ran fifteen minutes before it was ended.
- On 2026-11-12 an integration run ended a turn with its build running in a `process` job,
  expecting to be brought back,
  and was closed as `idle` 129 seconds later;
  the driver now keeps the run while it can see
  work the agent left running and sends the agent back to read the result when that work ends.
- On 2026-11-12 a wrapper in a scope capped at 512 MB was killed by the kernel while reading the descriptor
  record of every process of the account,
  which raised a low-memory alarm on the desktop.
  The defect was fixed in commit `afc0545123` and installed in release 0.6.1-alpha.15.
- On 2026-11-12 one unbounded read of `monochromatic-git-policy-cli@*` took over eight minutes,
  and a run
  that kept asking it made fourteen turns in seventy minutes.
- On 2026-11-28 a round's whole suite failed five tests at `TasksMax=128` with `Resource temporarily
  unavailable` in the linker's own words,
  passed the same modules at 512,
  and passed all 1,231 tests at 1,024;
  the crash records of that evening hold 23 aborted linkers and 41 aborted `node` processes,
  every one inside a round's own capped scope.
- The owner's answer of 2026-11-28 suspended the account's 24-hour cleanup of `~/.cargo/build`
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  "The 24-hour rule is suspended,
  and age-based removal is to be proposed inside the cleanup tool").
  The repair state is recorded in
  `doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md`.
- On 2026-11-18 a writer's tests used refusal messages no installed Pi adapter produces,
  its README claimed on their strength that a real OpenAI refusal would hand off,
  and its review found the adapter's own form (`OpenAI API error (429): ...`,
  built by `formatProviderError` in `@earendil-works/pi-ai`) was not recognised.

## The skill's owner answers and working rules

- The owner on `--print`:
  "Forget about --print on a real coding task."
- The owner on real Git:
  "Agents using real git is pretty bad.
  As a duct tape patch,
  put in the skill to always tell the agents to not use real git."
- One agent ran its builds in the main checkout,
  so they did not test its worktree's code,
  and the uncommitted edits it left there blocked merges of other branches.
- An agent's proof repositories under `/tmp/lfs-login-proof-ikmLJW/` reached the owner's real commit service,
  which kept retrying their pushes every 600 seconds for hours after the agent deleted them.
- The owner on committing directly on `main`:
  "We have to be happy with Pi committing directly on main.
  We are not building another git wrapper or shim when we're already so busy with one.
  If it turns out this blows up we'll consider enhancing our own git wrapper."
  And later:
  "Feel free to use worktrees.
  I said 'be okay with pi committing directly to main',
  not that they have to."
- On 2026-11-09 twenty agents ran at once and met no rate-limit error;
  the old drives' ceiling search and its owner quotes are in `doc/handover/agents-at-once-on-this-machine.md`,
  and the trial in `doc/planning/pi-agent-concurrency-limit-and-the-2026-11-09-trial.md`:
  "Try 20,
  and if it doesn't blow up (in terms of api rate limits),
  we're permanently raising the practical limit to 20,"
  and "no,
  that's definitely going to blow up."
- The owner on 2026-11-10:
  "Kimi trials don't count within 20 slots because 20 is neuralwatt's effective concurrency and kimi runs on Synthetic.",
  "You can use -flex postfix on neuralwatt models.
  They have their own separate pool of 22 slots.
  They're around 100% slower than standard in practice.",
  and of the three pools:
  "In practice,
  opencode-go may have worse inference quality and worse speed than neuralwatt's flex,
  so prefer neuralwatt."
  The pool order and its answers are in `doc/decision/pi-driver-and-provider-owner-answers-2026-11-09-to-2026-11-11.md`.
- On 2026-11-11 from 01:19Z,
  16 runs ended on Neuralwatt's 429 "Concurrent limit reached for deepseek-ai/DeepSeek-V4.1-Flash:
  6/6 slots in use.
  ... Your subscription is in overage with auto-renew off,
  so pay-as-you-go limits apply until it renews."
  The rate-limit endpoint still answered `effective_concurrency` 20 then.
  The owner,
  2026-11-18:
  "that was probably an undocumented bug.
  The bug happens if my auto renew for Neuralwatt isn't turned on."
  The owner's `retry` group read on 2026-11-11 at 22:33Z holds `enabled` true,
  `maxRetries` 8 and `baseDelayMs` 1000,
  and the driver leaves every 429 to Pi (`package/pi-shared/subagent-driver/README.md`,
  "Which layer retries what").
- The same night 20 of 28 Kimi reviews on Kimi flex ended on "You've hit your concurrent flex request
  limit for moonshotai/Kimi-K3.1-Pro (max 7 in flight at once).
  Flex requests have a separate per-account concurrency limit from standard requests."
  For a few hours the launcher held standard DeepSeek at 6 and both flex pools at 7,
  the DeepSeek flex 7 an assumption never measured.
  The owner then wrote,
  2026-11-11T05:40-05:00:
  "I've re-enabled auto-renew.
  Treat the prev Neuralwatt 429s void."
  The pools returned to standard DeepSeek 20,
  DeepSeek flex 22 and Kimi flex 22,
  and only a 429 seen after that sets a lower number;
  a limit is lowered from a measured refusal,
  never from an assumption about another model.
- Two launcher defects showed that night,
  fixed in the scratch launcher and since answered in `package/pi-shared/subagent-driver`:
  a run whose launcher process had gone was counted in the `opencode-go` pool;
  a run that named no provider or model was read as "its own provider" and skipped every pool limit;
  and `--run` defaulted to 1,
  so each restart wrote over the first run's `summary.json`
  (16 reports,
  11 recovered from `~/.pi/agent/sessions/`).
- The owner on running many at once:
  "And you should almost always keep all slots filled."
  and "Dozens of agents at once is normal operation."
  On 2026-11-10 the owner asked "How many times do I need to tell you to focus on the wrapper this session?",
  after free slots had been filled with other packages' issues
  (scope in `doc/handover/cli-git-rust-implementation.md`).
- The owner on runs that do not come back:
  "Regularly,
  check in on subagents that should have finished
  their jobs (based on time estimations 90%+ percentile) but haven't returned."
- The owner on a quiet run's work:
  "Ending its turn is good.
  We don't want unnecessary waste of tokens."
  and "Claude Code native subagents,
  when they end their turn,
  will directly return to the main agent,
  which is annoying and wasteful.
  Pi agents don't have this quirk because we drive pi ourselves."
  The launcher's wait is in `wake-a-run-whose-work-outlives-its-turn.ts`.
- On 2026-11-22 a run cleaned up with
  `find $S -maxdepth 1 -mindepth 1 ! -name keep -exec rm -rf {} +` on the folder that held its scratch,
  its run folder and its prompt,
  which deleted the live run folder,
  so the driver exited 1 with no `summary.json` and the run's report was never written.
- On 2026-11-21 a run that answered a "your gate ended" notice after its report left only that
  one-paragraph answer in `summary.json`'s `lastAssistantText` (issue 6337).
- The owner on `--idle-seconds`:
  "And shouldn't it be defaulted to 0?"
  (2026-11-18).
- Until 2026-12-23 the skill's start step built its own `systemd-run` unit with `RuntimeMaxSec=2500`,
  `MemoryMax=3G`,
  `CPUQuota=200%`,
  `TasksMax=300`,
  `IOWeight=1` and `--wall-seconds=2400`;
  the worktree launcher is now the one start path,
  and `package/pi-shared/subagent-driver/src/run-settings-of-one-run.ts` holds the defaults a start gets.
  The old four-hour review and six-hour fix and send-back walls that the one-hour decision of the same day replaced
  are recorded in `doc/philosophy/agents.md`.
- The owner on turn caps:
  "Always Size turn limits to the task based on past data."
  Measured at 2026-11-09T07:42:00-05:00 over 254 runs:
  finished fix rounds from a review or audit used a median of 126 turns,
  a 95th percentile of 329 and at most 358,
  every finished run at most 377,
  and a fixed cap of 400 ended a run with uncommitted work after 154 of its 180 minutes.
- The owner on finished worktrees:
  "You're the coordinator and you're supposed to remove finished worktrees automatically."
  That day the owner found the 860 nearly full with 460 worktrees in place,
  and one finished worktree measured 26.5 GiB,
  48.7 MiB of it its own and 14.35 GiB shared with other subvolumes.
- The owner on 2026-12-20,
  when a main session built Starship itself for an upstream prototype:
  "Hey why are you building starship,
  parallelizable work,
  and soon to be deprecated by us,
  yourself?"
  Asked which rules to change,
  the owner answered:
  "Side work goes to Pi,
  but add that in the skill instead of AGENTS.md.
  Upstream work on dropped tools is still expected."
  Rule `SWK` in the skill is that answer.

### Choosing between direct work and Pi, 2026-12-20T19:26:47-05:00

Asked whether the coordinating session was using `/pi-as-subagent` well,
Codex said that the `caught-value` tests could have gone to a fresh worker.
The owner clarified,
"Use it well.
This means to do things better done directly directly and vice versa."

The test move illustrates the [choice of who does the work](../philosophy/agents.md).
The coordinator had already located the suites and could verify them against the built package directly.
The Beam and interrupted ZFS add investigations each had a Pi author,
a worktree and outstanding checks.
Codex resumed both authors in parallel.
The driver confirmed that the ZFS author took the follow-up about the cost of ordinary adds.

The coordinator should weigh the context and verification already in hand,
what a handoff would require and what independent work it would let proceed.
The owner's instruction on where to keep the Pi guidance still stands.

### Applying the choice when resuming a session on 2026-12-20T19:28:47-05:00

The music player continuation took over completed Pi branches and worked directly on both integration and records.
The owner chose "A.
Update the skill (Recommended)."
The [skill](../../.agents/skills/pi-as-subagent/SKILL.md) now makes the choice explicit in its description
and in the rule for side work.
Codex kept the shared Search integration and the verified source links in the main session.
A Pi writer checked the separate peak cache plan against both apps.
The choice depends on what the handoff lets proceed in parallel,
the context already available and the cost of checking the work directly.

### Naming the red test and starting with one small piece, 2027-01-01

Measured by the session that works on the music player,
with one script for all runs:

- Nine agents got briefs with several results each.
  The branch they began on did not compile for most of them,
  and no brief asked for a small piece first.
  They took 1,017 minutes,
  and two of the nine brought code that had run.
- Eight agents on the same kind of work were told after 20 to 40 minutes:
  one small piece,
  compiled,
  run,
  committed,
  pushed,
  then the next.
  They took 804 minutes,
  and seven of the eight brought code that had run.
  Part of the difference has other causes:
  their branch compiled,
  and the provider hardly failed that time.
- Twelve agents got one fault each,
  with its red test named in the brief.
  All twelve finished.
  In two briefs the named cause was wrong,
  and the agent found that out by measuring.

Rules `RDT` and `1PC` come from this.

On 2027-01-01 two landings were refused although each writer had reported its own checks as green:
the crate for copied functions,
for missing comments and the length of a file,
and the service for the hooks of Claude Code,
for lists a new package has to stand in,
a loop between folders and built programs that held older shared code.
Each refusal cost a round back.
Since then the rules of every brief name the program the landing runs.

On 2027-01-02 a landing at 01:50 broke the guard of every agent run started after it.
The writer of the install program for the hook service had moved a small function out of
`package/pi-shared/subagent-driver` into another package,
which the copy that each run carries does not bring along.
The writer had run a part of that package's tests,
the session that landed it none,
and the quick checks start no package's tests.
Three test files of the package were red on `main`,
and another session found and repaired it.
Since then a branch runs every test of each package it changes before it lands.

The same morning another landing followed that rule to the letter and still broke `main`:
the tests of `package/linter/monochromatic-lint` were green,
and eight findings of its `lint.clippy` task stood on `main` from 03:25 until another session named them an hour later.
Since then the rule names the lint tasks of a package beside its tests.

No program watches for such runs,
because the nine were an exception and cheap by the owner's price rules:
of 913 runs that ended from 2026-12-31 to 2027-01-01,
869 ended by themselves,
and all of them together cost about 52 USD in tokens,
counted at a twentieth of the published price.

## Writers, reviewers and pools

- The owner,
  2026-11-17:
  "Once again,
  /pi-as-subagent .
  GPT and deepseek should both be in it now.
  And don't use the deepseek official provider."
  And of the driver package,
  "We already have a package about pi as subagents in the workspace."
  GPT 6.2 Sol wrote from 2026-11-17 to 2026-11-19 and was dropped under
  the owner's delegation ("if you think GPT is giving us too much trouble,
  cull it entirely";
  the owner:
  "I tried using GPT as a writer because 6.2 models were released and I have a 100USD/month GPT plan,
  so I thought I'd use the quota.
  Apparently not a good decision.").
  The grounds are in the audit kept at
  `~/temp/agent/writer-reliability-by-model-across-topics-2026-11-19/keep/report.md`:
  OpenAI's content filter ended GPT runs and no DeepSeek run on record,
  one GPT run declined a decision the project had made,
  and routing around the filter needed relaying refused content to other vendors;
  the audit found no correctness difference either way.
- Pi has no Claude provider:
  `pi auth check --provider anthropic` answered `not_ready` on 2026-12-01,
  and the owner wrote "No,
  I don't plan to sign in..".
- The two owner instructions of 2026-12-01T21:22:10-05:00:
  "Overflow writers to sonnet."
  and "Avoid running short reviews at all for now to deal with the limited capacity."
  They and how they were read are recorded at
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Two instructions of 2026-12-01T21:22:10-05:00:
  writers overflow to Sonnet,
  and no short reviews for now".
  The earlier reviewer answers are in `doc/decision/pi-writers-and-reviewers-owner-answers-and-audits-2026-11-17-to-2026-11-19.md`.
  That record holds the owner's "Both,
  subagents first (Recommended)",
  "No,
  I don't plan to sign in..",
  the preferred-runtime quote "Prefer Pi vs Claude Code native subagents,
  because Sonnet draws way more quota.",
  and the owner's "Sonnet,
  small context (Recommended)" answer with the measurements behind it:
  on 2026-12-01 two merge owners were about 98% of a session's Sonnet draw,
  at 300,000 to 900,000 tokens an answer.
- The owner's writer-order decisions,
  the 2026-11-27 change "Change writer's list to match the reviewer's list.",
  the virtual writer answer "Use the virtual writer (Recommended)",
  the owner's 2026-12-15 checkpoint and flex-tier words ("Synthetic's member is its 1214 checkpoint,
  and Neuralwatt's flex pool is flex-10"),
  and the head-window decision are in `doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`.
- The owner chose "Use qwen4-max (Recommended)" for the qwen plan's review pool on 2026-12-15;
  that later decision makes reviews of a change run on `qwen-token-plan-individual/qwen4-max`
  and supersedes the earlier DeepSeek reviewer order.
- The owner,
  2026-11-26,
  asked how the driver's pool gate counts a run on the virtual writer,
  answered "No count (Recommended)".
- The owner,
  2026-11-11:
  "Please replace the neuralwatt standard deepseek pool with qwen-token-plan-individual  deepseek-v4.1-flash-1017".
  On 2026-11-23:
  "I'm seeing a lot of deepseek-v4.1-flash (standard) calls in neuralwatt which has drained a lot of my quota.
  This shouldn't happen."
  Standard Neuralwatt was open from 2026-12-04 until 2026-12-15,
  when the owner closed it again
  as the flex pool moved to `flex-10`.
- The reviewer-order owner words are in `doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`:
  2026-11-18 "Add my qwen individual token plan deepseek-v4.1-flash-1017 to the deepseek pool."
  and "Orderings:
  qwen individual token plan first.";
  2026-11-19 "our traffic shape is approved and it is indeed agentic coding and you're monitoring them";
  and the earlier order "Synthetic and C and B,
  as a pool with preference."
- The owner,
  2026-11-17:
  "Rewrite,
  audits stay sonnet",
  and 2026-11-18:
  "Short reviews are supposed to be frequent.
  Long reviews and audits are supposed to have Sonnet and be rare."
- The owner,
  2026-11-19:
  "Short reviews don't,
  because we're running long reviews and audits (with other vendor(s)) anyway."
  This replaced reviews on Claude Sonnet subagents and GPT runs through `codex`
  (rules `KRV` and `XVW` in `AGENTS.md`).
- On 2026-11-17,
  with about ten DeepSeek runs going,
  Synthetic answered `429 "Too many concurrent requests"`;
  two of six bench reviews ended on it after 93 and 127 turns,
  and the four that finished met it 31 to 74 times each.
  The owner had written earlier "Synthetic doesn't have a concurrent limit.
  The Synthetic quota got blown once again."
- The Kimi pool was closed on 2026-11-15 and its numbers stay in the comments of
  `package/pi-shared/subagent-driver/src/the-pool-table-and-virtual-selections.ts`.

## DeepSeek V4.1 Flash observations

- The owner rates it at about a low-level Sonnet 5.5 at its middle thinking level,
  and finds it works poorly at any other.
  The owner,
  2026-11-11,
  correcting an earlier wording here that named `xhigh`:
  "I meant DeepSeek is poor on anything but the thinking level between none/low and max.
  Actually,
  I also just checked AA and found out its official (proper) configs only supports none high and max,
  which means neuralwatt's xhigh is mapped to high internally anyway."
- The owner also said:
  "Expensive models are also not necessarily more trustworthy than cheap models."
- It implemented and checked a multi-file change from a problem statement and evidence,
  without step-by-step instructions,
  though it also found the repository's existing diagnosis.
- Given "prove the Collatz conjecture" it answered that the problem is open and ended its turn;
  told to attempt a proof,
  it did the work:
  a written proof attempt and compiled verifiers.
- It left scripts and compiled binaries in `/tmp`,
  and notes and sources in its working directory.
- Unassisted,
  it wrote a prompt change plus a phrase-list post-filter and tests,
  a much larger change than the prompt-only change that measured the same.
- Told to change only the words a task needs,
  it did:
  four one-line edits,
  after 35 turns and 56 tool calls of checking.
- Given the lead's reading as a suggestion to check,
  it disagreed with one item,
  cited the commit that added the sentence,
  and was right.
- It wrote `.mjs` scratch files despite rule `NMJ`.
- The driver's options and files are in `package/pi-shared/subagent-driver/README.md`.
  Recorded experiments and protocol evidence are in `doc/agent/drive-pi-as-a-subagent.md`,
  `doc/agent/drive-pi-as-a-coding-subagent.md`,
  and `doc/agent/pi-goal-extension-driven-through-rpc.md`.
