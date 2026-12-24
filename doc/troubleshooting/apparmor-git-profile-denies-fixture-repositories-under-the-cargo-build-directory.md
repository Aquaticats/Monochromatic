# Git 2.56.1 under AppArmor's `git` profile denies fixture repositories under the task's Cargo build directory

## Symptom

The Git wrapper package's tests build with `CARGO_BUILD_BUILD_DIR` pointing under
`/mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest`.
The first real run of its unit controls ended with Git refusing to create a fixture repository:

```text
/mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/debug/build/monochromatic-git-policy-cli/test-fixtures/process-3696100/native-binary-3696100-2-binary-landed-sweep-killed/linked/.git: Permission denied
```

The directory belongs to the checkout account and its mode is `0755`,
so the filesystem grants the write the message refused.
The Btrfs fixture deadline test then failed to start its filter,
with Git reporting:

```text
git-lfs smudge -- 'stored.txt': /mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/debug/build/monochromatic-git-policy-cli/test-fixtures/process-3678131/native-unit-3678131-35-forward-ladder-ceiling/filters/git-lfs: /bin/sh: bad interpreter: Permission denied
error: external filter 'git-lfs smudge -- %f' failed 126
fatal: stored.txt: smudge filter lfs failed
```

## Root cause

`/etc/apparmor.d/git:16` attaches the `git` profile to `/usr/bin/git`:

```text
# /etc/apparmor.d/git:16
profile git /{{,usr/}bin/git,{,usr/}bin/git-*,{,usr/}lib{,exec,32,64}/git/git,...} flags=(attach_disconnected,attach_disconnected.path=@{att}) {
```

The profile permits Git's file operations only in the paths its local file names.
`/etc/apparmor.d/local/git:204-215` named no path under this run's build directory.
The read and write rule this run added is:

```text
# /etc/apparmor.d/local/git:209-211
# 2026-12-23T13:50:09-05:00: the Cargo build directory of issue 7253 holds Git fixture repositories; Git creates and writes them.
# Record: doc/troubleshooting/apparmor-git-profile-denies-fixture-repositories-under-the-cargo-build-directory.md
owner /mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/** rwlk -> /mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/**,
```

The Btrfs deadline test also runs a stand-in filter and fixture hooks through Git,
and neither path was allowed to execute under the `git` profile:

```text
# /etc/apparmor.d/local/git:213-215
# 2026-12-23T13:54:34-05:00: the same build directory runs fixture hooks and the Btrfs filter deadline stand-in.
owner /mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/**/hooks/* mix,
owner /mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/debug/build/monochromatic-git-policy-cli/test-fixtures/process-[0-9]*/native-unit-[0-9]*-[0-9]*-forward-ladder-ceiling/filters/git-lfs ix,
```

A test fixture under `/home/user/temp/agent` had already made a repository before the rule was loaded,
so the profile boundary,
not the filesystem,
was the refusal.
No fresh denial line was present in `/var/log/audit/audit.log` when it was checked during this run.

## Verification

Version under test:
Git `2.56.1`,
and the loaded profile reported `git (enforce)` in `/sys/kernel/security/apparmor/profiles`.

### Patterns that fail

- Before the read and write rule,
  `git -C <fixture>/main init --quiet --initial-branch=main`
  answered `<fixture>/main/.git: Permission denied` with status 1.
- With only the read and write rule loaded,
  the Btrfs filter test failed to execute
  `.../filters/git-lfs` and answered `bad interpreter: Permission denied` and exit 126.
- The command that reproduced the Git refusal was:

```bash
git -C /mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/debug/build/monochromatic-git-policy-cli/test-fixtures/probe-extra/native-unit-3631125-16-second-look-nested/main init --quiet --initial-branch=main
```

### Patterns that work

- After the read and write rule,
  the same `git init` shape answered status 0,
  and its `.git/HEAD` file existed.
- After all three rules,
  `cargo test --locked --offline --lib --features test-only-switches worktree_copy_forward::tests` passed all 26 tests,
  including `btrfs_a_ladder_step_that_waits_on_a_filter_ends_at_its_ceiling`.
- A repository made under `/home/user/temp/agent` before the rules worked throughout,
  which is the positive control for the refusal.

## Verified workarounds

Two rules for the build directory's files and one rule for its fixture hooks and filter stand-in
were added to `/etc/apparmor.d/local/git`,
with the exact text shown under "Root cause".
The file before the change is kept at
`/etc/apparmor.d/local/git.before-the-build-of-a-message-names-a-few-programs-and-counts-the-rest-rule-2026-12-23`,
with SHA-256 `225fc54d1b19ada90a147007e255ede705f61e6488c4f810762776bcdf8963ca`.
The file after both writes has SHA-256 `7620bdbeede649ad2b6775821b849670b06a3dee7c96baed3a43ba4463144e60`.
They were loaded with:

```bash
sudo --non-interactive apparmor_parser --skip-kernel-load --skip-cache --skip-read-cache --stdout /etc/apparmor.d/git
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/git
```

The syntax check exited 0,
the reload wrote the cache,
and the profile stayed `git (enforce)`.

Tradeoffs:
Git may now read,
write,
lock and link files this account owns anywhere under this run's build directory,
may run fixture hooks under that directory's `hooks` folders,
and may run the one `git-lfs` stand-in under the named Btrfs deadline fixture pattern.
The build directory is disposable and is removed when the run ends;
the rules remain in the permanent local profile and grant nothing outside that path.

## What does not work

- Keeping only the read and write rule left the Btrfs deadline test failing at the filter exec with exit 126.
- Moving the build directory elsewhere would leave the configured directory named by the task unused
  and is forbidden for an AppArmor denial.

## Upstream filing decision

Nothing to file:
the missing grants are in this workstation's own `/etc/apparmor.d/local/git`.

1. **Is it really upstream's fault?**
   No.
   The profile confines Git to the folders its local file names,
   as it is meant to.
2. **Can upstream fix it?**
   Not reached,
   because the fault is not upstream's.
3. **Are they supporting this use case?**
   Not reached.
4. **Would the repo welcome our contribution?**
   Not reached.
5. **Will they likely fix it?**
   Not reached.
6. **Have we prototyped a minimal fix?**
   The local rules are the whole fix,
   and they are loaded.

`.out-of-scope/` was checked and has no AppArmor entry.
