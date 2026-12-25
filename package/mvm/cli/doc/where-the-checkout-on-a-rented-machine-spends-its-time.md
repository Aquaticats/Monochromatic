# Where the checkout on a rented machine spends its time

Status:
unapproved and non-final.
A Pi run did this investigation on 2026-12-25,
decided the ranking and wrote this page;
the owner accepted none of it.
What is done:
two runs with prefix `kt` on Google Cloud measured the checkout in the guest,
one from a fresh disk and one from the kept disk with its type comparison bypassed,
and a defect that keeps the current source from attaching the kept disk was measured and recorded here.
What is open:
the 534 s checkout named in the brief was not reproduced on a kept disk without build folders,
so the scaling of that number with kept build folders stays unmeasured.

## What the code does

`mvm --backend gcloud run-commit` runs `runCommitSetupScriptOf` from
`package/mvm/cli/src/backend/run-commit/run-commit-phase-scripts.ts`.
The checkout mark is written after these steps:
`chown --recursive` of the checkout and lock folder,
a shallow `git fetch --depth=1` and `git checkout --force --detach` when `HEAD` differs,
`git reset --hard`,
`git clean --force -d`,
and the line from `remove-ignored-files-no-tool-checks.ts` that removes every ignored file
except `node_modules`,
`target`,
`.pants.d`,
`.gradle` and `.kotlin`.
`GIT_LFS_SKIP_SMUDGE=1` is exported before the checkout.
The kept disk is 20 GiB `hyperdisk-balanced` on the C3 and N4 families and `pd-balanced` on N2,
created without `--provisioned-iops` or `--provisioned-throughput` (`run-commit-machine-args.ts`).

## The defect found first

Google Cloud's `gcloud compute disks list --format=json` names a disk's type as the full resource URL,
for example a string ending `/diskTypes/pd-balanced`.
`diskOfRecord` in `package/mvm/cli/src/backend/gcloud/records.ts` keeps that string as `type`.
`machineTypeBootsFromDiskType` in `package/mvm/cli/src/backend/gcloud/config.ts` compares it with `pd-balanced` or
`hyperdisk-balanced`,
so it answers false for every listed kept disk.
`run-commit-machine.ts` then filters every option in the kept disk's zone out of the ordered options,
and each run creates a fresh disk in another zone.
All four unmodified runs in this investigation showed that behaviour.
A temporary local wrapper around `gcloud` that shortened the listed type to its last path segment,
used only for the second measurement below and not committed,
let the run attach the kept disk.

## Parts, first run on a fresh disk

Measured with the same guest script that behaves like a hand replica of the checkout,
under prefix `kt` on 2026-12-25.
The run reported checkout 41.10 s and tools 18.87 s for the transition to the command phase.

- Shallow fetch of the commit into an empty repository:
  35.69 s.
  It received 49,443 objects (49,443 blobs,
  8,277 trees,
  one commit),
  908,816,631 bytes uncompressed,
  and a 282,790,912 byte object store.
  A later fetch of a different commit into that clone re-downloaded nearly all of it:
  282,672,783 added bytes in 36.01 s,
  with 49,623 blobs,
  8,455 trees and two commits.
- `git checkout --force --detach`:
  4.92 s.
  It wrote 53,572 files,
  1,224,271,555 bytes,
  with 1,452 write I/Os and 127 MB of sectors flushed.
- `git reset --hard` on the real checkout after the setup chown:
  5.48 s.
  The chown changes every file's ctime,
  so Git treats the tree as stat-dirty and rewrites it.
- `git clean --force -d`:
  0.18 s.
- `git ls-files --others --ignored --exclude-standard --directory`:
  0.17 s,
  no paths to delete.
- `chown --recursive` of 66,722 entries:
  0.41 s.
- Git LFS:
  `.git/lfs` held 0 bytes,
  no LFS smudge ran because `GIT_LFS_SKIP_SMUDGE=1` is set,
  and the fetch downloaded no LFS objects.
- Disk:
  peak 280 write I/Os per second and 36 MB per second during the fetch,
  and 407 write I/Os per second and 21 MB per second during the checkout.
  Both are far below the 3,120 IOPS and 170 MiB per second default of a 20 GiB Hyperdisk Balanced.

## Parts, second run from the kept disk

Same prefix `kt`,
same commit,
kept disk attached with the type wrapper described above.
The run reported checkout 9.76 s and tools 18.92 s.

- Shallow fetch and checkout:
  skipped because `HEAD` already equalled the commit.
  A hand fetch of another commit on a clone beside it still took 36.01 s and added 282,672,783 bytes,
  so a new commit still pays the full fetch.
- `chown --recursive` of 66,722 entries:
  0.38 s.
- `git reset --hard` on the real checkout after that chown:
  5.23 s,
  1,854 write I/Os,
  120 MB of sectors,
  and 32.8 s of accumulated write time.
- `git clean --force -d`:
  0.16 s.
- Ignored-file listing:
  0.15 s.
- `git checkout --force --detach` measured by hand on a fresh clone beside it:
  5.02 s,
  53,572 files and 1,224,271,555 bytes.
- Git LFS:
  no object store and no smudge,
  as in the first run.
- Disk:
  280 write I/Os per second and 36 MB per second during the hand fetch,
  and 407 write I/Os per second and 21 MB per second during the hand checkout.

## Cause of the largest measured part

In the first run the largest checkout part is the shallow fetch,
35.69 s of the 41.10 s checkout,
87 percent.
It downloads the whole tree of the single commit,
908,816,631 bytes uncompressed in a 282,790,912 byte pack,
and a second commit re-downloads another 282,672,783 bytes because the shallow clone reuses no objects.
In the second run the largest part is `git reset --hard` after the recursive chown,
5.23 s of the 9.76 s checkout,
because the chown moves every inode's ctime
and Git rewrites the 53,572 tracked files,
flushing about 120 MB.
The 534 s checkout named in the brief did not appear here.
This kept disk carried no `node_modules`,
`target` or `.pants.d` folder,
so the cost of the same chown and reset over a large kept build tree remains unmeasured;
the measured trend is that both operations scale with kept entries and with files Git rewrites.
A local run record from another worktree on this machine at about 19:15 showed a checkout of 1537.75 s
on an N4 machine from a kept disk,
which matches the brief's scale but was not this investigation's run.

## Three changes and their ranking

### 1. Match the kept disk's type after taking its basename

Change `diskOfRecord` in `package/mvm/cli/src/backend/gcloud/records.ts` to keep the last path segment of `type`,
or make `machineTypeBootsFromDiskType` compare basenames.
By measurement this turns a run that booted a fresh disk into a run that booted the kept disk:
checkout fell from 41.10 s to 9.76 s (31.34 s saved on the same commit),
and the fresh disk's tool installation of about 200 s was avoided as well.
Cost:
a few lines of code and a unit test,
no money,
and low risk.
Risk:
a disk of the old type may then be passed to options it cannot boot,
which the existing filter
already handles once the comparison sees the clean name.

### 2. Let the day's image carry the repository objects of that day

The hand fetch of a different commit into a clone that already held the previous commit
still added 282,672,783 bytes in 36.01 s.
An image carrying the repository object store and the previous commit objects would make
`git fetch` send only objects newer than the image,
saving up to about 35 s per run whose commit differs.
LFS files add nothing to this saving:
both runs set `GIT_LFS_SKIP_SMUDGE=1`,
held 0 bytes under `.git/lfs`,
and fetched no LFS objects.
Cost:
a bake step and a larger kept disk or image of at least 282 MB packed,
with the risk that an older image still re-fetches more than a fresh one.
The measured saving is larger than every other code change in the second run,
but smaller than fix 1
on a run that currently misses its kept disk.

### 3. Skip the recursive chown, and stop reset rewriting the tree

The setup script runs as root and the checkout is already root's,
yet it runs `chown --recursive` over the whole checkout before `git reset --hard`.
Measured:
chown 0.38 to 0.41 s,
and the reset after it 5.23 to 5.48 s,
against 1.58 to 1.69 s for a reset with no prior chown on a fresh clone.
Removing the chown when the owner already matches,
or chowning before checkout only when needed,
saves about 4 s on this 53,572 file tree and scales with any kept build folders.
Cost:
one branch and a test,
no money,
low risk.

### Faster disk, weighed and ranked below these

The measured disk reached at most 407 write I/Os per second and 36 MB per second,
under 15 percent of the 20 GiB Hyperdisk Balanced default of 3,120 IOPS and 170 MiB per second.
Google's disk price list read on 2026-12-25 charges $0.08 per GiB-month for Hyperdisk Balanced space,
$0.005 per provisioned IOPS-month above the free 3,000 IOPS,
and $0.04 per MBps-month above 140 MBps.
Adding 3,000 IOPS costs $15 per month per kept disk, and 100 GiB with its default 3,600 IOPS and 290 MBps
bills more than the 20 GiB disk by its extra capacity and performance.
The measured machine rate was $0.01604 per hour for C3 high-CPU 4 spot and $0.01924 per hour for
N2 standard 4 spot, so even a 534 s wait costs about $0.0024 to $0.0029 per run.
A faster disk would save almost nothing on the measured checkout,
whose bottleneck is the network fetch and the Git rewrite rather than disk throughput or IOPS,
so it ranks below all three changes above.

Ranking:
1 > 2 > 3,
because fix 1 saves 31 s and the whole tool install on every repeated run,
change 2 saves about 35 s whenever the commit changes,
and change 3 saves about 4 s on the measured tree;
faster disk saves almost nothing measured and costs money monthly.

## Measurements and limits

Run commands used `launcher exec -- mvm --backend gcloud run-commit --prefix kt --quota-wait-seconds 1800 --vcpus 4 -- ...`.
The first scripted run on a fresh disk reported checkout 41.10 s;
the scripted run on the kept disk reported checkout 9.76 s.
The kept disk template and every machine of prefix `kt` created by this investigation were removed,
and the listing showed none of its template left.
The 534 s case and the cost of chown and reset over a populated `node_modules` or build cache were not measured
on this kept disk,
so their exact contribution stays open.
