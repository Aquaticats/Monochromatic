# AppArmor's `git` profile denies the Git wrapper's private `.lfsconfig`, so automatic backups with LFS files stop

Written by a Claude Code session on 2026-12-22 from its own run on this workstation:
`git 2.56.1`,
`git-lfs 3.8.1`,
the installed wrapper `0.6.1-alpha.135`,
the `git` profile in enforce mode.
Codex saw the failure first and filed
[issue 7197](https://github.com/Aquaticats/Monochromatic/issues/7197).

## Symptom

The commit service could not back up a commit made in a linked checkout.
Git LFS reported exit 128 from its own settings read,
then an address nobody configured:

```text
git config --includes -l -z -f …/monochromatic-git-policy-cli/scratch/.tmp…/.lfsconfig
Permission denied
batch request: missing protocol: "origin.git/info/lfs"
```

A foreground `git push` of the same branch succeeded.

## Root cause

The service lets an upload outlive its linked checkout by giving Git LFS a private checkout
that holds only `.lfsconfig`.
`pin` in
`package/git-policy/cli/src/uploading_large_files/running_the_large_file_upload_before_a_push/which_settings_a_linked_lfs_upload_uses.rs`
makes that folder in the wrapper's scratch directory:

```rust
// package/git-policy/cli/src/uploading_large_files/running_the_large_file_upload_before_a_push/which_settings_a_linked_lfs_upload_uses.rs
    let directory = tempfile::tempdir_in(private).ok()?;
```

`tempfile` names it `.tmp` and six characters.
Git LFS starts `/usr/bin/git` to read the file,
and that Git runs under the `git` profile.
The local rules allowed only `#<number>` and `built-files-*` names in the scratch directory
(`/etc/apparmor.d/local/git`).
The wrapper itself could read the file,
so it took the private checkout for usable.
Git LFS does not stop when the read fails.
It goes on without the settings and makes up an address from the remote's name.

A search of the kernel log and of `/var/log/audit/audit.log` for the file's name found no denial record,
so this diagnosis rests on the paired reads in section "Verification" and not on a log line.

## Verification

The same file content was read by the same Git before and after the rule.

- In `scratch/.tmpAgentProbe7197/.lfsconfig`,
  before the rule:
  `cat` printed it,
  `/usr/bin/git config --includes -l -z -f <file>` exited 128 with `Permission denied`.
- Through `git-lfs env` with `GIT_WORK_TREE` naming that folder,
  before the rule:
  the same refusal,
  and `Endpoint=origin.git/info/lfs (auth=none)`.
- A copy under `~/temp/agent`,
  which the profile allows:
  exit 0 and the configured address.
- In a `scratch/.tmp` folder with six characters,
  after the rule:
  exit 0,
  and `git-lfs env` printed `Endpoint=https://example.invalid/x (auth=none)`.

Not yet seen:
a backup by the commit service succeeding under the rule.

## Verified workarounds

- The wrapper asks Git to read the private file before any upload depends on it.
  When Git cannot,
  the upload stays in the linked checkout.
  Tradeoff:
  that checkout then cannot be removed until its upload ends,
  and each such upload costs one more Git process.
- One rule appended to `/etc/apparmor.d/local/git` on 2026-12-22,
  then `sudo apparmor_parser --replace /etc/apparmor.d/git` (exit 0):

  ```text
  # /etc/apparmor.d/local/git
  owner @{HOME}/.local/state/monochromatic-git-policy-cli/scratch/.tmp@{rand6}/{,**} r,
  ```

  Tradeoff:
  a program confined as `git` may read whatever the wrapper keeps in such a folder.
  It gains no write there.
  To undo,
  remove the rule and reload the profile the same way.

## What does not work

- Checking that the wrapper can read the file.
  The profile confines Git and not the wrapper.

## Upstream filing decision

Nothing to file.
The refused path is this repository's own wrapper's private scratch name,
which the `apparmor.d` profile cannot know,
as for [the built-file folder](apparmor-git-profile-denies-the-wrappers-built-file-rebuild-folder.md).
`.out-of-scope/` was not consulted because no upstream report is drafted.
