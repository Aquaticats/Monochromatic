# The owner's answers of 2026-11-29: the zram rule, `mvm` backends, the old NVMe and memory tests

Status:
the owner's answers,
recorded by the coordinating session of the Git wrapper work.
Each answer is quoted as given.
What the session did about each is stated beside it and is unapproved and non-final.

## The zram writeback mapping keeps its udev rule: "Keep the udev rule (Recommended)"

Answered through the question tool at 2026-11-29T05:17:53-05:00.
The boots of that morning waited 90 s for the writeback mapping and came up without zram swap;
one udev rule marks the mapping ready,
and the restart the owner made afterwards came up with zram and no wait.
The cause,
the rule's text and the proof are in
`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`,
"The boots of 2026-11-29 waited 90 s for the mapping and came up without zram0".

## More at once, and the stacked questions asked when convenient

Typed on the morning of 2026-11-29,
with one gate and no round running:

> Can we parallelize better?
> Oh and you have a lot of questions stacked.
> Ask me whenever it's convenient for you.

The session's reading:
every item that waits for nothing starts in the same turn,
and the questions parked in `doc/handover/questions-for-the-owner.md` go through the question tool in groups,
those that unlock work first,
each once whatever it waits for has returned.
What was started is in `doc/handover/cli-git-rust-implementation.md`,
"Rounds running".

## `mvm` itself refuses a command that names no backend: "Merge the branch (Recommended)"

Asked and answered through the question tool between 05:55:34 and 05:57:54 on 2026-11-29.
The options were the branch as built,
its MCP half alone,
and dropping it;
the first was taken as offered:
every `mvm` command that needs a backend,
`mvm list` among them,
and every MCP tool call names one with `--backend` or `MVM_BACKEND`,
and the MCP tools' `backend` argument is required.

What the session did:
the branch `feat/mvm-cli-a-command-that-names-no-backend-is-refused-and-names-both-ways-of-naming-one`
merged as `14185915d0` at 2026-11-29T05:59:05-05:00,
its second parent the branch's tip `e6eb9f74d1`.
On the merged tree in the main checkout,
`build` and `lint:types` of `package/mvm/cli` and of `package/mcp/mvm` each ended with status 0,
and the built command with no backend answered
`mvm: no backend named: mvm drives hetzner, libvirt, ovh, and MVM_BACKEND or --backend must name one of those`
and ended 1.
The round's whole suite was not run again on the merged tree.

## The old NVMe's Btrfs file system is discarded: "Discard it, no need to even preserve old boot parts."

Asked and answered in the same call.
The question said what a discard destroys:
the old drive's Btrfs file system on its 1 TiB and 689.1 GiB partitions,
whose live files are copied to the 860 drive and whose 27 read-only snapshots of home are not,
by the owner's "Live files only" of 2026-11-28.
The option offered copied the two small old boot partitions first;
the owner's own words strike that step.

The session's reading of those words,
its own and open to correction:
the two Btrfs partitions are discarded;
the 100 MiB FAT partition and the 2 GiB ext4 partition are neither copied nor erased,
and stand as they were,
because the answer says they need not be preserved and does not say to destroy them.

What the session did,
each line a command's output:

- Before:
  both partitions resolved by their partition identifiers to the old drive
  (the model the machine reports for it is `SPCC M.2 PCIe SSD`),
  each read as a locked LUKS volume of its size,
  nothing held either open,
  and neither `/etc/fstab`,
  `/etc/crypttab`,
  the kernel's command line nor any file under `/boot` or `/etc/systemd` named either.
  The copy stood at `/var/mnt/encrypted/old-nvme-live-files-2026-11-28/` with its `home`,
  `root` and `var` folders.
- `blkdiscard --force --verbose` on the 1 TiB partition:
  `Discarded 1100063178752 bytes from the offset 0`,
  status 0,
  ended 2026-11-29T05:58:49-05:00.
- The same on the 689.1 GiB partition:
  `Discarded 739932897280 bytes from the offset 0`,
  status 0,
  ended 2026-11-29T05:58:54-05:00.
- After:
  a probe of each partition finds no file system or encryption signature,
  the first mebibyte of each reads as zeros,
  the 128 GiB swap is still in use at priority 10,
  and zram's backing device is still the 64 GiB writeback mapping.

The partitions stay in the partition table,
empty and unformatted.
What the freed 1.69 TiB becomes was not asked and is not decided;
nothing is formatted there until the owner names a use.
This closes "No partition of the old NVMe is formatted before the owner is asked again"
for those two partitions' contents only.

## No memory tester from the session: "Neither - I would do real memory test runs myself."

Asked and answered in the same call,
as an exception to the rule against synthetic host load:
whether the session installs and runs `memtester`,
installs MemTest86+ as a boot entry,
both,
or neither.
The owner runs real memory tests themself.

So the session installs no tester,
runs no memory or CPU test,
and adds no boot entry;
the rule stands without an exception.
What watches for hardware errors meanwhile,
and what it cannot see,
is in `doc/runbook/hardware-error-watch-on-this-machine.md`.
