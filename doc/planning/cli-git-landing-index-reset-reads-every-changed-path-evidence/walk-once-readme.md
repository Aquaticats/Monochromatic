# What the round of 2026-12-01 measured, and how to repeat it

These files are the walk's measurement of 2026-12-01 on a rented `c3-16-flex` machine,
with the mended walk of branch
`fix/git-policy-cli-issue-6744-a-landing-reads-the-commits-tree-once-and-not-once-for-every-changed-path`
beside the walk it mends,
both in one round.
Every file here is unapproved and non-final.

- `counters-mended.patch` adds the page's counters to a checkout of the branch's own tree:
  `SCRATCH-MEASURE` on the service's standard error,
  one line a landing,
  with the trees its walk read and the entries they parsed.
  The measurement build is never committed.
- `counters-and-the-walk-before-it.patch` adds the same counters to a tree that also carries
  `index_reset_tree.rs` from `7a3ea8b1b0`,
  which is `main`'s file before the mend,
  and the test-only counter the branch's control reads.
  The two patches applied to one checkout differ in the walk and in nothing else,
  which is what makes the comparison a comparison.
- `run-on-the-rented-machine.sh` is what the machine ran:
  it applies each patch to its own copy of the pushed snapshot,
  builds both with `cargo build --locked --offline --release --bin monochromatic-git-policy-cli`,
  runs the branch's control against the walk from before the mend and then against the mend,
  and runs the measurement over the page's three shapes,
  4 passes each,
  the two builds alternating which goes first.
- `measure-alone-on-the-rented-machine.sh` is the measurement on its own,
  which is what a second run needs once both builds stand:
  the socket of a service is bound under the runtime directory,
  and that directory must be short
  (`~/rt` on the rented machine,
  because `monochromatic-git-policy-cli` plus an instance name is already 65 bytes).
- `walk-once-measure.py` is the measurement.
  The page's own script is TypeScript and a rented machine has no Node,
  so the shapes,
  the opt-outs,
  the two repositories an arm,
  one service an arm and the alternating passes are written again in the image's own Python.
- `measured-2026-12-01-walk-once-two-builds.out` is its output:
  every pass's two times,
  every landing's `index_update_ms`,
  `lock_hold_ms`,
  `walk_ms`,
  `names`,
  `tree_reads` and `tree_parsed_entries`,
  and one summary an arm and shape.
- `measured-2026-12-01-walk-once-red-and-green.out` is the control's own two runs:
  red against the walk from before the mend,
  with `the walk read 68 trees for 34 names`,
  left 68 and right 3,
  and green against the branch's tree,
  in the same call.

No host name,
machine identifier,
address or identifier of the machine stands in any of them:
the traces of the two runs were searched for the 8-4-4-4-12 hexadecimal shape and for an address,
and the only hits were nextest's own run identifiers,
which are written here as `<identifier>`.

## What the two builds were

Both were `0.6.1-alpha.59` of this crate at the branch's commit,
built by the same cargo line on the same machine,
the second with `index_reset_tree.rs` from `7a3ea8b1b0` in place of the branch's.
The fixture,
the commits either arm makes and the opt-outs are the page's own,
taken from `landing-cost-beside-native-git.ts`.

## Two probes on the workstation, and what they did not measure

While the provider was refusing machines,
this round made two probes here against the installed release `0.6.1-alpha.57`,
whose `index_reset_tree.rs` is `main`'s:

- one landing of the `-a` shape through `walk-once-measure.py` itself,
  one pass,
  no second build,
  no counters in that build:
  it answered `index_update_ms=2715`,
  `lock_hold_ms=2719`,
  a wrapped command of 3,738.9 ms and native Git's of 383.7 ms.
  That is the script working end to end and one landing's lock time on this host;
  it is not a figure of the page,
  because it is one pass and the build carries no counter.
- a probe that would have counted the walk's tree reads with `strace` instead of with counters measured nothing:
  the service it started under `strace` exited 3 before it read an object,
  the client's landing still happened under another service,
  and the trace therefore holds no tree read of that landing.
  It is named here rather than explained away,
  and no count of this round rests on it.

## What a reader cannot get from these files

The two walks' own hot-loop attribution:
the counters say how many trees were read and how many entries parsed,
and the walk's milliseconds say what that cost on this machine,
but nothing here separates the parsing from the descent's own byte comparisons.
A shape whose trees are deeper would,
and none was measured.
