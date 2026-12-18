# What makes moving files to and from a Beam machine faster

Status:
unapproved and non-final.
A Pi run wrote this on 2026-12-18T14:34:15-05:00,
and its report cites no owner acceptance.
What is done:
`mvm --backend beam push` compresses a host file of at least one mebibyte into
at most eight gzip ranges,
sends those ranges in parallel over `beam vm exec` standard input,
decompresses them into guest range files and joins them;
a failed range or join removes the temporary range files.
`mvm --backend beam pull` reads gzip-compressed base64 chunks of at most ten
mebibytes of guest file each and decompresses them on the host in file order.
The README beside the package records the routes.
What is checked:
real Beam invocations against a 4 vCPU,
8 GiB spot machine of the round's `vf` prefix,
made through the built control CLI from the branch's base commit and the
changed CLI from the worktree,
with the same 104,857,600-byte payload of the public repository's git archive;
the push runs interleaved control and changed in one round;
the package's built tests,
type check and oxlint;
the stand-in controls in `beam-backend.unit.test.ts` and `beam-parts.unit.test.ts`.
What is open:
the changed pull still starts one `beam vm exec` per chunk, so a much larger
file may need a concurrency cap;
why Beam's guest process manager refused the old seventeen-call pull and
whether ten calls always avoid it;
and whether a guest without the `gzip` binary would need another route.

## What the old transfer did

`beamPush` streamed the host file's raw bytes into one
`beam vm exec --json ... sh -c 'cat > "$1"'` call on standard input.
The Beam CLI itself stages that input in a guest temporary file in four-mebibyte
upload requests before the guest command runs.
`beamPull` ran `stat` and then one `beam vm exec` per six-mebibyte chunk,
each returning raw base64 on standard output,
all chunks at once through `Promise.all`.

## Where the old push spent its time

The payload was 104,857,600 bytes from the public repository archive.
Three control pushes before any change took 172.839 s, 175.128 s and 152.740 s.

Measured on the same machine in the final round:

- Connection setup:
  `mvm --backend beam exec ... -- true` took 3.045 s, 2.458 s and 2.008 s,
  and direct `beam --no-input --json vm exec ... true` took 2.754 s, 2.331 s
  and 2.300 s.
- Machine disk:
  a guest `dd` of 100 MiB with `conv=fsync` took 165 ms to write and 5.9 ms to
  read back.
- Compression:
  the host has `gzip` and `zstd`,
  while the guest has `gzip` and neither `zstd` nor `xz`.
  `gzip -1` reduced the payload to 38,392,120 bytes,
  `gzip -6` to 35,888,955 bytes,
  and host `gzip -6` took 1.637 s, 1.445 s and 1.694 s.
  In the guest, `gzip -6` compressed the 100 MiB file in 1.390 s and
  decompressed it in 0.287 s.
- Transfer tool:
  direct `beam --no-input --json vm exec ... sh -c 'cat > /dev/null'` with the
  same payload on standard input took 157.672 s.

So connection setup and the machine's disk are seconds and milliseconds,
and almost all of the old push's time was the Beam CLI's serial upload of the
raw 100 MiB through `beam vm exec`.

## What the new transfer does

- A push below 1,048,576 bytes keeps the raw streamed `cat` call.
- A larger push splits the host file into at most eight ranges of at least four
  mebibytes each,
  compresses each range with gzip on its way to the child's standard input,
  sends the ranges in parallel `beam vm exec` calls,
  decompresses each range into a guest range file,
  and joins the range files into the destination before removing them.
- A pull reads at most 10,485,760 guest bytes per chunk through
  `dd ... | gzip -c | base64` and decompresses each chunk on the host.
  Ten mebibytes of gzip output stays below the CLI's sixteen-mebibyte message
  limit even for incompressible bytes.
- `runBeam` pipes a supplied readable stream into the child's standard input,
  because only a stream with an underlying file descriptor can be passed to
  `child_process` directly.

## Measurements against the control

The same 104,857,600-byte payload, same round, alternating control and changed
CLI, with the guest file's SHA-256 matching the host payload after every run:

- Round 1: control 108.005 s, changed 23.977 s (4.50 times faster).
- Round 2: changed 18.343 s, control 117.371 s (6.40 times faster).
- Round 3: control 129.524 s, changed 33.481 s (3.87 times faster).

The control median was 117.371 s and the changed median was 23.977 s;
the three paired speedups are 4.50, 6.40 and 3.87.
Before the change, three control runs took 172.839 s, 175.128 s and 152.740 s.

Pull on the same 100 MiB file:

- The old control pull failed all three runs after 68.205 s, 89.888 s and
  68.487 s with
  `the beam command for vm exec printed no JSON (exited 1): Error: Failed to execute command`.
  Those three failure logs are kept under the run's scratch folder.
- The changed pull returned the same 100 MiB file in 67.199 s in the final
  round, and an earlier standalone run took 35.209 s;
  its hash matched the payload both times.

Pull on the first 10,485,760 bytes of the same payload, alternating control and
changed in the same round, with matching hashes:

- Round 1: control 14.135 s, changed 21.366 s.
- Round 2: changed 23.923 s, control 18.989 s.
- Round 3: control 27.171 s, changed 21.441 s.

The control median was 18.989 s and the changed median was 21.441 s;
the control's own spread was 14.135 to 27.171 s,
so no gain is shown on a file that fits in one chunk of ten mebibytes.

## What was left out

- SSH, `beam vm scp` and `beam vm sync` were not used:
  every machine is made with `--no-ssh`,
  and no key, password or token goes to a machine.
- `zstd` was not sent to the guest;
  the guest has no `zstd` binary.
- A push range has no retry of its own;
  a failed range reports its error and cleans up the temporary ranges.
