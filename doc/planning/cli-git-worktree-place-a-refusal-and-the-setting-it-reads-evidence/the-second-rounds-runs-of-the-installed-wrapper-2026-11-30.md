# The second round's runs of the installed wrapper, 2026-11-30

**Non-final,
written by an agent,
unapproved.**
Written from 2026-11-30T14:48:15-05:00 to 2026-11-30T14:53:12-05:00,
in the worktree
`.claude/worktrees/pi-git-policy-cli-the-worktree-place-page-is-revised-against-its-first-gate-read-with-the-refusal-examined-as-a-policy`,
for the revision of the page beside this folder.

The subject is the installed wrapper,
which answers `git --version` with two lines:

```text
git version 2.56.1
monochromatic-git-policy-cli 0.6.1-alpha.57, shadowing git at /usr/bin/git
```

Nothing of the wrapper's crate was compiled,
and no source file of the repository was changed by any run.
Every run used the installed wrapper,
which is what `command -v git` answers with in the run's shell,
`/home/user/Monochromatic/.cache/monochromatic-git-policy-cli-bin/git`.

## The environment every run had

Each run below was one command under

```sh
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  -p MemoryMax=2G -p CPUQuota=200% -p TasksMax=512 -p IOWeight=1 -p RuntimeMaxSec=300 -- \
  bash -c '<the run>'
```

and inside it:

- `HOME=<scratch>/run-home`,
  and `XDG_RUNTIME_DIR=<scratch>/run-runtime`,
  both folders under the run's scratch folder and copies of nothing;
- `unset DBUS_SESSION_BUS_ADDRESS`,
  so no wrapper reached this account's session bus or its commit service;
- `MONOCHROMATIC_VERBOSE=true` for the two adds of run 1,
  so the ladder and the copy print their own lines;
- no `MONOCHROMATIC_VERBOSE` for the other runs,
  whose output is then the wrapper's notices and Git's own.

`<scratch>` is
`/home/user/temp/agent/git-policy-cli-the-worktree-place-page-is-revised-against-its-first-gate-read-with-the-refusal-examined-as-a-policy-scratch`,
which expires with the run.

A commit made through the wrapper in that environment is refused:

```text
This computer cannot start the commit service on demand, so this commit was not made. This account has no user service manager. Turn it on with `loginctl enable-linger` (the system must run systemd), or commit from a system that does.
```

That refusal is what the isolated `HOME` is for.
So both fixtures were made without the commit path,
through `git init`,
`git hash-object -w --stdin`,
`git mktree`,
`git commit-tree`,
and `git update-ref`,
all of them through the installed `git`.
Each fixture holds one commit and one tracked file.

## Run 1: a `--no-worktree-copy` add against a plain one

Fixture:
`<scratch>/fixture/one`,
one commit `c19fd21` on `main`,
and one tracked file `a.txt`.

### 1a, the control: the plain add

```sh
cd -- <scratch>/fixture/one
git worktree add ../outside-a/topicA -b topicA
```

Exit status 0.
`run-1-a-plain-add.log.txt` holds the whole output.
The lines that matter:

```text
[worktreeLadder] <scratch>/fixture/outside-a/topicA: Git checks the worktree out (…; snapshot: Some("… is not a btrfs subvolume"); clone: None)
[worktreeSubvolume] reserved the empty destination <scratch>/fixture/outside-a/topicA
monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because …
monochromatic-git-policy-cli: copied 0 ignored filesystem entries from "<scratch>/fixture/one" into 1 new worktree.
```

So without the control the wrapper read the destination,
planned the ladder,
reserved the destination,
and ran the copy.

### 1b, the subject: the same add with `--no-worktree-copy`

```sh
git worktree add --no-worktree-copy ../outside-b/topicB -b topicB
```

Exit status 0,
and the whole output is `run-1-b-no-worktree-copy-add.log.txt`:

```text
[debug] [2026-11-30T19:48:49.825Z] [monochromatic-git-policy-cli] [typedNetworkCommandRelay] not one of the four typed network commands, so the process replacement it has stays
Preparing worktree (new branch 'topicB')
HEAD is now at c19fd21 one
```

There is no ladder line,
no `worktreeSubvolume` reservation,
and no copy line.
The wrapper forwarded the command,
and the two lines Git printed are Git's own.

What this shows:
the control is recognized in that position,
and with it the wrapper decides nothing about the add beyond the policy pass.
That is the shape of the early return in
`package/git-policy/cli/src/native/invocation/entry_forward_action_planning.rs`,
`if !writes_index && copy_bypassed && !slot_command_the_global_hides`,
which stands above `let creates: bool = creates_worktrees(&command)` in the same file.
An add is not an index writer
(`lock/index_writer_commands.rs`),
and `package/git-policy/cli/src/native/invocation/entry.rs` sets
`copy_bypassed` from `stripped.controls.skip_worktree_copy`.
So a check seated where `creates` is read cannot refuse this add.

### 1c: a policy still decides while the copy is bypassed

```sh
git switch -c topicC                        # exit 1
git switch --no-worktree-copy -c topicC     # exit 1
```

Both printed one JSON line,
identically (`run-1-c-policy-survives-the-control.log.txt`):

```text
{"schemaVersion":1,"sequence":0,"type":"finding","trigger":"pre-forward","policyId":"branch-worktree-only","severity":"error","code":"branch-worktree-only/branch-creation-requires-worktree","message":"monochromatic-git-policy-cli: git switch branch creation is rejected in the current worktree. Use `git worktree add -b <branch> <path> [<start-point>]` so new branch work starts in its own checkout, or pass --no-enforce-worktree-branch to bypass for this invocation.","fix":"none"}
```

What this shows:
the policy pass runs before the forward decision
(`run_policy_pass` at `Trigger::PreForward`,
`invocation/wrapped_command.rs`),
and the wrapper's own controls are stripped before it
(`strip_wrapper_controls`,
`invocation/wrapper_invocation.rs`).
So a policy is not bypassed by `--no-worktree-copy`,
and it does not see the control as an argument.

## Run 2: which settings file an add reads

Fixture:
`<scratch>/fixture/two`,
one commit `ec3717c` on `main`,
and one tracked file `b.txt`.
The fixture's linked worktree is `<scratch>/fixture/two-linked`,
on branch `other`,
made through the wrapper:
`git worktree add ../two-linked -b other`,
exit 0,
`run-2-d-make-linked-worktree.log.txt`.

The settings file written by the runs is `{"worktrees": { "place": ".claude/worktrees" }}`,
a key the schema does not accept,
so a command that reads it exits 2 and names the file.
Both scripts and the whole output are in this folder.

```sh
# in <scratch>/fixture/two, no settings file anywhere
git worktree add ../outside-d/topicE1 -b topicE1
# exit 0

# the invalid file written in the main checkout, then in the main checkout
git worktree add ../outside-d/topicE5a -b topicE5a
# exit 2, and the message names <scratch>/fixture/two/monochromatic-git-policy-cli.config.jsonc

# the main checkout still holding it, the add run in <scratch>/fixture/two-linked
git worktree add ../outside-d/topicE5b -b topicE5b
# exit 0

# the invalid file moved to the linked worktree, the add run there
git worktree add ../outside-d/topicE2a -b topicE2a
# exit 2, and the message names <scratch>/fixture/two-linked/monochromatic-git-policy-cli.config.jsonc

# the linked worktree still holding it, the add run in the main checkout
git worktree add ../outside-d/topicE2b -b topicE2b
# exit 0

# a read-only command in the linked worktree, with its invalid file standing
git status --short
# exit 0, printing only "?? monochromatic-git-policy-cli.config.jsonc"
```

The full output is `run-2-e-which-settings-file-an-add-reads.log.txt`.

What this shows,
for the question the page asks about a place in the settings file:

- an add reads the settings file of the worktree it runs in,
  and not the main checkout's (E5b and E2b);
- a worktree whose own settings file is invalid refuses its own adds,
  and no other worktree's (E2a and E2b);
- a read-only command reads no settings file at all,
  which is the last step here and the second step of run 4.
  So a repository that writes a newer key does not break `status`,
  `log` or `diff`.

## Run 3: a bare repository reads no settings file

```sh
cd -- <scratch>/fixture
git clone --quiet --bare two two-bare.git            # exit 0
cd -- <scratch>/fixture/two-bare.git
# the same invalid settings file written at the bare repository's top level
git worktree add ../outside-d/topicF -b topicF       # exit 0
```

Output in `run-3-f-a-bare-repository-reads-no-settings-file.log.txt`:
Git's own two lines and nothing else.
The invalid file at the bare repository's top level was not read,
and the add succeeded.

What this shows:
a place kept in the settings file is learned from a worktree,
and an add run from a bare repository names none.
So no shape that keeps the place in that file refuses such an add.

## Run 4: an older wrapper meeting a newer settings file

```sh
cd -- <scratch>/fixture/two
# {"policies": {"worktree-place": ["error", {"place": ".claude/worktrees"}]}}
git worktree add ../outside-d/topicG -b topicG        # exit 2
git status --short                                   # exit 0
```

Exit 2,
`run-4-g-an-unknown-policy-id-in-an-older-wrapper.log.txt`:

```text
{"schemaVersion":1,"sequence":0,"type":"engine-failure","code":"config-invalid","message":"…/monochromatic-git-policy-cli.config.jsonc: Unknown policy ID: worktree-place. Shipped policies: require-root, linked-worktree-only, branch-worktree-only, add-explicit, final-newline, markdown/autofix, mono/forbidden-root-context, mono/dependent-version-bump, mono/catalog-specifiers, security/forbidden-strings.","hint":"Hint: if you just edited monochromatic-git-policy-cli.config.jsonc, fix the key the message names or revert the edit; an unknown key, a wrong type or an unknown policy id fails before any policy runs."}
```

What this shows:
a settings file naming a policy id this wrapper does not know costs the same as one naming a key it does not know.
Every command that reads the settings exits 2,
and a read-only command does not,
and the message names the id or the key.
Both shapes the page puts side by side carry that same cost.

## What these runs did not do, and why

- No run of the refusal itself.
  It does not exist in the installed wrapper,
  and nothing here was compiled.
- No run of an add from inside a Git directory,
  or of an add behind a `!` shell alias,
  or with a destination the copy's reading does not answer,
  or with a destination on another dataset.
  The page states each of those from the source it names,
  and says so where it does.
- No ZFS route add,
  because it needs a checkout mounted from a dataset whose leaf is `monochromatic-git-checkout`,
  and a mount is not this round's to make.
- No build,
  no test,
  no container,
  and no guest.
- Nothing was measured inside this repository's own checkout:
  both fixtures are throwaway repositories under the run's scratch folder.
