<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-the-btrfs-controls-run-as-an-unprivileged-caller-and-the-pages-follow
KIND: test
ISSUES: 6408
TITLE: The btrfs controls run in a guest as a caller without CAP_SYS_ADMIN, the top-level control is shown to bite, and the package's pages say what ran
CPU: 800
MEMORY: 24G
QUOTE: doc/troubleshooting/btrfs-get-subvol-info-returns-one-on-success.md :: This ZFS host has none and the container gate's fixture root is a tmpfs, so that control did not run in either, and its own reading is unverified until one does.
QUOTE: doc/troubleshooting/btrfs-get-subvol-info-returns-one-on-success.md :: controls that assume a caller without `CAP_SYS_ADMIN` while the guest runs them as root,
QUOTE: package/git-policy/cli/mise.toml :: Run every native test with its btrfs controls real instead of skipped, on a fixture root that must be on btrfs
QUOTE: doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md :: A kernel `overlay` or Btrfs mount under the fixture root would remove causes A to F at once,
QUOTE: package/git-policy/cli/SPEC.md :: `btrfs_a_positive_answer_to_the_subvolume_record_is_a_success` and `btrfs_the_top_level_subvolumes_answer_of_zero_is_read_as_a_record` on a btrfs fixture root),
REPORT: which controls ran as the unprivileged account and what each answered, the top-level control's planted red, the landed-removal hand-over's cause or why it is not yours, every page corrected, the guest you made and that it is gone, and what you did not verify
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper this repository runs as plain `git`.
On a btrfs file system it reads a subvolume's own record through the `BTRFS_IOC_GET_SUBVOL_INFO` request
(`src/native/subvolume/fs_btrfs_ioctl.rs`) to learn which subvolume a snapshot came from and which transaction made it.
The controls that drive that reading and the subvolume work around it need a btrfs fixture root,
and this machine's home is on ZFS,
so in the container gate each of them prints one line naming itself and passes:
the gate's fixture root is a tmpfs and sets an acknowledgement variable that makes every btrfs control say it did not run.

What the issue saw,
in its own words:

> on 2026-11-22 the whole population of btrfs controls of `package/git-policy/cli` was run in one `mvm` guest,
> on the partial-clone branch and on `main`,
> and both gave the same 18 failures.
> Eight were `BTRFS_IOC_GET_SUBVOL_INFO` answering 1 on success (issue 6341,
> fixed and closed).
> Seven need a caller without `CAP_SYS_ADMIN`,
> and the guest runs the suite as root.
> One is an undiagnosed hand-over failure in `worktree_landed_removal`.
> Two are limits of the guest.
>
> No product defect is shown yet.

The record that would say what is unproven still says the control did not run:
"This ZFS host has none and the container gate's fixture root is a tmpfs,
so that control did not run in either,
and its own reading is unverified until one does."
The package has the task that is meant to run them where a root exists,
`native:test:host:btrfs`,
whose own description says it should "Run every native test with its btrfs controls real instead of skipped,
on a fixture root that must be on btrfs".
This host can make that root only as root:
"A kernel `overlay` or Btrfs mount under the fixture root would remove causes A to F at once,"
and the record shows the loop-device-and-mount commands that would take.
So the btrfs half of this package's controls is read and not run,
and a guest of the round's own is where it can run.

## Your task

One thing:
the ground those controls stand on,
measured in a guest,
and the package's pages corrected to what the run shows.

1. Read,
   in your worktree:
  `doc/troubleshooting/btrfs-get-subvol-info-returns-one-on-success.md` whole,
  `SPEC.md`'s passage from line 4873 that names the four controls holding the ioctl's answer,
  `src/native/subvolume/fs_btrfs_ioctl.rs` and `fs_btrfs_ioctl_tests.rs`,
  `package/git-policy/cli/mise.toml`'s `native:test:archive` and `native:test:host:btrfs` tasks,
  and `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`'s loop-device passage,
   which says what a btrfs root costs.
2. Make the btrfs ground in a guest of your own,
   through `mvm`'s local backend:
   a btrfs file system as the fixture root,
   the crate's tests from the archive the package makes for a guest (`native:test:archive`),
   and nextest from that archive with `CLI_GIT_TEST_ROOT` on the btrfs root and no acknowledgement variable set.
  Say exactly how you made the root and what the image or the guest needed for it.
  A guest that builds nothing runs the archive,
   so no toolchain is installed in it.
3. The seven controls that need a caller without `CAP_SYS_ADMIN`:
  find the set yourself by reading the btrfs controls for what a root caller skips or for what a mount option covers,
  and say how you found it and how many you found.
  Give the guest a second account,
   run those controls as that account,
   and name each control with its result before and after.
  A control that needs a mount option the guest's mount lacks (the record names `user_subvol_rm_allowed`) says so in its own line,
   and the mount carries what it needs.
4. The top-level subvolume's control,
   `btrfs_the_top_level_subvolumes_answer_of_zero_is_read_as_a_record`:
   show that its wrapper assertion can fail.
  Plant the variant that must go red (a reader that takes a zero answer for a failure,
   or the answer check removed),
   run it on the real btrfs top-level root,
   and keep the red output.
  Then show it green with the plant reverted.
  A green run counts only when its output names that control.
5. The one hand-over failure in `worktree_landed_removal`:
   reproduce it with the gate's fixture in the guest,
   and name its cause in one sentence with the line that shows it.
  Where the fix would change what the landed removal ends or the order in which it removes,
   stop at the cause and report it with those lines:
   that act is not a round's to change.
6. The pages,
   corrected to what the run showed and to nothing more:
  - `SPEC.md`'s sentence the issue says "names only the source read";
  - the troubleshooting document's "What stays unchecked",
    which still says the top-level control did not run anywhere,
    and its unchecked list,
    which the issue calls stale;
  - the two test doc comments and the stated limit the issue says overclaim.
  A page that records a measurement of a date keeps its text and gains the new fact beside it,
    dated,
    with the commit that produced it.

## What the build has to meet

- Each of the seven controls has a result as the unprivileged account,
  named,
  and the run's own output says which control and which answer.
- The top-level control's planted red is shown on a real btrfs top-level root,
  and its green after the plant is reverted,
  with both lines.
- Nothing of the host is mounted,
  formatted or changed:
  the btrfs root is the guest's,
  and the guest is destroyed through `mvm` when your work there is done.
  A command of yours that can pass five minutes runs in the guest as a detached script,
  and its log is read before the step is called failed.
- The package's tasks,
  once each after your last change,
  from your worktree's root:
  `mise run //package/git-policy/cli:native:check`,
  `mise run //package/git-policy/cli:lint:clippy`,
  and the module of each test file you changed through `mise run //package/git-policy/cli:native:test:host -- <the module path libtest prints>`,
  naming its `test result` line,
  and saying that this host's run of a btrfs control is the acknowledged one.
  The btrfs run itself is the guest's,
  and both are in your report.
- A file of `src/native/source_guard/` that names a test or a count this change moves is updated in the same commit,
  and the whole `source_guard` module runs before you report,
  as the guide asks.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both whole before your first change.
`package/git-policy/cli/e2e/README.md`,
the section "The backend a guest driver drives" and the one on leaving no machine behind,
says how a guest driver is started and what a round owes it.

## What your report must say

- how you made the btrfs root in the guest,
  and what the guest needed;
- the seven controls,
  how you found them,
  and each one's result as the unprivileged account,
  with the output line;
- the top-level control's red with the plant and its green without,
  both named;
- the hand-over failure:
  its cause,
  or why it is not a round's to fix,
  with the lines;
- every page you corrected,
  and the sentence before and after;
- the guest you made,
  the name you gave it,
  and that it is gone;
- what you did not verify,
  and why.
