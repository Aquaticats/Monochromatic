# File transfer

`mvm push` and `mvm pull` use the default route recorded in `meta.json` as `fileTransfer`.
An absolute Windows path on a drive outside the share selects the guest agent even when a share exists.

## Shared directory

When libvirt can run `virtiofsd`,
the VM gets a `shared/` directory on the host,
mounted in the guest at `/mnt/shared` (Linux) or `Z:\` (Windows).
Push copies the host file into that directory and pull reads from it.
Linux uses the file name of the guest path.
`mvm --backend libvirt push dev-01 ./setup.sh /any/dir/setup.sh` puts the file at `/mnt/shared/setup.sh`.

On Windows and ReactOS,
`setup.ps1`,
`Z:\setup.ps1` and `z:/setup.ps1` name the same shared file.
The shared drive accepts files directly at its root.
For an absolute path on another drive such as `C:\Temp\setup.ps1`,
the [guest agent](#guest-agent) opens that exact file inside the running guest.
Its parent directory must exist.
If the agent cannot transfer the file,
the command reports the failure and leaves the share alone.
Quote Windows paths in a shell that interprets backslashes.

```sh
# package/mvm/cli/doc/moving-files-in-and-out-of-a-machine.md
mvm --backend libvirt push win ./setup.ps1 'C:\Temp\setup.ps1'
mvm --backend libvirt pull win 'C:\validate\logs\all-logs.zip' ./all-logs.zip
```

## What a destroy does with the shared directory

The `shared/` directory is where a guest's files land.
A file a person pushed,
and a file the guest wrote,
sit in the machine's folder rather than in a folder of their own.
`mvm destroy <name>` removes the machine's whole folder,
the shared directory and every file inside it included,
because the folder is the machine's scratch area,
not a place a person keeps work of their own.
The destroy says how many files went with it before they go,
so a file that was still wanted is named rather than silently lost.
A person who wants one pulls it first:

```sh
# package/mvm/cli/doc/moving-files-in-and-out-of-a-machine.md
mvm --backend libvirt pull dev-01 /mnt/shared/setup.sh ./setup.sh
```

The other way was weighed and not taken:
a destroy that kept the folder when `shared/` held anything,
and printed where it stood.
Its cost is the defect this section closes:
every machine whose guest wrote a file keeps a folder for as long as the host lives,
and no listing names it,
which is what issue 6717 reports.
The owner's veto on this pick is closed by "Pick stands (Recommended)" in
`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
Group 17.

## Guest agent

When libvirt finds no `virtiofsd`,
a domain with the share would not start
(`Unable to find a satisfying virtiofsd`).
mvm asks libvirt before defining the domain,
by converting a minimal domain with `virsh domxml-to-native`,
and then defines the VM without the share and without the shared memory backing the share needs.
Push and pull read and write the guest's own files through the QEMU guest agent:

- The guest path must be the file's full path in the guest,
  such as `/tmp/setup.sh` or `C:\Windows\Temp\setup.ps1`.
  Its directory must exist;
  the agent does not create directories.
- Paths with spaces and non-ASCII characters need no quoting,
  because the agent opens the path itself and no guest shell is involved.
- The file travels in chunks,
  one `virsh` call each:
  96000 bytes per write and 1 MiB per read.
  A push is therefore slow where each `virsh` call is slow,
  as it is through the Flatpak;
  measured rates are in `doc/handover/mvm-flatpak-libvirt.md` in the repository root.
- A chunk whose call gets no answer is sent again at the same position,
  for as long as the domain runs and the agent's silence lasts less than five minutes.
  A guest under load can leave the agent silent for minutes.
  When a push stops midway,
  the error says how many bytes arrived,
  and the guest file is incomplete until the push is repeated.
- After a transfer,
  the size the guest reports must equal the number of bytes moved.
- `mvm pull` holds the whole file in memory.

## Beam backend

`mvm --backend beam push` and `mvm --backend beam pull` move files over `beam vm exec`,
because every machine is made with `--no-ssh` and carries no SSH key.
A push below one mebibyte streams raw bytes into one `cat` call in the guest.
A larger push splits the host file into at most eight gzip-compressed ranges,
sends those ranges in parallel `beam vm exec` calls,
decompresses each into a temporary guest file,
and joins them into the destination.
A failed range or join removes the temporary range files.
A pull reads gzip-compressed base64 chunks of at most ten mebibytes of guest file each,
which keeps the worst-case JSON answer below the CLI's sixteen-mebibyte message limit,
and decompresses them on the host in file order.
Every chunk must have the length the file's size gives it:
one that comes back short is read once more,
and a second short one ends the pull with both lengths and what the machine said,
without writing a file on the host.
A file that grows while it is pulled arrives as long as it was at the start.
The measurements,
the decomposition of the old push's time,
and the host and guest tools are in [the Beam file transfer measurements][beam-file-transfer-measurements].

[beam-file-transfer-measurements]: what-makes-moving-files-to-and-from-a-beam-machine-faster.md
