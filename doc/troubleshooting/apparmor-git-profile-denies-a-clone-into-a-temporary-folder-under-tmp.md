# Git 2.56.1 clone into a `/tmp/.tmpXXXXXX` folder fails with "not an empty directory", stopping Dylint 6.7.0's driver build

Recorded 2026-12-18T02:23:51-05:00.
This report is unapproved.
The `git` AppArmor profile is in enforce mode here
(`AppArmor parser version 5.0.2`,
`apparmor 5.0.2-2`,
`apparmor.d 0.4918.0-2`).
The local rule in section `Verified workarounds` has not been loaded on the workstation by this round.
`/etc/apparmor.d/local/git` is owned `nobody:nobody`,
mode `0644`,
and its directory is mode `0755`;
this account can neither write nor load the profile,
and a round never uses `sudo`.
The owner's standing "Always widen apparmor" applies
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:3959`).

## Symptom

Dylint 6.7.0 builds its driver for a dated nightly and clones
`https://github.com/rust-lang/rust-clippy` into a `tempfile::tempdir()` folder.
When that folder is under `/tmp`,
Git 2.56.1 exits 128 with:

```text
fatal: destination path '/tmp/.tmpXXXXXX' already exists and is not an empty directory.
```

The destination really is empty at that moment.
Inside the container,
`ls --all --long` lists only `.` and `..`,
and `os.listdir` returns `[]`.
The same message appears with the repository's policy wrapper as `git` on `PATH`
and with plain `/usr/bin/git` with no wrapper on `PATH`.
The wrapper does not clone twice and passes the same real Git command through.

A destination under `/tmp` that does not exist yet fails with the other message from the same profile denial:

```text
fatal: could not create work tree dir '/tmp/absent-dest': Permission denied
```

The [earlier Dylint evidence record](../../package/linter/monochromatic-lint/doc/dylint-driver-proposal-evidence-2026-11-28/m1-f1-nonproxy-cargo/run.txt)
kept this line:

```text
fatal: destination path '/tmp/.tmpEjtkLF' already exists and is not an empty directory.
```

That run also straced `execve` of `git clone ... /tmp/.tmpEjtkLF`.
Its reviews said the cause was not established
(`gate-read-second-2026-11-28/review.md:1111`);
the source and container runs here identify it as an AppArmor `opendir` denial.
Pointing `TMPDIR` at a folder under `~/temp` made the clone pass,
because `/etc/apparmor.d/local/git` already grants that folder,
not because of `/tmp` or a duplicate clone.

## Root cause

Dylint 6.7.0 asks for a temporary directory and clones the Clippy repository into it.
Tag `v6.7.0` is commit `5c86a60bf7387a3ec755837029c591815169ecd1`.
[`internal/src/clippy_utils/repository.rs:19`](https://github.com/trailofbits/dylint/blob/5c86a60bf7387a3ec755837029c591815169ecd1/internal/src/clippy_utils/repository.rs#L13-L19)
creates the directory:

```rust
// internal/src/clippy_utils/repository.rs (tag v6.7.0)
let tempdir = tempdir().with_context(|| "`tempdir` failed")?;
```

and [`internal/src/clippy_utils/repository.rs:55`](https://github.com/trailofbits/dylint/blob/5c86a60bf7387a3ec755837029c591815169ecd1/internal/src/clippy_utils/repository.rs#L55)
passes its path to `clone`:

```rust
// internal/src/clippy_utils/repository.rs (tag v6.7.0)
clone(RUST_CLIPPY_URL, "main", tempdir.path(), quiet)?
```

`internal/src/git.rs:33-39` runs the command-line clone with `git` from `PATH`
through the wrapper when one shadows Git:

```rust
// internal/src/git.rs (tag v6.7.0)
fn clone_with_cli(url: &str, path: &Path, quiet: bool) -> Result<Repository> {
    let mut command = Command::new("git");
    command.args(["clone", url, &path.to_string_lossy()]);
    if quiet {
        command.args(["--quiet"]);
    }
    command.success()?;
```

`tempfile` 3.27.0 defaults to the prefix `.tmp` and six random characters.
Tag `v3.27.0` is commit `5c8fa12eb584931b4f1bccfde87eb72fbfa7dc61`.
[`src/lib.rs:194-195`](https://github.com/Stebalien/tempfile/blob/5c8fa12eb584931b4f1bccfde87eb72fbfa7dc61/src/lib.rs#L194-L195)
sets the length:

```rust
// tempfile/src/lib.rs (tag v3.27.0)
const NUM_RETRIES: u32 = 65536;
const NUM_RAND_CHARS: usize = 6;
```

and [`src/lib.rs:227-237`](https://github.com/Stebalien/tempfile/blob/5c8fa12eb584931b4f1bccfde87eb72fbfa7dc61/src/lib.rs#L227-L237)
sets the prefix:

```rust
// tempfile/src/lib.rs (tag v3.27.0)
impl Default for Builder<'_, '_> {
    fn default() -> Self {
        Builder {
            random_len: crate::NUM_RAND_CHARS,
            prefix: OsStr::new(".tmp"),
            suffix: OsStr::new(""),
            append: false,
            permissions: None,
            disable_cleanup: false,
        }
    }
}
```

With `TMPDIR=/tmp`,
that gives `/tmp/.tmpXXXXXX`.

Git 2.56.1 treats any `opendir` failure as a non-empty directory.
Tag `v2.56.1` is commit `03b41523c576f26ad34085378717a0c1b287470f`.
[`builtin/clone.c:1074-1077`](https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/builtin/clone.c#L1074-L1077)
checks the destination:

```c
// builtin/clone.c (tag v2.56.1)
dest_exists = path_exists(dir);
if (dest_exists && !is_empty_dir(dir))
    die(_("destination path '%s' already exists and is not "
        "an empty directory."), dir);
```

[`dir.c:3260-3274`](https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/dir.c#L3260-L3274)
makes `EACCES` from `opendir` return false for "empty":

```c
// dir.c (tag v2.56.1)
int is_empty_dir(const char *path)
{
    DIR *dir = opendir(path);
    struct dirent *e;
    int ret = 1;

    if (!dir)
        return 0;

    e = readdir_skip_dot_and_dotdot(dir);
    if (e)
        ret = 0;

    closedir(dir);
    return ret;
}
```

On this workstation,
executing `/usr/bin/git` attaches the AppArmor `git` profile by path,
inside the container as well as on the host.
`/etc/apparmor.d/git:16` declares:

```text
# /etc/apparmor.d/git:16
profile git /{{,usr/}bin/git,{,usr/}bin/git-*,...} flags=(attach_disconnected,attach_disconnected.path=@{att}) {
```

and includes `abstractions/app/git` at line 18
and `local/git` at line 171.
The abstraction grants only four narrow `/tmp` names
(`/etc/apparmor.d/abstractions/app/git:60-63`):

```text
# /etc/apparmor.d/abstractions/app/git:60-63
owner @{tmp}/.git_vtag_tmp@{rand6} rw,
owner @{tmp}/git-commit-msg-.txt rw,
owner @{tmp}/git-difftool.*/{,**} rw,
owner @{tmp}/git-index-private@{int} rw,
```

The local file grants only the SSH signing buffer under `/tmp`
(`/etc/apparmor.d/local/git:9`):

```text
# /etc/apparmor.d/local/git:9
owner @{tmp}/.git_signing_buffer_tmp@{rand6}{,.sig} rw,
```

`@{tmp}` is `/tmp/ /tmp/user/@{uid}/`
(`/etc/apparmor.d/tunables/multiarch.d/system:26`).
`@{rand6}` is six characters from `@{c}`,
which is `[0-9a-zA-Z]`
(`/etc/apparmor.d/tunables/system:18,74-76`).
No rule names `/tmp/.tmpXXXXXX` or its contents.
`local/git:3` does grant `owner @{HOME}/temp/agent{,/**} rwlk -> @{HOME}/temp/agent{,/**},`,
which is why `TMPDIR` under `~/temp` succeeds.

A `strace` of plain Git in the container showed the denial:

```text
17:8     newfstatat(AT_FDCWD, "/tmp/dest5", {st_mode=S_IFDIR|0755, st_size=3, ...}, 0) = 0
18:8     openat(AT_FDCWD, "/tmp/dest5", O_RDONLY|O_NONBLOCK|O_CLOEXEC|O_DIRECTORY) = -1 EACCES (Permission denied)
```

`/proc/<pid>/attr/current` read for a child `git` in the container was `git (enforce)`,
while the parent shell was `unconfined`.
The profile is not `/tmp`-specific:
any existing empty destination on a path the profile does not name fails the same way.
`/tmp` is simply where `tempfile::tempdir()` lands when `TMPDIR` is unset.

## Verification

Versions under test:
AppArmor parser 5.0.2 (`apparmor 5.0.2-2`,
`apparmor.d 0.4918.0-2`),
Git 2.56.1 (`git 2.56.1-2`),
Dylint tags and commits cited under `Root cause`,
`tempfile` tag `v3.27.0` at `5c8fa12eb584931b4f1bccfde87eb72fbfa7dc61`,
and the container image `localhost/git-policy-native-test-base:bd15ea2bc72c-bf40edb21ef2`
(image ID `7839748edd6096157aa54e32379401faec7d9fb3a99406220e19fb647a7afbd3`).
Every run below used a container's own `/tmp`
with `podman run --rm --cpus=1 --memory=512m --pids-limit=256 --network=none`;
no fixture was created under the host's `/tmp`.

### Patterns that fail

An existing empty directory under `/tmp` produces variant 1,
"destination path ... already exists and is not an empty directory".
This self-contained harness creates the source under the granted `/root/temp/agent` path,
then clones into a fresh `/tmp/dest-self`:

```bash
# host shell; the container has its own /tmp
podman run --rm --cpus=1 --memory=512m --pids-limit=256 --network=none \
  --env PATH=/usr/bin:/bin --env HOME=/root --env TMPDIR=/tmp \
  localhost/git-policy-native-test-base:bd15ea2bc72c-bf40edb21ef2 /bin/sh -c '
    set -x
    mkdir --parents /root/temp/agent
    git init --quiet --initial-branch=main /root/temp/agent/fixture-src
    git -C /root/temp/agent/fixture-src config user.name Harness
    git -C /root/temp/agent/fixture-src config user.email harness@example.invalid
    echo a > /root/temp/agent/fixture-src/a.txt
    git -C /root/temp/agent/fixture-src add a.txt
    git -C /root/temp/agent/fixture-src commit --quiet --message a
    mkdir /tmp/dest-self
    ls --all --long /tmp/dest-self
    git clone file:///root/temp/agent/fixture-src /tmp/dest-self --quiet
    echo SELF_CONTAINED_CLONE_EXIT=$?
    ls --all --long /tmp/dest-self
  '
```

Recorded output:

```text
+ mkdir /tmp/dest-self
+ ls --all --long /tmp/dest-self
total 1
drwxr-xr-x 2 root root 3 Dec 18 07:24 .
drwxrwxrwt 7 root root 3 Dec 18 07:24 ..
+ git clone file:///root/temp/agent/fixture-src /tmp/dest-self --quiet
fatal: destination path '/tmp/dest-self' already exists and is not an empty directory.
+ echo SELF_CONTAINED_CLONE_EXIT=128
SELF_CONTAINED_CLONE_EXIT=128
+ ls --all --long /tmp/dest-self
total 1
drwxr-xr-x 2 root root 3 Dec 18 07:24 .
drwxrwxrwt 7 root root 3 Dec 18 07:24 ..
```

The wrapper run mounted the release binary at `/usr/local/bin/git`,
set `PATH=/usr/local/bin:/usr/bin:/bin`,
and cloned into empty `/tmp/dest-a`.
`git --version` printed `monochromatic-git-policy-cli 0.6.1-alpha.113, shadowing git at /usr/bin/git`,
and the clone printed the same fatal message and exit 128,
leaving `/tmp/dest-a` empty.

A destination that does not exist under `/tmp` produces variant 2:

```text
+ test '!' -e /tmp/absent-dest
+ git clone file:///root/temp/agent/fixture-src /tmp/absent-dest --quiet
fatal: could not create work tree dir '/tmp/absent-dest': Permission denied
+ echo NONEXISTENT_DEST_CLONE_EXIT=128
NONEXISTENT_DEST_CLONE_EXIT=128
```

### Patterns that work

A copy of `/usr/bin/git` at `/opt/git-unconfined/git` is not matched by the
profile's `@{exec_path}` and runs unconfined.
With the source at `/root/temp/agent/fixture-src`,
the same clone into an existing empty `/tmp/dest-u4` exits 0:

```text
+ git clone file:///root/temp/agent/fixture-src /tmp/dest-u4 --quiet
warning: You appear to have cloned an empty repository.
+ echo UNCONFINED_GIT_EXIT=0
UNCONFINED_GIT_EXIT=0
+ ls --all --long /tmp/dest-u4
total 2
drwxr-xr-x 3 root root  4 Dec 18 07:22 .
drwxrwxrwt 7 root root  3 Dec 18 07:22 ..
drwxr-xr-x 6 root root 10 Dec 18 07:22 .git
```

The wrapper with `PATH=/usr/local/bin:/opt/git-unconfined` also exited 0 for the same clone into `/tmp/dest-wu2`,
with `monochromatic-git-policy-cli 0.6.1-alpha.113, shadowing git at /opt/git-unconfined/git`.
That proves the wrapper itself does not trigger the failure once its real Git runs outside the profile.

The deciding positive control keeps the confined `/usr/bin/git` and changes
only the destination path to `/root/temp/agent/dest`,
which `/etc/apparmor.d/local/git:3` already allows:

```bash
# same container and fixture, destination under the already-granted path
git clone file:///root/temp/agent/fixture-src /root/temp/agent/dest --quiet
```

Recorded output:

```text
+ git clone file:///root/temp/agent/fixture-src /root/temp/agent/dest --quiet
warning: You appear to have cloned an empty repository.
+ echo CONFINED_GIT_EXIT=0
CONFINED_GIT_EXIT=0
+ ls --all --long /root/temp/agent/dest
total 2
drwxr-xr-x 3 root root  4 Dec 18 07:22 .
drwxr-xr-x 4 root root  5 Dec 18 07:22 ..
drwxr-xr-x 6 root root 10 Dec 18 07:22 .git
```

So the confined Git can clone into an existing empty folder whenever the profile names that path.
The proposed `/tmp/.tmp@{rand6}` rule is the same `rwlk ->` shape as `local/git:3`,
aimed at the directory `tempfile::tempdir()` creates.

## Verified workarounds

Append one scoped rule to the profile's local include.
The rule was checked offline with `apparmor_parser 5.0.2` against a copy of
`/etc/apparmor.d/git` and a copy of `/etc/apparmor.d/local/git` with the line appended;
the parse exited 0 and the preprocessed output contained the rule.
The coordinating session loaded it on the workstation at 2026-12-18T02:32:30-05:00
(backup `/etc/apparmor.d/local/git.before-the-tmp-tempdir-rule-2026-12-18`,
reload `apparmor_parser --replace /etc/apparmor.d/git` exit 0).
At 02:33:11 `monochromatic-lint` with `TMPDIR=/tmp` and `DYLINT_DRIVER_PATH` naming an empty folder
built a fresh Dylint driver for `nightly-2026-12-18`,
which cloned `rust-clippy` into `/tmp/.tmpXXXXXX`,
and the closure rule checked its file with no error (exit 0).

```text
# /etc/apparmor.d/local/git (append)
# 2026-12-18: Dylint 6.7.0's Clippy clone uses a tempfile::tempdir() folder /tmp/.tmpXXXXXX;
# Git is refused opendir there. Record: doc/troubleshooting/apparmor-git-profile-denies-a-clone-into-a-temporary-folder-under-tmp.md
owner @{tmp}/.tmp@{rand6}{,/**} rwlk -> @{tmp}/.tmp@{rand6}{,/**},
```

Commands for the coordinating session,
with a backup and a reload,
are:

```bash
# /etc/apparmor.d/local/git and /etc/apparmor.d/git
sudo --non-interactive cp --archive \
  /etc/apparmor.d/local/git \
  /etc/apparmor.d/local/git.before-the-tmp-tempdir-rule-2026-12-18
printf '%s\n' \
  '# 2026-12-18: Dylint 6.7.0 clones rust-clippy into /tmp/.tmpXXXXXX; Git is refused opendir there.' \
  'owner @{tmp}/.tmp@{rand6}{,/**} rwlk -> @{tmp}/.tmp@{rand6}{,/**},' |
  sudo --non-interactive tee --append /etc/apparmor.d/local/git
sudo --non-interactive apparmor_parser --skip-kernel-load --skip-read-cache /etc/apparmor.d/git
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/git
sudo --non-interactive rg --fixed-strings 'git (enforce)' /sys/kernel/security/apparmor/profiles
```

After loading,
rerun the self-contained harness in section `Patterns that fail` with `/tmp/dest-self`;
it should clone and exit 0.
To undo the line,
restore the backup and reload:

```bash
# /etc/apparmor.d/local/git and /etc/apparmor.d/git
sudo --non-interactive cp --archive \
  /etc/apparmor.d/local/git.before-the-tmp-tempdir-rule-2026-12-18 \
  /etc/apparmor.d/local/git
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/git
```

Tradeoffs:
the profile then allows the owner's Git to read,
write,
lock and link inside any directory named `/tmp/.tmp` plus six alphanumeric characters,
whether or not Dylint created it.
It grants nothing directly under `/tmp` outside that name shape,
and no execute mapping (`m`),
and the `owner` qualifier limits it to files owned by the Git process's user.
This is the same reach as the existing `owner @{HOME}/temp/agent{,/**}` rule,
moved to the name `tempfile::tempdir()` creates under `/tmp`.
The container runs prove the refusal and that a named path grant works;
the host's fresh driver build after the reload proves the loaded profile.

## What does not work

- Blaming the wrapper or a double clone.
  Plain `/usr/bin/git` with no wrapper fails identically,
  and the wrapper's `git --version` and clone output show one real Git start.
- Treating the destination as non-empty.
  `ls` and `os.listdir` show an empty directory in the container,
  and `strace` shows `newfstatat` succeeds before `openat(... O_DIRECTORY)` gets `EACCES`.
- Treating it as a host `/tmp` problem or a filesystem quota.
  The failure is inside a container's own `/tmp`,
  and the same path check fails on `/root/d3` and `/root/d4` when the profile names no rule for them.
- Moving the work with `TMPDIR`.
  `TMPDIR` under `~/temp` makes Dylint pass only because `local/git:3` already allows that folder;
  it leaves `/tmp` unfixed,
  moves clone scratch,
  and the owner's rule is to widen the profile rather than move the work.
- Copying real Git outside the profile path.
  That made the same clone pass and proved the profile is the sole cause,
  but it bypasses the profile for every Git operation and is rejected as a fix.
  The permanent change belongs in `/etc/apparmor.d/local/git`.
- Waiting for Git to create the destination itself.
  A missing destination under `/tmp` fails earlier with `could not create work tree dir ...: Permission denied`.

## Upstream filing decision

Nothing to add upstream.
This is local workstation profile coverage,
and the local `git` profile is the place the owner's standing "Always widen apparmor" assigns the fix.
Walk of the six constraints:

1. **Is it really upstream's fault?**
   No.
   Git's `is_empty_dir` is documented behavior:
   `opendir` failure returns not-empty,
   and the error message matches.
   Dylint's use of `tempfile::tempdir()` is valid,
   and `tempfile` names its directory as documented.
   The missing grant is in this workstation's `/etc/apparmor.d/local/git`.
2. **Can upstream fix it?**
   Not applicable,
   because constraint 1 fails.
3. **Are they supporting this use case?**
   Not applicable.
   AppArmor confines a program to the paths its profile names;
   the profile is ours.
4. **Would the repo welcome our contribution?**
   Not reached,
   because nothing belongs in their tracker.
5. **Will they likely fix it?**
   Not reached,
   for the same reason.
6. **Have we prototyped a minimal fix?**
   The minimal fix is the one-line local rule above,
   parsed with the workstation's 5.0.2 parser and matched against the
   existing path grant with a container positive control.
   That fix belongs to the workstation profile,
   not an upstream patch.

`.out-of-scope/` was checked:
`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codeberg.md`,
`codex-harness.md`,
`jsr.md`,
and `lightningcss.md` contain no entry naming AppArmor,
Git clones,
or Dylint.
No exemption applies and no issue or comment is drafted or posted.
