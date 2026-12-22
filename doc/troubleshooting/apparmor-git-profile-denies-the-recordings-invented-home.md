# AppArmor's `git` profile denies Git under the recording container's `/home/recorder` outside `~/Projects`

Recorded 2026-12-22T02:55:04-05:00.
Updated 2026-12-22T13:40:16-05:00.
This report is unapproved and non-final.
The workstation runs `apparmor_parser` 5.0.2 in enforce mode,
and the recording image carries Git 2.56.1.
`/etc/apparmor.d/local/git` and `/var/log/audit/audit.log` are not readable by this account,
and this run cannot use `sudo` or change a host profile.
The proposed local rule in section `Verified workarounds` was syntax-checked offline,
and it is not loaded.

## Symptom

Inside the throwaway recording container,
Git in a repository whose folder is under the invented home `/home/recorder` prints:

```text
fatal: not a git repository (or any parent up to mount point /home)
Stopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).
```

The same repository has `.git/HEAD`,
`.git/config`,
`.git/objects` and `.git/refs/heads`,
and the command is:

```sh
/usr/bin/git --no-optional-locks status --porcelain=v2 --branch --show-stash
```

It exits 128.
The shell inside the same container reports its label as `unconfined` from `/proc/self/attr/current`.
The earlier `async-prompt` recording used invented `.git` files under `/home/recorder` for the branch and merge marker,
and its `git-status` slow segment wrote no result,
because the segment's child exited nonzero.

The host's `/var/log/audit/audit.log` cannot be read here:
`ls -l /var/log/audit/audit.log` prints `Permission denied`,
and the directory is `drwx------ nobody nobody`.
No audit denial line was captured.

## Root cause

The host AppArmor profile attaches to the Git executable path even inside the container.
`/etc/apparmor.d/git:16` names the profile:

```apparmor
profile git /{{,usr/}bin/git,...} flags=(attach_disconnected,attach_disconnected.path=@{att}) {
```

The profile grants file access only to listed locations.
`/etc/apparmor.d/git:56-58` grants the user project directories:

```apparmor
  owner @{user_projects_dirs}/   rw,
  owner @{user_projects_dirs}/** rwlk -> @{user_projects_dirs}/**,
  owner @{user_projects_dirs}/**/.git/hooks/* rix,
```

`/etc/apparmor.d/tunables/home.d/apparmor.d:26` and `:60` define those directories as `~/Projects`,
and the local tunable adds `Monochromatic`,
`IdeaProjects`,
`xinyanchen-portfolio` and `go`.
`/etc/apparmor.d/git` also allows `~/.gitconfig`,
`~/.netrc`,
`~/.cache/*` and `~/.config/git`,
but it grants nothing for a repository directly in `/home/recorder`.
AppArmor sees the container's `/home/recorder` path,
so Git's reads of `.git/HEAD` and `.git/objects` are denied,
and Git reports the folder as not a repository.

The binary-path control confirms that the profile attachment,
not the container filesystem or the fixture,
is the cause:
the same binary copied to `/home/recorder/git` is outside the profile's exec path pattern
and prints the repository status with exit 0.

## Verification

The recording image was `localhost/monochromatic/terminal-recording:latest`,
Git 2.56.1,
and AppArmor parser 5.0.2.
The runnable harness is the recorder's container form with a throwaway home:

```sh
# Run on the workstation; the invented home is a tmpfs inside the container.
podman run --rm --network=none --read-only \
  --userns=keep-id:uid=1000,gid=1000 --user recorder \
  --hostname recording \
  --env HOME=/home/recorder --env USER=recorder --env LOGNAME=recorder \
  --env SHELL=/bin/bash --env TERM=xterm-256color --env LANG=C.UTF-8 \
  --env PATH=/usr/local/bin:/usr/bin:/bin \
  --tmpfs /home/recorder:rw,mode=1777 --workdir /home/recorder \
  localhost/monochromatic/terminal-recording:latest /bin/bash -c '
    mkdir -p example-repo/.git/objects example-repo/.git/refs/heads
    printf "ref: refs/heads/main\n" > example-repo/.git/HEAD
    printf "[core]\n\trepositoryformatversion = 0\n\tfilemode = true\n\tbare = false\n\tlogallrefupdates = true\n" > example-repo/.git/config
    printf "first note\n" > example-repo/notes.txt
    cp /usr/bin/git /home/recorder/git
    cd example-repo
    /usr/bin/git --no-optional-locks status --porcelain=v2 --branch --show-stash
    /home/recorder/git --no-optional-locks status --porcelain=v2 --branch --show-stash
  '
```

Failing catalog:

```text
--- /usr/bin/git status
fatal: not a git repository (or any parent up to mount point /home)
Stopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).
exit=128
```

Working catalog:

```text
--- /home/recorder/git status
# branch.oid (initial)
# branch.head main
? notes.txt
exit=0
```

The copied binary is a diagnostic control only.
It is not a recording fixture,
because it evades the enforced profile instead of using a location the profile allows.

On 2026-12-22 the same image was checked with a repository under `/home/recorder/Projects/example-repo`:
`git init --quiet --initial-branch=main`,
commits on `main` and a `feature` branch,
a conflicted `git merge feature`,
and `/usr/bin/git --no-optional-locks status --porcelain=v2 --branch --show-stash` all ran there.
The status printed `# branch.head main`,
an unmerged `notes.txt`,
and untracked `todo.txt`,
with exit 0.
The `package/async-prompt/cli` recording `git-repository-with-merge` prepared that repository with real commits before the first prompt,
showed the folder,
branch,
`MERGING` and the `[=?]` status marks painted by the worker,
and its replay matched.

## Verified workarounds

A repository under `~/Projects` works without any host change,
because the profile grants `@{user_projects_dirs}` on purpose as the folder for repositories.
The recording container has `/home/recorder/Projects/example-repo`,
and Git reads and writes it there without a local rule.
The `package/async-prompt/cli` recording `git-repository-with-merge` uses that folder and shows the changed-files mark.

The proposed local rule remains the way for a recording that must keep its repository elsewhere under `/home/recorder`,
such as directly in the invented home.
It has not been loaded,
and no recording has needed it so far.
This run could not write `/etc/apparmor.d/local/git` or reload the profile,
so the rule is proposed and not loaded on the workstation:

```apparmor
# /etc/apparmor.d/local/git (proposed, not loaded, not needed so far)
  owner /home/recorder/ rw,
  owner /home/recorder/** rwlk,
```

Tradeoffs:
the rule lets any `/usr/bin/git` under this profile read and write `/home/recorder` when that path exists.
On this workstation that path is the throwaway container's tmpfs home,
and no host account uses `/home/recorder`.
A narrower rule for one repository folder would be enough for one scenario,
but the recording container's invented home can hold any scenario's repository.
An offline parse of `/etc/apparmor.d/git` with those two lines before its final closing brace
exited 0 with `apparmor_parser --skip-kernel-load --skip-cache --skip-read-cache --stdout`;
the cache warning named the scratch file.
After the rule is loaded,
a recording whose repository must live elsewhere under `/home/recorder` can run Git there.

## What does not work

- Copying `/usr/bin/git` to `/home/recorder/git` makes the command pass,
  but it moves the tool to a path the profile does not attach to,
  so it is only a diagnosis control and not a scenario fixture.
- A repository directly in `/home/recorder` is still refused;
  put it under `~/Projects`,
  or load the proposed rule when it must be elsewhere.
- Reading `/var/log/audit/audit.log` to quote a denial line is refused for this account;
  the diagnosis rests on the profile attachment and the binary-path control.

## Upstream filing decision

Nothing is filed upstream.
The `git` profile is the workstation's local policy from `apparmor.d`,
and its default grants are for a user's known directories under the host home;
the invented `/home/recorder` path is this repository's recording-container convention.
No `.out-of-scope/` entry names AppArmor or recording containers.
Constraint 1 fails because the missing rule is local host configuration,
not an upstream `apparmor.d` defect or a Git defect.
Constraint 2 does not apply:
the fix is a local rule,
not an upstream change.
Constraint 3 does not apply:
upstream `apparmor.d` is not supporting a repository's invented `/home/recorder` path.
Constraint 4 does not apply:
no upstream pull request is proposed.
Constraint 5 does not apply:
there is no upstream issue to track.
Constraint 6 is met locally by the syntax-checked rule in section `Verified workarounds`,
which is recorded in [the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md).
