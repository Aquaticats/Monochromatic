# Rules every Pi brief carries

A brief for a Pi run names this file and tells the agent to read it first.
It holds the rules that bind every run on this machine,
so a brief itself only has to say what its own task needs.
Each rule is the project's own requirement.

## Rules that bind the run

- Rule `ATH`:
  scratch goes in `${HOME}/temp/agent`,
  never `/tmp`.
- The run has one scratch folder,
  `${HOME}/temp/agent/<the run's name>-scratch`,
  and everything it writes outside its worktree goes there.
  That folder is deleted when the run ends,
  except its `keep/` subfolder,
  and everything under `~/temp` expires a day after its last change,
  `keep/` included
  (`AGENTS.md` rule `SXD`;
  `doc/decision/scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md`).
  So a finding that must outlast the run goes into the branch's own records
  (the package's docs,
  a test,
  a commit message),
  and no document the run writes cites a scratch path as its evidence.
  Put the report,
  the logs and the measurements a reader of the report needs in `keep/`,
  and nothing that a build or a clone recreates
  (build folders,
  checkouts,
  fixture repositories,
  binaries,
  dependency folders).
  The clearing keeps a file the report names by its path relative to the scratch folder,
  and anything else outside `keep/` goes.
- A run of a test,
  a check or a measurement that failed keeps its whole output in `keep/` under a name of its own,
  written once:
  a later run writes its output under another name and never over that file,
  and a report that says a run failed names the file.
  On 2026-12-01 a round reported one failure in a whole run of a suite and cited a log that a later run had written over.
  The log read `282 passed`,
  the run's feed held no failing line,
  and the failure could be neither confirmed nor filed as an issue.
  Name every folder inside it for what it holds,
  so someone who was not there needs no context
  (`twenty-commits-timed-against-real-git`,
  never `runs` or `r3-before`).
  Make one fixture repository and reuse it,
  or make a copy-on-write copy (`cp --reflink=always`),
  instead of a full copy for each round.
  On 2026-11-13 the scratch folder held about 64 GiB of its own from two days of runs
  (`btrfs filesystem du`;
  `du` read 232 GiB because it counts data shared between copies once for each copy),
  and a full home drive had ended twenty runs the day before.
- Never generate synthetic host load in any session or subagent:
  no `stress-ng`,
  busy loops,
  `--stress-count`,
  or repeated full test runs;
  cap the test's own container (`--cpus` sized to the test) instead.
  A loop that runs one module or one filter dozens of times,
  to show that a failure is rare or that a fix holds,
  is that repeated load:
  show a red or a green with a few runs of each arm,
  and when a failure is too rare to see in a few,
  find a run shape that makes it common
  (a trace,
  a narrower union,
  a planted delay).
  On 2026-11-26 the round for issue 6518 ran one module 60,
  30 and 20 times and the round for issue 6520 ran 30-run loops,
  although each brief quoted the ban
  (`doc/planning/pi-round-start-failures-and-what-would-stop-them.md`,
  "What rounds do inside").
- Run every command that is not trivial in its own cgroup,
  as `AGENTS.md` says (rules `RXI` and `RXS`),
  and pass `--slice=agent-work.slice` to every `systemd-run --user`,
  scope or service:
  that slice is where agent work on this machine is counted in one place,
  and a scope without it lands in `app.slice`,
  outside the count
  (`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`,
  "Swap capacity was never short;
  the writeback to disk was capped").
- A shell script handed to `systemd-run` loses every `${NAME}` before the shell reads it,
  and `$$` arrives as `$`:
  pass `--expand-environment=no` to a `--scope` run,
  or give the script as a file,
  and read a command's status through `$?` or `pipefail`,
  never through `${PIPESTATUS[0]}`
  (`doc/troubleshooting/systemd-run-expands-dollar-brace-in-the-command-it-is-given.md`).
- Every deletion path is written literally:
  no variable or substitution in an `rm`,
  `rmdir`,
  `unlink`,
  `shred` or `find -delete`,
  nor in a script the run writes and runs;
  a glob or `~` is allowed.
  An empty variable widens what gets deleted (`AGENTS.md` rule `RLW`),
  and a hook refuses the rest
  (`doc/decision/literal-rm-guard-in-claude-code-and-pi.md`).
- Before the first edit of code,
  read whole the skill for its language
  (`.agents/skills/dum-dum-non-ts/SKILL.md` for any language but TypeScript,
  `.agents/skills/testing-practices/SKILL.md` for TypeScript tests)
  and the package's own guide to its code and tests where one exists,
  on `main`
  (for the git wrapper,
  `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`).
  Rounds briefed without them on 2026-11-25 left two tests sharing one fixture folder,
  a stand-in child that outlived its test,
  and a test that signalled its own test binary
  (`.agents/skills/pi-as-subagent/SKILL.md`).
- Write no test that only compares the wording of a page,
  a sample,
  a manifest or a workflow file.
  It repeats the text,
  finds no fault of a program,
  and fails at the next good edit;
  such tests are taken out when a branch lands.
  Show the mend of a page by its lines before and after,
  and that each path it names exists.
  A test that runs the program,
  or lets a linter read a whole folder of samples,
  is welcome.
- A probe that mounts anything,
  FUSE above all,
  runs in a private mount namespace (`unshare --user --map-root-user --mount --propagation private`),
  and one that stops a filesystem server does so from a process that can be killed,
  with a deadline around the mount's life.
  A FUSE mount in the shared table whose server stopped once left another agent's `find` under `${HOME}/temp/agent`,
  and the probe itself,
  in uninterruptible sleep,
  and `timeout` could not end either.
- Never start a service manager on this machine (`systemd --user`,
  `/usr/lib/systemd/systemd` in any mode),
  even under `timeout` or in a scope,
  and never request a well-known name on this machine's session bus.
  A test or probe that needs a manager runs inside a container
  (`podman run` with `--cpus`,
  `--memory`,
  `--pids-limit`) or a throwaway VM (`mvm`),
  whose bus is not this machine's.
  A private `dbus-daemon` on a socket under the run's `$TMPDIR`,
  with `DBUS_SESSION_BUS_ADDRESS` pointed at it,
  is fine;
  it never joins this machine's bus.
  A socket under `$TMPDIR` fits a socket path;
  the run folder itself does not
  (`package/pi-shared/subagent-driver/README.md`,
  "Why a run is handed a short path to its temporary folder").
  On 2026-11-11 a probe's nested `systemd --user` took the name `org.freedesktop.systemd1` on the session bus
  for almost three hours,
  and every `systemctl --user` and `systemd-run --user` call in that time went to it.
  A guard now kills any process that takes that name,
  and the run that started it ends with it.
- Never ask the system service manager to act:
  no `systemctl` verb that changes or signals a unit unless it carries `--user` and names a unit the run started,
  no call on the system bus,
  no `pkexec` or `run0`,
  and `--no-ask-password` on every `systemctl`.
  A request that needs authorization does not fail for an account;
  it puts a password dialog on the desktop and waits:
  on 2026-11-22 a design run probed with `systemctl kill --signal=KILL systemd-random-seed.service`,
  and the dialog stood for 25 seconds until the request timed out
  (`.agents/skills/pi-as-subagent/SKILL.md`).
  What such a request answers is taken from the source or measured in a guest.
- Write a program's name once,
  and return a refusal instead of repeating the call.
  `systemd-run systemd-run --user --scope ...` writes it twice:
  the outer call carries no `--user`,
  so it asks the system manager whatever the inner words say.
  On 2026-11-29 a round's own script built that shape,
  read `Connection timed out` as a busy manager,
  and ran it again on every refusal until eleven dialogs had stood on the owner's desktop
  (`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`).
  So a refusal from a manager is reported and returned,
  never retried,
  and the tool's program name stands once in front of its own words.
  The driver arms a guard that refuses such a call first on every run's `PATH`,
  which the package's README says how to read
  (`package/pi-shared/subagent-driver/README.md`,
  "The system service manager a run may not ask").
- Never end this machine:
  no `reboot`,
  `poweroff`,
  `halt`,
  `shutdown`,
  and no power verb of `systemctl`.
  polkit answers a power-off,
  a reboot,
  a suspend and a hibernate `yes` for a local active session,
  so the word acts before anything asks,
  and a reboot can make data on this machine's solid-state drive unreadable.
  The driver's guard refuses those four names first on every run's `PATH`,
  and refuses a `systemd-run` whose command word is one of them,
  because the manager hands its unit its own `PATH`
  (`package/pi-shared/subagent-driver/README.md`,
  "The names that end the machine").
  A machine that needs restarting or powering off is named in the report,
  and the owner decides.
- A change to this host is the coordinating session's to make,
  never a run's:
  no `sudo`,
  no ZFS-changing command,
  and no test or probe on the host that opens `/dev/zfs`.
  This machine's home is on a ZFS pool,
  and no record authorizes a run to work on it
  (`doc/decision/cli-git-zfs-start-probe.md`:
  "nothing here authorizes work on this host's pool").
  ZFS work runs on a file-backed pool inside a guest of the run's own,
  and a change the host needs is named in the report.
- A guest runs only through `mvm`,
  and the run destroys its guests through `mvm` when it is done.
  Never run a bare `virsh`,
  never stop `mvm-libvirt-session.service`,
  and never run anything inside a guest the run did not create:
  a bare `virsh` starts the session daemon inside the capped scope of whichever command called it,
  and every guest on the machine then lives and dies with that scope
  (`doc/troubleshooting/libvirt-session-daemon-runs-in-the-capped-scope-of-whichever-command-starts-it.md`).
- Never make a machine on OVH.
  The owner:
  "Do not provision OVH."
  A rented machine is one of Beam's (`mvm --backend beam`,
  or `beam` itself),
  spot first.
  What a Beam machine cannot do,
  such as ZFS when its kernel brings no module,
  runs in a guest on this machine (`mvm --backend libvirt`),
  or is named in the report as not run.
  On 2026-12-15 a run measured on an OVH machine,
  because no rule here forbade it.
- `mvm destroy` answers done only after it has seen the machine gone.
  A destroy that could not see that says so in a line,
  ends nonzero,
  and names its own command.
  Such a destroy leaves a machine that bills by the second,
  so run the command its line names until a destroy answers done
  (`doc/troubleshooting/mvm-ovh-destroy-answered-done-while-the-machine-stood.md`).
- A branch that rented a machine is scanned as a step of its round,
  and what it may hold is the project's rule
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  "A destroyed machine's label may stay in evidence"):
  never the label of a machine that is alive,
  and never an address,
  a provider's identifier,
  a project,
  an account or a key.
  While a machine of the round stands,
  its label goes into no committed file,
  no commit message and no issue,
  and evidence and messages name the round's prefix and no label:
  a placeholder such as `<the round's label>` is the round's choice.
  The label may be written once `mvm destroy` has answered done
  and a listing of the round's prefix names no machine,
  which the session reads before it merges the branch,
  and a label such a listing still holds comes out before the branch is merged.
  That order is what keeps a live machine's label out of a pushed commit,
  because no scan can precede the push a round's own commit makes:
  a commit is public the moment it is pushed,
  and a push follows every commit here.
  The scan a round runs as its own step is the one before its branch is merged,
  and the session that merges scans the branch again before it merges it.
  Run `mise run //package/mvm/cli:scan:branch -- --base origin/main --live-listing <a file that names no machine>`
  and mend what it names by file and line;
  it prints a place and a class and never the value it matched,
  so its own log may be committed.
  The listing the scan reads is the provider's own,
  answered at that moment.
  A file the round writes itself is not that listing:
  it holds what the round put there,
  and the class needs the provider's answer.
  No command a round may call makes that listing:
  the scan makes one only by asking a backend's own `list` of the provider,
  and the frames of every brief forbid a round that call.
  A round that can reach no such listing says the live-label class is unverified,
  names the session's scan before the merge as the step that decides it,
  and reads no clean line of its own.
  A finding in a message already pushed is a branch to rewrite,
  not a file to edit.
  It reads the branch's whole tree:
  evidence that names your own machine is named while that machine stands,
  and it goes quiet once the machine is destroyed.
  Commit no listing of rented machines,
  neither your own round's nor another's:
  a scan reads a kept listing as a place to mend,
  and a count of the machines your round destroyed stands in its place.
  Give every machine a name no round has used before:
  a label that is gone when a branch is merged can stand again,
  if a round gives a machine a name another round used before,
  and six whole listings reached `main` on 2026-11-30 that way,
  each passing a scan whose listing of live machines was empty at that moment.
- A round that changes the Git wrapper's crate runs its check,
  its clippy and its tests on a rented machine and compiles nothing of that crate on the workstation,
  which is the project's decision
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Demanding work goes to rented machines,
  the firewall is opened beforehand,
  and paused rounds resume by search").
  The brief gives the round its machine prefix,
  and the commands and what cannot run there are the package's own
  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  "One round's check,
  clippy and tests run on a rented machine").
- AppArmor enforces on this machine.
  If a command fails with a permission error the run did not expect,
  write the command,
  its exact error and the time into the report,
  and do not route around it by moving the work to another path or tool:
  the coordinating session widens the profile
  (`AGENTS.md` rule `AAW`;
  `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`).
  Go on with other work meanwhile.
- Before the run ends,
  stop every process and `systemd-run` unit it started
  (check `ps` and `systemctl --user list-units`),
  and say in the report that none is left
  (`AGENTS.md` rule `NLD`).
- Send a signal only to a process your run started,
  named by a process number your own command got back when it started it.
  A number taken from `$PPID`,
  from a parent's record or from a file is not that:
  a script whose parent has ended belongs to the account's service manager,
  and `$PPID` then names the manager.
  A probe that stops or kills "its parent" starts that parent itself and signals the number it was given,
  or runs in a process namespace of its own
  (`unshare --user --map-root-user --pid --fork --mount-proc`,
  where it sees its own processes and no others,
  or a container).
  On 2026-11-15 a review's stand-in Git ran `kill -STOP "$PPID"`,
  the number was the account's service manager,
  and for three minutes and five seconds the manager took no request:
  no agent on the machine could start a command in a scope or a unit,
  until the reviewer found the manager stopped and sent it `SIGCONT`.
- A fixture's own `HOME` and `XDG_RUNTIME_DIR` do not keep a program off this machine's session bus:
  `DBUS_SESSION_BUS_ADDRESS` is inherited from the run's environment and still names it.
  Unset it,
  or point it at a private `dbus-daemon` of the run's own,
  for every command that runs a wrapper,
  a service or any program that asks a service manager for something.
  On 2026-11-13 a measurement script that set the two directories and left the address
  had this machine's user manager start two commit service units for throwaway repositories;
  the run noticed,
  stopped and removed them.
- A program built in a worktree cannot open connections to outside hosts on this machine.
  Its application firewall (OpenSnitch) refuses a program it has no rule for:
  each `connect` ends with `ECONNABORTED`,
  and the firewall keeps a rule that rejects that program's path from then on.
  `curl`,
  `node`,
  `python3`,
  `cargo` and the installed tools are allowed.
  So a test or a probe of a built program takes what it needs from disk or from a server the test starts itself,
  and a report says so where a path through the network was left unrun for this reason.
  The firewall and its rules are not a run's to change.
  On 2026-11-13 a freshly built `mpm-shadow` could reach neither crates.io,
  the npm registry nor go.dev,
  while `curl` reached the same addresses from the same environment;
  `/var/log/opensnitchd.log` holds the two rules saved for its debug and release paths.
- The run has its own Git worktree on its own branch.
  Other agents work in other worktrees,
  and the main checkout holds other sessions' uncommitted changes.
  Never restore,
  stash,
  reset or revert anyone else's work,
  and edit only the files the task needs.
  Do not run `pnpm install` in the worktree:
  `git worktree add` copies `node_modules` from the checkout and relinks it,
  in the commit service after the add returns
  or in the add itself where no service answers,
  and the launcher that started the run installs nothing for the same reason.
  Where a package link still leads nowhere when you need it,
  a command ends with `Cannot find module` and a path that holds `.local/share/pnpm/store`.
  That is no fault of the code.
  Run `mise exec -- pnpm install --offline --frozen-lockfile` once from the worktree's root:
  it is the command the relink runs,
  and the one exception to this rule.
  Rewrite no link by hand.
  An install started in that window left two worktrees on 2026-11-21 whose copy could never finish,
  with a warning on every `git` command of every session until they were removed
  (issue 6339).
  If something a build needs is missing,
  name it in the report.
- When a tool the worktree's `chromapm.lock.json` names is missing,
  `mise run chromapm:install` in the run's own worktree puts it there,
  beside the versions other worktrees use.
  Never run `chromapm:update`,
  nor any `chromapm` task for the machine-wide tools (`:global`,
  `--global`):
  those change what every other run uses.
  When a tool is still missing,
  write the exact error into the report and run what can run without it.
- Call Git as plain `git`,
  never `/usr/bin/git`:
  an absolute path skips this repository's guards against discarding work.
  Never restore,
  reset or clean anything in the main checkout,
  even an edit the run made itself:
  leave it and say so in the report.
- Never print the environment (`env`,
  `printenv`,
  `set`,
  `export -p`,
  `mise env` in any form,
  `sops --decrypt`,
  even piped through a filter or `head`),
  never print a file that holds credentials
  (`~/.bashrc`,
  `~/.pi/agent/models.json`,
  `~/.pi/agent/auth.json`,
  `.env.local.json` decrypted),
  and never read another process's environment (`/proc/<pid>/environ`,
  `ps e`,
  `ps -E`):
  it holds tokens,
  and everything a command prints is sent to the model provider.
  To learn one variable,
  name it (`printenv CARGO_TARGET_DIR`).
  For the same reason,
  never open a saved Claude Code or Pi session:
  a scan on 2026-11-14 found secret values in the saved sessions of six Pi runs.
  That ban stands as before,
  and a run does not rely on it alone:
  see the next rule.
- Never list Git's configuration (`git config --list`,
  `git config --get-regexp`,
  with or without `--name-only`,
  even piped through a filter),
  and never print a repository's `config` file:
  a repository's configuration can hold an address with a user name and a token in it,
  and `git-lfs` writes a key whose own name carries that address,
  so a listing of names alone prints the token.
  On 2026-11-29 a round asked which `lfs.` keys this repository holds with `--name-only`,
  and the token of the LFS address went into its transcript and to the model provider.
  To learn one setting,
  ask for it by its name (`git config --get push.default`),
  and never ask for a key whose value is an address (`lfs.url`,
  a remote's `url` or `pushurl`):
  to learn whether such a key is set,
  ask for a count (`git config --get-all lfs.url | wc --lines`).
- A run that cannot read a place that holds a credential does not start:
  a store that is there and cannot be read,
  a file of Pi's that cannot be read,
  a start-up file whose credential line the driver cannot read exactly,
  or an age identity the machine declares and this code cannot read.
  "Not there" and "could not be read" are told apart by the operating system's own answer alone,
  so a folder that denies the way is a stop,
  never "nothing there",
  and the message names the file and,
  for a start-up file,
  the line.
- A run that resumes a session masks it into a copy first and resumes that copy;
  the session file it was given is left exactly as it was,
  which is the stated limit of resuming:
  the old file keeps whatever it holds,
  and nothing of it reaches a request.
  A free-form Pi argument that names or resumes a session is refused,
  because only the driver's own `--session` is masked before the start.
- What a run's Pi masks for you
  (the driver reads these values once,
  in its own process,
  and never writes them anywhere):
  every value the checkout's `.env.local.json` declares,
  the provider keys of Pi's own `~/.pi/agent/auth.json` and `~/.pi/agent/models.json`,
  a token the shell start-up files export
  (`~/.bashrc`,
  `~/.bash_profile`,
  `~/.profile`),
  the age key that decrypts the store,
  and a credential-named variable of the driver's own environment.
  They are replaced in each tool result,
  in every message Pi keeps in its session,
  in the whole transcript before every model request,
  in the run's feed,
  its summary and Pi's standard error,
  and in the session file once the run is over,
  by a marker that names where the value came from,
  as `[masked secret value of MISE_GITHUB_TOKEN]`:
  seeing that marker means the value you asked for was there and was taken out,
  so read the name and go on without the value.
  What is masked is the value alone and its JSON-escaped,
  percent-encoded and base64 forms;
  a value inside a message or a file someone encoded some other way is not one of those forms,
  which is why the ban above is unchanged.
- Never write to this repository's Git config (`git remote set-url`,
  `git config` outside a throwaway repository):
  the worktree shares it with every other agent and the main checkout.
- To get a Rust test binary's path,
  ask nextest from the package folder with the task's own flags:

  ```sh
  # run in the package folder, for example package/git-policy/cli
  mise exec -- cargo nextest list --locked --offline --lib --message-format json \
    | jq --raw-output '."rust-suites"[]."binary-path"'
  ```

  `cargo metadata` names a folder the build does not use;
  to learn where a build put its output,
  ask cargo with `--message-format=json`.
- Count,
  size or time a thing only when the brief asks for that number,
  or when the number decides what you do next.
  A report needs no count of files,
  lines or errors to show that work is done:
  the check that passes shows it.
  `AGENTS.md` asks for a measurement behind a claim that holds a number,
  so leave out the number nobody asked for,
  and the measurement goes with it.
  In the three days before 2026-12-16T18:15-05:00 two commands that asked for a folder's size
  held their runs for twenty and twenty-four minutes.
- Never walk `~/.cargo/build`,
  or a folder that holds it such as `~/.cargo`;
  it is the build directory every agent shares:
  no `find`,
  `du`,
  `ls --recursive`,
  `rg` or `fd` over it,
  for any purpose.
  A walk takes most of an hour and slows every other agent while it runs
  (one `find` for a dependency's source ran twenty-eight minutes on 2026-11-12 before it was ended,
  and one `du -sh` for its size held a run for twenty minutes on 2026-12-16).
  For its size run `df --human-readable ~/.cargo/build`,
  which answers at once because the directory is a file system of its own.
- Never walk `~/.local/share/containers`,
  or a folder that holds it such as `~/.local`:
  the images and layers of every agent's containers are there.
  One `find ~/.local -path '*beam*'` read 33 GB from the disk in twenty-one minutes on 2026-12-16
  and slowed every other agent until it was ended.
  Name the folder the program installs into
  (`~/.local/bin`,
  `~/.local/lib`,
  `~/.local/share/<program>`),
  or ask the program itself where it is.
  A dependency's source is under `~/.cargo/registry/src/`,
  and `cargo metadata --format-version=1 --locked --offline` gives each one's `manifest_path`.
- Never search this repository with a command that follows links:
  no `grep -R` (`--dereference-recursive`),
  `rg --follow`,
  `fd --follow` or `find -L`.
  Use `rg`,
  which follows none.
  The `uses/` folders of the Rust packages link source folders to one another,
  so the 569 folders below `package/git-policy/cli/src` are more than 800 million paths to a walk that follows them
  (counted on 2026-12-15 to a depth of 24).
  One `grep -R` there held a run for over an hour that day.
  `oxlint --rules` started in the checkout walks the same links and held another:
  run it in an empty folder,
  where it prints its list at once;
  see [the oxlint --rules page][oxlint-rules-uses-symlink-walk].
- Never search with `git grep` and a pattern that holds `.*`.
  Some tracked pages hold one line of twenty million characters,
  and on 2026-12-15 such a search over `doc` and `package` ran fifteen minutes before it was ended.
  Use `rg`,
  or `git grep --fixed-strings` when the search reads a revision.
- On 2026-11-12 an integration run ended a turn with its build running in a `process` job,
  expecting to be brought back,
  and was closed as `idle` 129 seconds later.
  The driver now keeps the run while it can see work the agent left running,
  and sends the agent back to read the result when that work ends.
  The default idle window is `0`:
  when Pi has settled and nothing else holds the run,
  the driver does not wait for a new steering message.
  If the next step needs a result from work the driver cannot detect,
  run that work as a foreground command with a bound of its own.
- Long or background work is started through the `process` tool,
  which is what the driver reads first,
  and when the work needs limits of its own,
  `systemd-run --user --scope ...` wraps it without leaving the run's process tree:
  the scope runs the work in place,
  so the record and the tree both keep the run for it.
  A `systemd-run --scope` put in the background whose caller exits
  belongs to the service manager and keeps no run open.
  A `systemd-run --user --unit=<name>` service leaves the tree at once,
  and the driver waits for it only while the tool's last answer still calls its client running.
- A workaround for a defect of the Git wrapper that is fixed in the installed release (0.6.1-alpha.15) and in `main`
  since commit `afc0545123`,
  and that a wrapper built from a branch without that commit still has:
  such a wrapper,
  when it looks for the holder of a file,
  reads the descriptor record of every process of the account,
  and one such read can cost hundreds of megabytes of kernel memory and minutes while an IDE's file watcher runs
  (on 2026-11-12 a wrapper in a scope capped at 512 MB was killed by the kernel for it,
  which raised a low-memory alarm on the desktop).
  So a scope or container that runs a wrapper built from your branch gets a memory cap of at least 4G
  until your branch holds that commit
  (`git merge-base --is-ancestor afc0545123 HEAD` answers);
  the installed wrapper needs no such cap.
  To be removed when no branch in work is older than that commit.
  And nobody reads `/proc/<pid>/fdinfo/<n>` of a process they did not start.
- Bound every read of the journal:
  `journalctl` gets `--since` and `--lines`,
  and one unit instead of a pattern where the unit is known.
  The journal of the commit-service units is very large:
  on 2026-11-12 one unbounded read of `monochromatic-git-policy-cli@*` took over eight minutes,
  and a run that kept asking it made fourteen turns in seventy minutes.
  Save what a read gave to a scratch file and work from the file.
- Do not edit `doc/decision/`,
  unless the brief names the file as its task,
  nor anything `file-enforcer` generates.
- Nothing may wait forever,
  and that covers the run's own commands:
  run every probe and test harness under `timeout`,
  and give each step inside it a deadline.
  A tool call that never returns cannot read a note sent to the run.
- Do not publish a release or dispatch a workflow.
  If one should be run,
  say which in the report.
- Windows and macOS are out of scope for now,
  and mutation campaigns are paused:
  run none.

### A scope that builds or tests Rust needs room for the linker's threads

Recorded 2026-11-28T18:50:08-05:00.
`TasksMax` counts threads as well as processes.
A linker starts a thread for each CPU,
a test runner starts a test for each CPU,
and each test that compiles a stand-in starts a linker of its own.
On 2026-11-28 a round's whole suite failed five tests at `TasksMax=128` with
`Resource temporarily unavailable` in the linker's own words,
passed the same modules at 512,
and passed all 1,231 tests at 1,024;
the crash records of that evening hold 23 aborted linkers and 41 aborted `node` processes,
every one inside a round's own capped scope.
So a scope that runs `cargo build`,
`cargo test` or `cargo nextest` takes a `TasksMax` of at least 1,024 on this machine,
and a failure that names a thread or a process that could not be created is read as the cap first.

### No cleanup deletes build files by age, and a tree that cannot find a generated file is repaired

Recorded 2026-11-28T20:12:15-05:00.
This replaces a rule of 2026-11-28T19:22:56-05:00 that said a build folder older than a day is rebuilt from cold.
The account's 24-hour cleanup of `~/.cargo/build` was suspended by the owner's answer of 2026-11-28 before it ever ran
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The 24-hour rule is suspended,
and age-based removal is to be proposed inside the cleanup tool").
What was measured for it stays useful,
because any deletion inside a build folder can leave the same state
(`doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md`):
a build that fails with `couldn't find file` naming a path under a build script's `out/` folder,
and fails the same way again,
is repaired by deleting that unit's `fingerprint/` folder and building once more.
Say in the report that it happened and in which tree.

## What another program prints

- A constant,
  fixture or test string that stands for another program's output
  (an error message,
  a status line,
  an API response,
  a log line,
  a command's output) is copied from a real capture or built the way the producer's source builds it,
  and the line beside it says which:
  the capture's file path,
  or the producer's installed `path:line`.
  A stand-in written by hand says it is a stand-in where it is defined,
  and no claim about real behaviour rests on it.
  A string that stands for no program's output at all
  (a boundary input such as a token count that happens to hold a status) stays made up,
  and says so where it is defined beside the boundary it tests.
  On 2026-11-18 a writer's tests used refusal messages no installed Pi adapter produces,
  its README claimed on their strength that a real OpenAI refusal would hand off,
  and its review found the adapter's own form (`OpenAI API error (429): ...`,
  built by `formatProviderError` in `@earendil-works/pi-ai`) was not recognised.
- A review checks each such constant against its producer
  (the installed source or a real capture) and reports each one that has neither,
  and each claim about real behaviour that rests only on a stand-in.
  Captured forms exist on this machine:
  a run's `modelError` in `summary.json`,
  Pi's own `auto_retry_end` line with its `finalError` in the same run's `feed.jsonl`,
  and the producer's own source at the line that writes the text.

## Where the run works

The working folder is the worktree the run was started in.
Run every command and make every edit inside it.
The main checkout (the repository path without `.claude/worktrees`) is read-only for the run:
an edit left there blocks merges for everyone,
and a build or test run there does not test the run's code.
Since 2026-11-27 a run started in a worktree has such an edit refused:
the driver answers an `edit` or `write` call that names the main checkout with the worktree's copy of that path
(issue 6636;
`package/pi-shared/subagent-driver/README.md`,
"The main checkout is read-only for a run").
A `bash` call is read too:
a redirect,
a `cp`,
an `mv`,
a `tee`,
a `touch`,
an in-place `sed`,
a `git -C` that changes the checkout,
or a write reached after a change into the checkout,
which is refused the same way,
while a command that only reads the checkout stays allowed
(issue 6378;
`package/pi-shared/subagent-driver/README.md`,
"A shell command that writes the main checkout").
What that reading still lets through is named there,
and the unit's read-only checkout refuses those writes by the operating system anyway;
a run keeps to the worktree by its own discipline beside both.
Where a brief says a file is on `main`,
read the worktree's copy:
the worktree was made from `main`,
and an edit lands on whichever copy the run opened,
as rounds of 2026-11-27 found (issue 6636).

That read-only rule is not only written here:
the unit a run runs in is started with the main checkout mounted read-only,
and everything under it is refused by the operating system,
except the folders a run must write.
A write a run makes there ends at once with `Read-only file system`,
and the agent sees that message and the path it named.
A write to the checkout's `HEAD` or its index ends with `Device or resource busy` instead,
because those two are single-file mounts,
and a rename or a delete of either ends the same way.
A command that was only meant to read a path a brief named writes nothing,
and a brief that names a main-checkout path to read does not let the same path be written.

What stays writable,
so the work still gets done:

- the run's own worktree;
- the Git directories its commits and its pushes write:
  the worktree's own Git directory,
the one every worktree of the repository shares,
  and its configuration,
which `git push -u` and `git branch --set-upstream-to` record an upstream in;
- the checkout's `.cache`,
  which this repository's tools install their launchers and guards into;
- the run's own folder,
  and its scratch under `${HOME}/temp/agent`.

A run started with `--branch=none`,
which works in the checkout itself rather than in a worktree,
gets no writable worktree and no writable Git folder:
it can read the checkout and run its tools,
and it cannot change a file of it,
except the checkout's `.cache`,
which stays writable in that mode too.

What the read-only mount does not cover,
measured on 2026-11-16,
so that nobody plans work on the strength of it:

- A run with a worktree can move or delete any branch of its repository,
  and can write at the root of the shared Git directory
  (`index.lock`,
`MERGE_HEAD`,
`refs/replace/<sha>`,
`objects/info/alternates`,
`logs/HEAD`).
  A branch,
a `git push -u` and a `git branch -f` are yours to use;
  moving another branch is not what a brief should ask for.
- A run can add settings to its repository's configuration,
  so a later `git` in that repository may run a file monitor it named.
- A run can ask the user manager for a transient unit
  (`systemd-run --user --unit=<name> …`),
  and that unit is not confined:
  it can write the main checkout.
  A `--scope` stays confined,
which is what a long command of a brief should use.
- `podman` works,
  through a program the run's unit has first on its `PATH`:
  it hands the command to a service of the account's manager,
  which is outside the unit's namespace and mounts,
  and the container runs there with the arguments exactly as written.
  What that costs:
  the container is **outside the confinement**,
  so it can mount the main checkout writable and write it,
  and it reads the manager's environment rather than the run's.
  A container is also not in the run's unit:
  it outlives the unit being stopped or killed,
  and the launcher removes what a run left,
  by the label its containers carry,
  once the run's unit has ended.
- `link()` and `rename()` between two writable folders,
or between one and anywhere else,
  end `EXDEV`;
  copy instead (`cp`,
`mv`),
which works.

## Committing

Stay on the branch that is checked out in the worktree.
Commit the run's own work there with explicit paths,
as `AGENTS.md` says,
naming every new file,
and commit often:
a failing test may be committed before its fix.
Do not merge into `main`;
the coordinating agent merges the branch after the run ends.
A task that needs a second branch makes it with `git switch --create <name> --no-track <start>`.
The habit stays now that the push after a commit refuses what such a branch used to send:
a branch made from `origin/main` without `--no-track` takes `main` as its upstream,
and the wrapper refuses that push as Git's own default does
(`package/git-policy/cli/README.md`,
"a branch whose upstream has another name is not pushed").
A wrapper older than that release still pushes such a branch to `main`,
so its first commit lands there with no merge,
which is what a round of 2026-11-28 did at `55acf10414`,
and on a newer wrapper the same branch meets a note that names both commands instead:
nothing is sent,
the commit stays local,
and the round pushes the branch under its own name.
Before the first commit on any branch other than the one the worktree came with,
`git rev-parse --abbrev-ref @{upstream}` either fails or names that same branch on the remote.
Quote each new test's failing output in the report.

Nothing a run commits holds an identifier of the machine it ran on:
its host name,
its `/etc/machine-id`,
a boot id of it (`/proc/sys/kernel/random/boot_id`,
the `boot=` field of its journal),
an address of it,
or a hardware address.
Read a journal with `--no-hostname` or `--output=cat`,
write `<host name>`,
`<machine id>` and `<boot id>` where a line kept as evidence held one,
and give a test that needs a boot id a made-up one.
A guest that no longer exists is another matter:
its boot ids and unit invocation ids may stand.
On 2026-11-30 nine files on `main` were found to hold this workstation's host name,
machine id and boot id,
committed between 2026-11-18 and 2026-11-29,
five of them tests that used the boot id of the day as their fixture.

A branch that adds a workspace package (a new `package.json` under `package/`),
or changes the dependencies a `package.json` names,
regenerates `pnpm-lock.yaml` with `mise exec -- pnpm install --lockfile-only` from the worktree's root
and commits the lock in that same branch.
Every workflow on `main` installs with `--frozen-lockfile`,
and one package with no entry in the lock fails all of them
(`doc/troubleshooting/pnpm-frozen-install-validation-drift.md`).
On 2026-11-30 a merged plugin package without its entry stopped two release dry runs with
`ERR_PNPM_PACKAGE_MANAGER_NO_IMPORTER`.
Read the lock's diff before you commit it:
it holds your package's entry and what your manifest change asks for,
and anything else in it is named in your report.

A commit is public the moment it is pushed,
and a push follows every commit here,
so nothing a run commits lists what the home folder holds beside this project.
A listing kept as evidence (`du`,
`find`,
`ls`,
`tree`,
a snapshot's contents) holds only rows under the checkout and under `~/temp/agent`;
everything else of the home folder is one row,
"the other folders of the home folder",
with their count and their total.
Filter the listing when it is written,
never afterwards,
and say in the file's first line or its README what was left out:
a file once pushed stays in the public history,
whatever a later commit removes.
On 2026-11-30 a round committed two listings of the whole home folder to depth three as evidence,
names and sizes of folders that had nothing to do with its task,
after its brief had told it not to;
they were reduced on `main` an hour later and are still in the history
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The home folder listings that reached the public history").

## The final report

Give each change,
each commit hash,
what was run and its results,
each disagreement with the brief's reading,
and anything that could not be done.
Mark each claim about behaviour,
in the report and in any README or document the run writes,
with what it rests on:
a real invocation,
the producer's source,
or a stand-in.
A run cannot ask questions while it works,
so open questions go in the report.
Mark the report,
and any document the run writes,
unapproved and non-final,
saying what was done and checked and what is open
(`AGENTS.md` rule `SGO`).

## Nothing shows on the desktop

Start a program that opens a window only in its own headless mode,
or inside `~/Monochromatic/.cache/toolchain-bin/monochromatic-nested-wayland-session --headless`.
Probe a CLI that can launch a terminal or a browser only with a disposable `HOME` and a `PATH` without `terminal-exec`.
Desktop notifications are the exception and are wanted:
never disable,
silence or work around the Pi plugin that sends one when an agent settles
(`package/pi-plugin/agent-settled-notification`).

[oxlint-rules-uses-symlink-walk]: ../../../../doc/troubleshooting/oxlint-rules-walks-uses-symlinks-before-listing-rules.md
