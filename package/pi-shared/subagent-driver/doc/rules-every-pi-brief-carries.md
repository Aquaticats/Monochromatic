# Rules every Pi brief carries

A brief for a Pi run names this file and tells the agent to read it first.
It holds the rules that bind every run on this machine,
so a brief only has to say what its own task needs.
Each rule is the project's own requirement.
History,
owner quotes and incidents behind these rules:
[The history behind the Pi brief rules and the Pi subagent skill](../../../../doc/decision/the-history-behind-the-pi-brief-rules-and-the-pi-subagent-skill.md).

## Rules that bind the run

- Rule `ATH`:
  scratch goes in `${HOME}/temp/agent`,
  never `/tmp`.
- One scratch folder per run,
  `${HOME}/temp/agent/<the run's name>-scratch`,
  holds everything written outside the worktree.
  It is deleted when the run ends except its `keep/` subfolder,
  and all of `~/temp` expires a day after its last change,
  `keep/` included (`SXD`).
  Lasting findings go into the branch's records (package docs,
  a test,
  commit message);
  no document cites a scratch path as evidence.
  Put the report,
  logs and measurements a reader needs in `keep/`,
  and nothing a build or clone recreates.
  The clearing keeps a file the report names by its path relative to the scratch folder;
  the rest outside `keep/` goes.
- A failed test,
  check or measurement keeps its whole output in `keep/` under a name of its own,
  written once;
  a later run uses another name and never overwrites it,
  and a report naming a failure names that file.
  Name every folder inside it for what it holds.
  Reuse one fixture repository,
  or `cp --reflink=always` it,
  instead of a full copy each round.
- Never generate synthetic host load:
  no `stress-ng`,
  busy loops,
  `--stress-count` or repeated full test runs;
  cap the test's own container (`--cpus` sized to the test).
  Show a rare failure or a fix with a few runs of each arm;
  when too rare,
  find a run shape that makes it common (trace,
  narrower union,
  planted delay).
- Run every non-trivial command in its own cgroup (`RXI`);
  pass `--slice=agent-work.slice` to every `systemd-run --user` scope or service,
  or it lands in `app.slice` outside the count.
- To end a runaway scope or unit your run started,
  run `systemctl --user kill --signal=SIGKILL <unit>`:
  it signals the whole control group rather than processes found one by one.
- A `systemd-run` command loses every `${NAME}` before the shell reads it and `$$` arrives as `$`:
  pass `--expand-environment=no` to a `--scope` run or give the script as a file.
  Read status through `$?` or `pipefail`,
  never `${PIPESTATUS[0]}`.
- Write every deletion path literally:
  no variable or substitution in `rm`,
  `rmdir`,
  `unlink`,
  `shred`,
  `find -delete`,
  nor in a script the run writes and runs;
  a glob or `~` is allowed.
  A hook refuses the rest.
- Before the first edit of code,
  read whole the skill for its language
  (`dum-dum-non-ts` for non-TypeScript,
  `testing-practices` for TypeScript tests) and the package's own guide where one exists,
  on `main` (git wrapper:
  `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`).
- Write no test that only compares the wording of a page,
  a sample,
  a manifest or a workflow file:
  it finds no fault of a program and fails at the next good edit.
  Show the mend of a page by its lines before and after,
  and that each path it names exists.
- A probe that mounts anything,
  FUSE above all,
  runs in a private mount namespace
  (`unshare --user --map-root-user --mount --propagation private`);
  one that stops a filesystem server runs from a process that can be killed,
  under a deadline around the mount's life.
- Never start a service manager on this machine (`systemd --user`,
  `/usr/lib/systemd/systemd` in any mode),
  even under `timeout` or in a scope,
  and never request a well-known name on this machine's session bus.
  A test or probe needing a manager runs in a container (`podman run` with `--cpus`,
  `--memory`,
  `--pids-limit`) or a throwaway VM (`mvm`).
  A private `dbus-daemon` on a socket under the run's `$TMPDIR` with `DBUS_SESSION_BUS_ADDRESS` pointed at it is fine;
  a socket under `$TMPDIR` fits a socket path,
  the run folder does not.
- Never ask the system service manager to act:
  no `systemctl` verb that changes or signals a unit unless it carries `--user` and names a unit the run started;
  no call on the system bus,
  no `pkexec` or `run0`,
  and `--no-ask-password` on every `systemctl`.
  A request needing authorization puts a password dialog on the desktop and waits;
  take its answer from source or measure it in a guest.
- Write a program's name once and return a refusal instead of repeating the call.
  A manager's refusal is reported and returned,
  never retried;
  the program name stands once before its own words.
  The driver's guard refuses such a call first on every run's `PATH`.
- Never end this machine:
  no `reboot`,
  `poweroff`,
  `halt`,
  `shutdown`,
  or power verb of `systemctl`.
  The driver's guard refuses those four names first on every run's `PATH` and any `systemd-run` whose command word is one.
  Name a machine needing restart or power-off in the report;
  the owner decides.
- A change to this host is the coordinating session's,
  never a run's:
  no `sudo`,
  no ZFS-changing command,
  no test or probe on the host opening `/dev/zfs`.
  ZFS work runs on a file-backed pool inside a guest of the run's own;
  name a needed host change in the report.
- A guest runs only through `mvm`;
  destroy its guests through `mvm` when done.
  Never run a bare `virsh`,
  never stop `mvm-libvirt-session.service`,
  and never run anything inside a guest the run did not create.
- A version with a guard,
  a check or a condition taken out or turned round,
  such as one that shows a control red,
  is made only inside a rented machine or a container.
  Never save it in a worktree whose program anything runs for real:
  on 2026-12-26 such a version of `mvm` ended at least seven machines of other live runs in ten minutes.
  Send the change along as a patch step of the rented command,
  before its tests start.
- Never make a machine on OVH.
  A rented machine is Beam's (`mvm --backend beam`,
  or `beam`),
  spot first.
  What Beam cannot do runs in a guest on this machine (`mvm --backend libvirt`) or is named in the report as not run.
- `mvm destroy` answers done only after it has seen the machine gone;
  a destroy that could not see that says so in a line,
  ends nonzero and names its own command.
  Run that command until a destroy answers done.
- A branch that rented a machine is scanned as a step of its round;
  it may hold no label of a live machine,
  and no address,
  provider identifier,
  project,
  account or key.
  While a machine of the round stands,
  its label goes into no committed file,
  no commit message and no issue,
  and evidence and messages name the round's prefix and no label (a placeholder is the round's choice).
  The label may be written once `mvm destroy` has answered done and a listing of the round's prefix names no machine,
  which the session reads before merging it;
  a label such a listing still holds comes out before the branch is merged.
  That order keeps a live label out of a pushed commit:
  a commit is public when pushed,
  and a push follows every commit.
  The scan a round runs as its own step is the one before its branch is merged,
  and the merging session scans again.
  Run `pants --no-pantsd run //package/mvm/cli:run -- scan-a-branch --base origin/main --live-listing <a file that names no machine>`
  and mend what it names by file and line;
  it prints a place and a class and never the matched value,
  so its log may be committed.
  The listing is the provider's own,
  answered at that moment;
  a file the round writes itself is not that listing,
  and no command a round may call makes one
  (the scan asks a backend's own `list`,
  which the frames forbid a round).
  A round that can reach no such listing says the live-label class is unverified,
  names the session's scan before the merge as the step that decides it,
  and reads no clean line of its own.
  A finding in a message already pushed means rewriting the branch,
  not editing a file.
  The scan reads the branch's whole tree:
  evidence naming your own machine is named while that machine stands,
  and goes quiet once it is destroyed.
  Commit no listing of rented machines,
  own or another's;
  a count of the machines the round destroyed stands in its place.
  Give every machine a name no round has used before.
- A round that changes the Git wrapper's crate runs its check,
  clippy and tests on a rented machine
  and compiles nothing of that crate on the workstation;
  the brief gives the round its machine prefix.
  Commands and what cannot run there are in `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  "One round's check,
  clippy and tests run on a rented machine".
- AppArmor enforces on this machine.
  An unexpected permission error goes into the report with the command,
  its exact error and the time;
  do not route around it by moving the work to another path or tool;
  the coordinating session widens the profile;
  go on with other work meanwhile.
- Before the run ends,
  stop every process and `systemd-run` unit it started
  (check `ps` and `systemctl --user list-units`),
  and say in the report that none is left (`NLD`).
- Send a signal only to a process your run started,
  named by a process number your own command got back when it started it;
  never a number from `$PPID`,
  a parent's record or a file.
  A probe that stops or kills "its parent" starts that parent itself and signals the number it was given,
  or runs in its own process namespace (`unshare --user --map-root-user --pid --fork --mount-proc`,
  or a container).
- A fixture's own `HOME` and `XDG_RUNTIME_DIR` do not keep a program off this machine's session bus:
  `DBUS_SESSION_BUS_ADDRESS` is inherited and still names it.
  Unset it,
  or point it at a private `dbus-daemon` of the run's own,
  for every command running a wrapper,
  a service or a program that asks a service manager for something.
- A program built in a worktree cannot open connections to outside hosts on this machine:
  OpenSnitch refuses an unruled program with `ECONNABORTED` and keeps a rejecting rule for its path.
  `curl`,
  `node`,
  `python3`,
  `cargo` and installed tools are allowed.
  A test or probe takes what it needs from disk or from a server it starts itself;
  say in the report where a network path was left unrun for this reason.
  The firewall and its rules are not a run's to change.
- The run has its own Git worktree and branch.
  Other agents work in other worktrees,
  and the main checkout holds other sessions' uncommitted changes:
  never restore,
  stash,
  reset or revert anyone else's work;
  edit only the files the task needs.
  Do not run `pnpm install` in the worktree (it relinks copied `node_modules`;
  the launcher installs nothing).
  If a link leads nowhere and a command ends `Cannot find module` with a path holding `.local/share/pnpm/store`,
  run `pnpm install --offline --frozen-lockfile` once from the worktree root (the one exception);
  rewrite no link by hand.
  Name a missing build input in the report.
- When a tool the worktree's `chromapm.lock.json` names is missing,
  `pants --no-pantsd run //:chromapm.install` in the run's own worktree puts it there beside the versions other worktrees use.
  Never run `chromapm:update`,
  nor any machine-wide `chromapm` task (`:global`,
  `--global`).
  If still missing,
  write the exact error into the report and run what can run without it.
- Call Git as plain `git`,
  never `/usr/bin/git` (an absolute path skips guards against discarding work).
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
  a credential file (`~/.bashrc`,
  `~/.pi/agent/models.json`,
  `~/.pi/agent/auth.json`,
  decrypted `.env.local.json`),
  or another process's environment
  (`/proc/<pid>/environ`,
  `ps e`,
  `ps -E`).
  To learn one variable,
  name it (`printenv CARGO_TARGET_DIR`).
  Never open a saved Claude Code or Pi session;
  the ban stands,
  and masking below is not its only guard.
- Never list Git's configuration (`git config --list`,
  `git config --get-regexp`,
  with or without `--name-only`,
  even piped) or print a repository's `config` file;
  it can hold an address with a token,
  and a `git-lfs` key's name carries that address.
  To learn one setting,
  ask by name (`git config --get push.default`);
  never ask for a key whose value is an address (`lfs.url`,
  a remote's `url` or `pushurl`):
  ask for a count (`git config --get-all lfs.url | wc --lines`).
- A run that cannot read a place holding a credential does not start:
  an unreadable store,
  an unreadable Pi file,
  a start-up file whose credential line the driver cannot read exactly,
  or an age identity the machine declares and this code cannot read.
  "Not there" and "could not be read" are told apart by the operating system's own answer alone;
  a folder that denies the way is a stop,
  never "nothing there",
  and the message names the file and,
  for a start-up file,
  the line.
- A run resuming a session masks it into a copy first and resumes that copy;
  the given session file is left exactly as it was (the old file keeps whatever it holds;
  nothing of it reaches a request).
  A free-form Pi argument that names or resumes a session is refused;
  only the driver's own `--session` is masked before start.
- A run's Pi masks these values (the driver reads them once in its own process and never writes them anywhere):
  every value `.env.local.json` declares,
  the provider keys of Pi's `~/.pi/agent/auth.json` and `models.json`,
  a token an exported shell start-up file sets in bash (`~/.bashrc`,
  `~/.bash_profile`,
  `~/.profile`),
  zsh (`~/.zshrc`,
  `~/.zshenv`,
  `~/.zprofile`,
  under `ZDOTDIR` when set),
  fish (`config.fish`,
  `conf.d/*.fish`,
  `fish_variables`,
  under `XDG_CONFIG_HOME`),
  or a PowerShell 7 profile (`profile.ps1`,
  `Microsoft.PowerShell_profile.ps1`,
  under `XDG_CONFIG_HOME`),
  the age key that decrypts the store,
  and a credential-named variable of the driver's own environment.
  Each is replaced in every tool result,
  every message Pi keeps in its session,
  the whole transcript before every model request,
  the run's feed,
  its summary,
  Pi's standard error,
  and the session file once the run is over,
  by a marker naming its source,
  as `[masked secret value of MISE_GITHUB_TOKEN]`.
  A marker means the value was there and was taken out:
  read the name and go on.
  Masked are the value alone and its JSON-escaped,
  percent-encoded and base64 forms;
  other encodings are not masked,
  so the ban above is unchanged.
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
  ask cargo with `--message-format=json` where a build put its output.
- Count,
  size or time a thing only when the brief asks for that number or the number decides the next step;
  a report needs no count of files,
  lines or errors to show work is done.
  Leave out a number nobody asked for,
  and its measurement with it.
- Never walk `~/.cargo/build`,
  or a folder holding it such as `~/.cargo`:
  no `find`,
  `du`,
  `ls --recursive`,
  `rg` or `fd` over it for any purpose.
  Its size is `df --human-readable ~/.cargo/build`.
- Never walk `~/.local/share/containers`,
  or a folder holding it such as `~/.local`:
  name the folder the program installs into (`~/.local/bin`,
  `~/.local/lib`,
  `~/.local/share/<program>`) or ask the program where it is.
  A dependency's source is under `~/.cargo/registry/src/`,
  and `cargo metadata --format-version=1 --locked --offline` gives each one's `manifest_path`.
- Never search this repository with a command that follows links:
  no `grep -R`,
  `rg --follow`,
  `fd --follow`,
  `find -L`,
  and no `**` of Python's `glob.glob` over a package,
  which follows the links of `node_modules` in circles
  (an agent lost twenty minutes to it on 2026-12-17;
  `pathlib` does not follow them);
  use `rg`,
  or take the files from `rg --files`.
  `oxlint` follows links too,
  and only the file `.eslintignore` at the top of the repository keeps it out of the `uses/` folders:
  in a worktree that does not have that file yet,
  merge `main` before you start `oxlint` without a path.
- Never ask every worktree or every branch the same question.
  There are hundreds of worktrees and thousands of branches here,
  and `git status` or `git diff` in each keeps the disk busy for half an hour
  (an agent did both on 2026-12-17).
  Who else is at work in a package is one question to `main`:
  `git log --since=2.days --format='%h %an %s' main -- <package>`.
- Never search with `git grep` and a pattern holding `.*`;
  some tracked pages hold one twenty-million-character line.
  Use `rg`,
  or `git grep --fixed-strings` when reading a revision.
- Wait for the run of a push to `main` that covers a commit with
  `node package/pi-shared/subagent-driver/src/wait-for-a-github-run.ts --commit=<hash> --deadline-seconds=<n>`,
  started in the main checkout:
  it passes over a run a newer push replaced before any job started,
  and waits for the next run whose commit contains the asked one.
  Wait for a run whose number is known with the same command and `--run=<id>` instead.
  Both read the one list a single program keeps for everybody and ask GitHub nothing.
  They end `0` when the run succeeded and `1` when it did not.
  Never `gh run watch`,
  and never a loop that asks GitHub:
  every session and agent shares the account's calls of an hour.
- The driver keeps the run while it can see work the agent left running,
  and sends the agent back to read the result when it ends.
  The default idle window is `0`:
  when Pi has settled and nothing else holds the run,
  the driver does not wait for a new steering message.
  If the next step needs a result from work the driver cannot detect,
  run that work as a foreground command with a bound of its own.
- Long or background work starts through the `process` tool (what the driver reads first);
  when it needs its own limits,
  `systemd-run --user --scope ...` wraps it without leaving the run's process tree.
  A background `systemd-run --scope` whose caller exits belongs to the service manager and keeps no run open;
  a `systemd-run --user --unit=<name>` service leaves the tree at once,
  and the driver waits for it only while the tool's last answer still calls its client running.
- A wrapper built from a branch older than commit `afc0545123`
  (fixed in installed release 0.6.1-alpha.15 and on main since that commit)
  reads every process's descriptor record when finding a file's holder,
  which can cost hundreds of megabytes and minutes.
  A scope or container running such a wrapper gets a memory cap of at least 4G
  until `git merge-base --is-ancestor afc0545123 HEAD` answers;
  the installed wrapper needs no cap;
  remove this when no branch in work is older.
  Never read `/proc/<pid>/fdinfo/<n>` of a process you did not start.
- Bound every journal read:
  `journalctl` gets `--since` and `--lines`,
  and one unit instead of a pattern where the unit is known;
  save what a read gave to a scratch file and work from the file.
- Do not edit `doc/decision/`,
  unless the brief names the file as its task,
  nor anything `file-enforcer` generates.
- Nothing may wait forever,
  including the run's own commands:
  run every probe and test harness under `timeout`,
  and give each step inside it a deadline.
- Do not publish a release or dispatch a workflow;
  if one should be run,
  say which in the report.
- Windows and macOS are out of scope,
  and mutation campaigns are paused:
  run none.

### A scope that builds or tests Rust needs room for the linker's threads

`TasksMax` counts threads as well as processes.
A scope that runs `cargo build`,
`cargo test` or `cargo nextest` takes a `TasksMax` of at least 1,024 on this machine,
and a failure naming a thread or process that could not be created is read as the cap first.

### No cleanup deletes build files by age, and a tree that cannot find a generated file is repaired

No cleanup deletes build files by age.
Any deletion inside a build folder can leave this state:
a build that fails with `couldn't find file` naming a path under a build script's `out/` folder,
and fails the same way again,
is repaired by deleting that unit's `fingerprint/` folder and building once more.
Say in the report that it happened and in which tree.

## Running heavy work on Beam

When a build or test command would take more than about a minute locally,
run it on Beam with `--prefix` words that say the work,
such as `fix-lint` or `tests-mvm-cli`:

```sh
mvm --backend beam run-commit --prefix <words that say the work> -- <command>
```

A machine's name in the listing and in a provider's console shows those words,
so a reader sees what the machine is for;
the round's two letters still work when a round needs one prefix across machines.

The command runs only on a pushed commit and refuses a dirty worktree.
A first run of a worktree template costs about 160 to 170 s for toolchain and workspace preparation;
later runs of that template cost about 40 to 55 s of machine,
template and teardown overhead
(measured on 2026-12-17 for one TypeScript and one Rust package).
Work that is faster locally stays local.

A task that builds or tests more than twice keeps one machine for all its runs.
Start it in the background,
in its own shell:

```sh
mvm --backend gcloud run-commit --no-spot --name <words that say the work> --needs npm --as-normal-user -- 'echo ready; sleep 10800'
```

Once it prints `ready`,
each run is an `exec` with the name from its line `mvm: ran <name> on the gcloud provider`.
It starts in the checkout,
with the run's account and tools:

```sh
mvm --backend gcloud exec <name> -- 'git fetch --quiet --depth 1 origin <pushed commit> && git checkout --quiet --force --detach <pushed commit> && <command>'
```

Keep `--depth 1`:
without it the machine fetches the whole history.
One command at a time in this checkout.
As soon as the task needs it no more:
`mvm --backend gcloud destroy <name>`;
it ends by itself when the `sleep` does.
`--needs` takes one word and is given once for each need.
Measured on 2027-01-01 with the tests of `package/mvm/cli-rust` on 16 processors:
120 s until the machine was ready,
95 s for the first run,
60 s for each further run,
and about 40 s more for a newer commit.
The check that decides whether something lands runs on a fresh machine.

## What another program prints

- A constant,
  fixture or test string standing for another program's output
  (error message,
  status line,
  API response,
  log line,
  command output) is copied from a real capture or built the way the producer's source builds it,
  and the line beside it says which:
  the capture's file path,
  or the producer's installed `path:line`.
  A hand-written stand-in says it is a stand-in where defined,
  and no claim about real behaviour rests on it.
  A string standing for no program's output at all
  (a boundary input such as a token count that happens to hold a status)
  stays made up and says so where defined beside the boundary it tests.
- A review checks each such constant against its producer (installed source or a real capture),
  and reports each one that has neither,
  and each claim about real behaviour resting only on a stand-in.
  Captured forms exist on this machine:
  a run's `modelError` in `summary.json`,
  Pi's own `auto_retry_end` line with its `finalError` in the same run's `feed.jsonl`,
  and the producer's own source at the line that writes the text.

## Where the run works

- The working folder is the worktree the run started in:
  run every command and make every edit inside it.
  The main checkout is read-only for the run:
  an edit left there blocks merges,
  and a build or test there does not test the run's code.
  A run started in a worktree has an `edit` or `write` naming the main checkout refused,
  answering with the worktree's copy of that path.
  A `bash` call is read too:
  a redirect,
  `cp`,
  `mv`,
  `tee`,
  `touch`,
  in-place `sed`,
  a `git -C` that changes the checkout,
  or a write reached after a change into the checkout is refused the same way,
  while a read-only command stays allowed.
  Keep to the worktree by discipline beside that reading and the operating system's mount.
  Where a brief says a file is on `main`,
  read the worktree's copy.
- The unit a run runs in starts with the main checkout mounted read-only,
  everything under it refused by the operating system except the writable folders.
  A write there ends `Read-only file system`;
  a write to the checkout's `HEAD` or index ends `Device or resource busy` (single-file mounts),
  as do rename and delete of either.
  A brief naming a main-checkout path to read does not allow the same path to be written.
- Writable:
  the run's own worktree;
  the Git directories its commits and pushes write (the worktree's own Git directory,
  the one every worktree shares,
  and its configuration,
  where `git push -u` and `git branch --set-upstream-to` record an upstream);
  the checkout's `.cache`,
  where tools install launchers and guards;
  the run's own folder and its scratch under `${HOME}/temp/agent`.
  A run started with `--branch=none` gets no writable worktree and no writable Git folder:
  it can read the checkout and run its tools,
  and cannot change a file of it except the checkout's `.cache`.
- What the read-only mount does not cover:
  a run with a worktree can move or delete any branch of its repository and write the shared Git directory's root
  (`index.lock`,
  `MERGE_HEAD`,
  `refs/replace/<sha>`,
  `objects/info/alternates`,
  `logs/HEAD`):
  a branch,
  `git push -u` and `git branch -f` are yours to use,
  but moving another branch is not;
  a run can add settings to repository configuration,
  so a later `git` may run a file monitor it named;
  a run can ask the user manager for a transient unit (`systemd-run --user --unit=<name> …`),
  which is not confined and can write the main checkout (a `--scope` stays confined,
  which a long command should use);
  `podman` works through a program first on the run's `PATH`,
  handing the command to a service of the account's manager outside the unit's namespace and mounts,
  so the container is outside confinement,
  can mount the main checkout writable,
  reads the manager's environment not the run's,
  outlives the stopped or killed unit,
  and the launcher removes left containers by their label once the run's unit has ended;
  `podman system migrate`,
  `podman system reset`,
  `podman system prune` and the stop or removal of a container a run did not start are not the run's to use,
  because the list of containers belongs to the whole account and other runs work in theirs,
  and where `podman` does not see the worktree that check did not run,
  which the report says in these words
  (`doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`);
  `link()` and `rename()` between two writable folders or between one and anywhere else end `EXDEV`;
  copy instead (`cp`,
  `mv`).

## Committing

- Stay on the branch checked out in the worktree.
  Commit the run's own work there with explicit paths,
  naming every new file,
  and commit often;
  a failing test may be committed before its fix.
  Do not merge into `main`;
  the coordinating agent merges the branch after the run ends.
  A task needing a second branch makes it with `git switch --create <name> --no-track <start>`.
  A branch made from `origin/main` without `--no-track` takes `main` as upstream and the wrapper refuses that push;
  an older wrapper still pushes it to `main`.
  Quote each new test's failing output in the report.
- Before the last push,
  run `pants --no-pantsd export-codegen //:check.files` in the worktree and fix what it names.
  It runs `file-enforcer`'s repository rules (the Rust dependency catalog among them),
  which no package's own checks cover;
  the landing runs it only after the merge,
  and once it is red there every later landing reads red too:
  on 2026-12-19 a crate's dependency on itself landed and `file-enforcer` refused it on `main`.
- Before the first commit on any branch other than the one the worktree came with,
  `git rev-parse --abbrev-ref @{upstream}` either fails or names that same branch on the remote.
- Nothing a run commits holds an identifier of the machine it ran on:
  host name,
  `/etc/machine-id`,
  a boot id of it (`/proc/sys/kernel/random/boot_id`,
  the `boot=` field of its journal),
  an address,
  or a hardware address.
  Read a journal with `--no-hostname` or `--output=cat`;
  write `<host name>`,
  `<machine id>`,
  `<boot id>` where kept evidence held one;
  give a test needing a boot id a made-up one.
  A guest that no longer exists is another matter:
  its boot ids and unit invocation ids may stand.
- A branch that adds a workspace package (a new `package.json` under `package/`)
  or changes the dependencies a `package.json` names regenerates `pnpm-lock.yaml`
  with `pnpm install --lockfile-only` from the worktree's root,
  and commits the lock in that same branch.
  Every workflow on `main` installs with `--frozen-lockfile`,
  and a package with no lock entry fails all of them.
  Read the lock's diff before committing:
  it holds your package's entry and what the manifest change asks for;
  anything else is named in the report.
- A commit is public the moment it is pushed,
  and a push follows every commit here,
  so nothing a run commits lists what the home folder holds beside this project.
  A listing kept as evidence (`du`,
  `find`,
  `ls`,
  `tree`,
  snapshot contents) holds only rows under the checkout and under `~/temp/agent`;
  everything else of the home folder is one row,
  "the other folders of the home folder",
  with its count and total.
  Filter it when written,
  never afterwards,
  and say in the file's first line or its README what was left out.

## Before the final report of a branch that is to land

- Commit,
  merge `origin/main` into the branch,
  and run this once:

  ```sh
  # from the top of the worktree; it chooses the checks by the files the branch touches and takes one to two minutes
  node package/monorepo-task/core-exec/src/quick-checks-before-main.ts
  ```

  A landing runs the same program and refuses a branch it finds red.
- Run every test and every lint task of each package the branch changes a file of,
  also when a file was only moved or now reads a function from elsewhere:
  `pants --no-pantsd export-codegen //package/<path>:test.unit`,
  or `:test` for a Rust package,
  and each `lint` target its `BUILD` names,
  for a Rust package above all `:lint.clippy`.
  The program does not run them,
  and neither does a landing.
  A suite over five minutes goes to a rented machine with `mvm`.
- A new package has to be entered in several lists
  (the package server's configuration,
  speed tests,
  files that name a container program,
  and others).
  The program names each list a branch forgot and how to write it.
- Repair what your branch makes red.
  What is red on `main` as well stays as it is;
  name it in the report.

## The final report

- Give each change,
  each commit hash,
  what was run and its results,
  each disagreement with the brief's reading,
  and anything that could not be done.
- Mark each claim about behaviour,
  in the report and in any README or document the run writes,
  with what it rests on:
  a real invocation,
  the producer's source,
  or a stand-in.
- A run cannot ask questions while it works,
  so open questions go in the report.
- Mark the report,
  and any document the run writes,
  unapproved and non-final,
  saying what was done and checked and what is open (`SGO`).

## Nothing shows on the desktop

The driver removes `DISPLAY`,
`WAYLAND_DISPLAY` and `XAUTHORITY` from the environment it starts Pi with
(`package/pi-shared/subagent-driver/src/environment-without-credentials.ts`),
so neither Pi nor anything it starts can reach the owner's desktop.
`DBUS_SESSION_BUS_ADDRESS` stays,
because the settled-agent notification goes over the session bus.
Start a program that opens a window only in its own headless mode,
or inside `~/Monochromatic/.cache/chromapm-bin/monochromatic-nested-wayland-session --headless`,
which makes its own display.
Never start `kwin_wayland` by hand in the owner's home,
also not with `--virtual`:
it writes into the `kwinrc` it finds,
such as the scale of every X program,
and the owner's desktop reads that file.
A test gets its KWin from `package/hidden-kwin-session/starting-a-program-in-a-test-rust`,
which gives it a home of its own.
A quick probe sets `HOME`,
`XDG_CONFIG_HOME` and `XDG_RUNTIME_DIR` to empty scratch folders first;
so does a probe of any other part of a desktop that keeps settings.
Nothing is heard on the owner's loudspeaker either:
a program under test that plays sound plays at volume 0
or into an output of its own,
and nobody relies on the computer's default output being a silent one.
Leave the owner's outputs,
volumes and streams as they are,
because the sound server remembers a muted program by its name.
Probe a CLI that can launch a terminal or browser only with a disposable `HOME` and a `PATH` without `terminal-exec`.
Desktop notifications are the exception and are wanted:
never disable,
silence or work around the Pi plugin that sends one when an agent settles
(`package/pi-plugin/agent-settled-notification`).
