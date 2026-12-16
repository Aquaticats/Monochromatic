# What this folder holds

The evidence for
`doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md`,
begun by one round on 2026-11-30 and revised by the round that answered the page's gate read.
It holds no label,
address or identifier of any machine:
every guest that ran the arms was destroyed before its output was committed,
and nothing here names one.

Each file below says what it is and what changed it.
The page's claims rest on run 6 and on the gate read;
the earlier passes are kept because each one is a red that a later pass was written to answer.

## `the-gate-read-of-2026-11-30-review.txt`

The gate read of the page's third revision,
a second pass by a reader of the same vendor,
which its own first line says is not an independent review.
It was written in a scratch folder that expires a day after its last change,
so it is copied here whole,
with a header naming where the copy came from.
It is plain text and not a Markdown file of this repository,
because it is a captured document:
its writer wrote it outside this repository,
and rewrapping it for the repository's linter would alter the document it is evidence of.
The page answers each of its 28 findings by number under "The gate read's findings,
each opened at its source".

## `the-second-gate-read-of-2026-11-30-review.txt`

The second gate read,
of the page's fourth revision and of the question that revision asked,
a second pass by a reader of the same vendor,
which its own first line says is not an independent review.
It was written in a scratch folder that expires a day after its last change,
so it is copied here whole,
and it is plain text for the same reason the first one is:
its writer wrote it outside this repository,
and rewrapping it would alter the document it is evidence of.
Its verdict is "ask with these changes":
three findings that blocked asking,
twelve to fix before asking,
and six minor,
and the page answers each of them by number,
in the section the page titles "The second gate read's findings".
The round that copied it here checked every statement of the question it wrote out
against the sources that draft's `Backing:` lines name.

## `the-arms-in-the-guest-run-6.txt`

The whole standard output of the probe's last pass,
which is the pass the page's claims rest on.
Every line is one field of one arm,
`arm=<name> <field>=<value>`,
so a reader greps a claim's arm rather than reading the file.
It records a kernel of `7.0.0-28-generic`,
OpenZFS `zfs-2.4.1-1ubuntu5.1` with `zfs-kmod-2.4.1-1ubuntu5`,
a 2 GiB file-backed pool `zkpool` at `/zkpool.img` inside the guest,
and its dataset `zkpool/clone` at `/slot`,
and it ends with `failures=0`,
which counts the arms whose control did not behave as the arm needs.

The pass was:
`sudo python3 /home/ubuntu/holders_probe.py`,
pushed to the guest from this round's scratch folder,
run as root,
in a `systemd-run --user --scope` on this workstation's side with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec` set.
The scope's own run line was removed from this copy before it was committed,
because it named a unit of this host's session and nothing a reader needs,
and the commit service added the file's final newline;
every other byte is the arm's own output,
which `diff` against the pass's raw file shows.

What run 6 adds to run 4,
each of them a finding of the gate read:

- `arm=mmap-shared-closed`:
  a mapping of a file of the mount whose descriptor the holder closed,
  with `holder_descriptors_naming_the_file=0`.
  The unmount answered 16 and 0 after the holder was ended.
- `arm=root-only`:
  a process whose root is the mount and whose working directory is outside it,
  with `holder_root=/measure/bind-root-only`,
  `holder_cwd=/measure/outside-root-only` and `holder_descriptors_naming_the_clone=0`.
  The unmount answered 16 and 0 after the holder was ended.
- an unheld control line added to `stopped`,
  `lazy-bind`,
  `zfs-lazy-destroy` and `zfs-unmount-force`,
  which had none;
  the last of them is the positive control that `zfs unmount -f` succeeds on an unheld dataset,
  where run 4 had only its refusal.

## `the-arms-in-the-guest-run-5-with-the-mapping-arm-still-confounded.txt`

The pass before run 6,
kept because it is the red run 6 was written to answer.
It has the same two new arms,
and its mapping arm reported `holder_descriptors_naming_the_file=1`:
a descriptor still named the mapped file after the holder closed its own handle,
so the arm did not yet show a mapping alone.
Every other arm's lines are the same as run 6's.
The cause and the repair are in `the-one-arm-that-read-the-mapping-holders-descriptors.py` and its output below.

## `the-descriptors-of-the-mapping-holder-in-the-guest-run-5b.txt`

One arm run on its own in the same guest,
which printed the holder's every descriptor:

```text
fd=0 -> pipe:[26645]
fd=1 -> pipe:[26659]
fd=2 -> pipe:[26659]
fd=4 -> /measure/bind-mmap-closed-check/payload
```

That fourth descriptor is a duplicate Python's `mmap.mmap` keeps for the mapping's life,
so a holder built on that module holds the file open however early it calls `close()`.
The repair is in the script:
the arm now calls `mmap(2)` itself through `ctypes`,
closes the descriptor it opened,
and reads the first bytes through the address the call returned,
which is why run 6 reports `holder_descriptors_naming_the_file=0`
and `the_bytes_the_holder_read_through_the_mapping='payload '`.

## `the-one-arm-that-read-the-mapping-holders-descriptors.py`

That one arm,
exactly as it ran,
with its own control line
(`control_unmount_errno=0` before the holder),
the descriptors above,
the mapping's line from `/proc/<pid>/maps`,
the held unmount's errno 16 and the 0 after the holder was ended.

## `the-probe-script-with-the-isolated-arms.py`

The script run 5 and run 6 pushed:
the script of run 4 with two arms added and four controls added.
Nothing in it touches a pool of any host:
the pool it makes is a file inside the guest.

## `the-probe-script-that-ran-in-the-guest.py`

The script exactly as run 4 pushed it,
kept unaltered,
and the script runs 5 and 6 were made from.
Its own docstring names a page path that does not exist:
the file is kept as it ran,
and the page it fed is `cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md`,
whose name in the script is the name the page had at the time,
which rule `WR6` keeps rather than rewriting here.

## `the-arms-in-the-guest-run-4.txt`

The pass of 2026-11-30 that the page's third revision rested on.
It is the pass the gate read found two arms short and four controls short of what the page claimed.
They are:
its `mmap-shared` and `mmap-private` holders kept the file open as well as mapped,
its `root-chroot` holder set its working directory inside the mount,
`stopped`,
`lazy-bind`,
`zfs-lazy-destroy` and `zfs-unmount-force` printed no unheld control line,
and its `lazy-bind` arm's field `the_holder_reads_through_its_cwd_after_lazy` read `cwd=/`,
which names no place the holder stands.

## `the-arms-in-the-guest-run-1-first-pass.txt`

The probe's first pass,
kept because it is the probe's own red:
its session-leader arm passed the mode word in the wrong argument,
so every one of its three arms ran the default and the child died in all of them,
and its lazy-detach arm read the detached copy through a fresh path rather than through the holder's working directory.
The page's session-leader section rests on run 6,
not on this file.
Runs 2 and 3 were passes between run 1 and run 4 on the same day,
each changing one arm's argument until the session-leader arm ran the mode it named;
neither was kept,
and neither carried a claim the page rests on.

## `check-the-quotations.py`

The checker the page's quotations are compared with.
It began as a copy of the checker at
`doc/planning/cli-git-zfs-two-forces-and-the-holders-an-account-cannot-see-evidence/check-the-quotations.py`,
and this revision mends it,
because the copy had two silences:

- its marker pattern needed `START-END`,
  so a marker citing one line was never compared,
  and the page carried one;
- a marker with no block after it was passed over,
  so a block that fell out of a passage left nothing behind to fail.

It now accepts `path:LINE`,
fails a marker with no block,
prints one line per marker it compared,
and fails the run when the number of markers and the number of comparisons differ.
Its run at the commit that carries this text is `the-quotation-checkers-run.txt`,
which ends `quotations checked: 14, mismatched: 0`.

## `the-quotation-checkers-run.txt`

The checker's whole output on the page,
run from the worktree's root as

```sh
python3 -I doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-evidence/check-the-quotations.py doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md
```

Every marker it found is a marker it compared,
which the count at the end states,
and every comparison passed.
