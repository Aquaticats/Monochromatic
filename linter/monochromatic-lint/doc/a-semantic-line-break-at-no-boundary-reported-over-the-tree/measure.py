#!/usr/bin/env python3
"""Measure one lint run's wall time, its peak resident memory and its exit status.

What it prints, one line to standard output:
`<label> elapsed_s=<seconds> maxrss_kib=<kibibytes> exit=<status>`

Why a wrapper and not the shell's `time`:
the shell built-in reports no memory,
`/usr/bin/time` is not installed on this machine,
and `getrusage(RUSAGE_CHILDREN)` after one waited-for child is that child's own peak.
Each measurement runs in a fresh process of this script,
because the peak of `RUSAGE_CHILDREN` is the largest any child of this process reached,
so a second measurement in the same process would inherit the first one's peak.

The label says which arm and which round, so an interleaved series can be read back.
"""

import resource
import subprocess
import sys
import time

def main() -> int:
    if '--' not in sys.argv:
        print(__doc__, file=sys.stderr)
        return 2
    split = sys.argv.index('--')
    if split != 3:
        print('usage: measure.py <label> <stdout-path> -- <command> [arguments]', file=sys.stderr)
        return 2
    label, stdout_path = sys.argv[1], sys.argv[2]
    command = sys.argv[split + 1:]
    with open(stdout_path, 'wb') as sink:
        started = time.monotonic()
        completed = subprocess.run(command, stdout=sink, stderr=subprocess.DEVNULL)
        elapsed = time.monotonic() - started
    peak = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    print(f'{label} elapsed_s={elapsed:.3f} maxrss_kib={peak} exit={completed.returncode}')
    return 0

if __name__ == '__main__':
    sys.exit(main())
