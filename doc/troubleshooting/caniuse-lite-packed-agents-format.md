# caniuse-lite 1.0.30001827 packed agents.js differently, breaking the Rust literal parser at byte 5501

## Investigation status at 2026-12-17

Agent investigation and fix,
no owner decision beyond the existing browserslist decision.
`package/browserslist/core-rust` now reads both packed shapes,
including signed numbers.
The publisher changed the data format on purpose;
nothing was filed upstream.

## Symptom

On 2026-12-17,
`monochromatic-browserslist update` with an empty cache and the real npm registry
printed:

```text
caniuse-lite data/agents.js: unexpected byte; not in the literal subset (byte offset 5501)
```

and exited 1.
The same command worked against the committed old revision
`caniuse-lite` 1.0.30001820,
while every release from 1.0.30001827 through today's 1.0.30001835 failed.
`resolve` also fails when a cache is empty,
because loading the pinned tarballs decodes `agents.js` before selecting versions.

## Root cause

The packed format changed in
[upstream commit `2192e0ac` "Keep agents data by version position"][packer-commit]
(2026-11-12),
published first as `caniuse-lite` 1.0.30001827 (2026-11-22).
The unpacker and data at that commit are the source trace:
[`dist/unpacker/agents.js` lines 15 to 60][unpacker],
and [`data/agents.js` line 1][data-agents].

Three changes are in the JavaScript literal subset:

- `A` (usage) is an array aligned with the released versions
  instead of an object keyed by version:

```js
// caniuse-lite/dist/unpacker/agents.js:15-22
function unpackUsage(versions, packed) {
  // Usage is an object if its versions are different from the agent versions
  if (!Array.isArray(packed)) return copy(packed)
  return versions.reduce((usage, version, index) => {
    usage[version] = packed[index]
    return usage
  }, {})
}
```

- `C` (versions) mixes numeric empty-slot counts with space-separated version names:

```js
// caniuse-lite/dist/unpacker/agents.js:39-53
function unpackAgent(packed) {
  // Versions are stored as strings of space-separated versions
  // and numbers of empty cells between them
  let versions = []
  let released = []
  packed.C.forEach(item => {
    if (typeof item === 'number') {
      for (let i = 0; i < item; i++) versions.push(null)
    } else {
      item.split(' ').forEach(version => {
        versions.push(version)
        released.push(version)
      })
    }
  })
```

- `F` (release dates) stores deltas in days from one entry to the next,
  so an entry can be a negative number:

```js
// caniuse-lite/dist/unpacker/agents.js:24-37
function unpackReleaseDate(versions, packed) {
  if (!Array.isArray(packed)) return copy(packed)
  // Dates are stored as a number of days since the previous release
  let days = 0
  return versions.reduce((dates, version, index) => {
    if (packed[index] === null) {
      dates[version] = null
    } else {
      days += packed[index]
      dates[version] = days * DAY
    }
    return dates
  }, {})
}
```

The first browser entry of [`data/agents.js`][data-agents] in 1.0.30001827 and 1.0.30001835 reads:

```js
// caniuse-lite/data/agents.js:1 (excerpt)
module.exports={A:{A:[0,0,0,0,0,0,0.165088],B:"ms",C:[156,"5.5 6 7 8 9 10 11",3],E:"IE",F:[11138,423,1878,883,725,540,408]},...
```

At byte 5501 of today's file,
the byte that the old parser refused is the minus sign in the release-date delta array of Edge (`E`):

```text
// caniuse-lite/data/agents.js:1 (around byte offset 5501)
...,63,42,126,49,-1,102,40,48,77,49,39,3,49,null,null]
```

The old parser's number token accepted only digits and dot,
so `-1` was an unexpected byte.
The file has three such numeric negative literals,
`-1`,
`-15` and `-2`,
all in `F` arrays.
The old shape existed through 1.0.30001826.

The other files of the package changed in the same release:
[`data/agents.js`][data-agents] uses the packed shape above,
`data/features/*.js` and `data/regions/*.js` switched to compressed string tables,
`featureSupport.js` and `regionVersions.js` were added,
and `versionGroups.js` was removed.
`data/browsers.js` and `data/browserVersions.js` keep their previous JavaScript object shape
and contain no negative numeric literals.
`package/browserslist/core-rust` reads only `agents.js`,
`browsers.js`,
`browserVersions.js` and `node-releases`'s `envs.json`.

## Verification

Versions tested:
the pre-change cache used by the old parser,
`caniuse-lite` 1.0.30001820 and `node-releases` 2.0.61;
the newest published at the investigation,
`caniuse-lite` 1.0.30001835,
integrity `sha512-IG9v1v4TDMba/t3JZ1D1z1N+t2WIkFg3OnHbYwKR0tgbFbDK86BjYKUF1tPV4AzSESzvrSEDCPHvNs6oL5oyww==`,
and `node-releases` 2.0.69;
and every downloaded release between them
(1.0.30001827 through 1.0.30001835 have the new shape,
1.0.30001826 and older have the old shape).
Mozilla product-details answered `153.9.0esr`.

Reproduce the original failure on the base commit before the parser fix:

```sh
# repository root
git worktree add --detach .claude/worktrees/caniuse-format-repro cb66609eb52
cd -- .claude/worktrees/caniuse-format-repro/package/browserslist/core-rust
mise run //package/browserslist/core-rust:build
mkdir --parents "${HOME}/temp/agent/caniuse-format-repro"
chmod 700 "${HOME}/temp/agent/caniuse-format-repro"
target/release/monochromatic-browserslist update \
  --lock "${HOME}/temp/agent/caniuse-format-repro/lock.json" \
  --cache-dir "${HOME}/temp/agent/caniuse-format-repro/cache" \
  --registry https://registry.npmjs.org
```

That command printed the error in `Symptom` on 2026-12-17.
With the fix,
the same command against the current branch rewrites the lock:
`caniuse-lite` 1.0.30001835 and `node-releases` 2.0.69.

Accepted patterns,
verified by `mise run //package/browserslist/core-rust:test`
and `mise run //package/browserslist/core-rust:test:live`:

- The old `agents.js` shape with string version codes still decodes.
- The new `agents.js` shape with numeric slot counts and space-separated names decodes,
  and `released` cuts the same three trailing slots.
- Signed numbers in the literal subset decode,
  including `-1`,
  `-15`,
  `-2` and `-0`.
- The real 1.0.30001835 files decode and resolve the repository config to
  `and_chr 159`,
  `and_ff 162`,
  `android 159`,
  `chrome 159`,
  `firefox 153` and the `node 26.x` list.
- `resolve` over npm `browserslist` 4.29.5 with the same tarballs matches on the repository config,
  the seven lines alone,
  comments,
  duplicates,
  empty config and the pre-release-filtered Node.js list.

Refused patterns,
verified by the rejection tests:

- A fractional or negative count in a new-shape `C` array.
- A count larger than the file's byte count.
- An empty version list or doubled space in a new-shape `C` string.
- A null entry in a new-shape `C` array.
- A new-shape browser whose `A` is neither an array nor an object.
- A numeric slot in an old-shape browser without an array `A`.
- JavaScript keywords such as `true`,
  unknown identifiers,
  strings with escapes and trailing commas in the literal parser,
  each naming the file and byte offset.

## Verified workarounds

The crate carries the parser fix:

- `package/browserslist/core-rust/src/js_literal.rs` accepts an optional leading minus before an integer or plain
  decimal.
  A lone `-` or `-.5` still fails with a byte offset named in the file.
  The tradeoff is that signed numbers are accepted anywhere in the three packed files,
  not only in `F` arrays;
  the semantic decoder still bounds every value it expands.
- `package/browserslist/core-rust/src/caniuse.rs` selects the decoder by the type of the browser's `A` field:
  an array means the packed shape (numeric `C` slot counts plus space-separated version names),
  an object means the old code table.
  Numeric slot expansion is bounded by the byte length of `agents.js`,
  so a one-number file cannot allocate unbounded slots.
  The tradeoff is that the decoder refuses a number in `C` unless `A` is an array,
  which rejects a hybrid file rather than guessing which shape was meant.
- `monochromatic-browserslist check` fetches and decodes the newest registry release and exits 0 with a skip line when
  the network is unreachable or answers non-200,
  while failing on data the parser refuses.
  Its `mise` task runs inside `lint:clippy`,
  which the daily update discovers and runs for this package;
  an npm outage therefore does not turn a push or the daily check red,
  and a packed-file change fails the check with the file and byte offset.

The change to `src/caniuse.rs` and `src/js_literal.rs` is tested by
`decodes_the_new_packed_shape`,
`rejects_malformed_new_shape_slots`,
`accepts_negative_numbers` and `rejects_number_deviations`.
The check command and the skip on network failure are tested by
`check_reads_the_live_registry`,
`check_skips_when_the_registry_is_down`,
`check_fails_on_unreadable_data`,
`live_check_reads_and_skips_when_the_network_is_down` and
`live_check_reports_unreadable_data`.

## What does not work

- Running the packed JavaScript with a JavaScript engine was rejected:
  it executes third-party publisher code and the crate's rule is a literal subset parser.
- Treating `-` as a string or skipping `F` without parsing it fails:
  the byte is part of the JavaScript literal envelope and the literal parser must read the whole file.
- Keeping the old decoder and only changing the error message would leave `update` and cold-cache `resolve` unable to
  read every release since 1.0.30001827.
- Reading the compressed feature and region files is unnecessary for these seven query lines;
  `agents.js`,
  `browsers.js` and `browserVersions.js` carry all version data the subset uses.

## Upstream filing decision

Nothing was filed,
and no draft was kept.
The change was an intentional packer and unpacker update whose output the commit message reports as
byte-identical to the old unpacker;
the fault was our narrower parser,
not the publisher's data.

1.  Upstream fault:
    no.
    Commit `2192e0ac` deliberately changed the packed format and updated `dist/unpacker/agents.js` to read both shapes.
2.  Feasibility:
    upstream already supports the shape;
    no fix is requested.
3.  Supported use case:
    this is consumer data produced by the package's own packer and read by its unpacker.
4.  Contribution acceptance:
    not assessed because no filing is proposed.
5.  Maintainer intent:
    the commit message states the change's purpose and byte-identical output.
6.  Prototype:
    the consumer-side parser fix is in this repository;
    no upstream patch is needed.

The `.out-of-scope/` directory has no caniuse-lite or browserslist exemption.
`gh search issues --repo browserslist/caniuse-lite "packed agents.js"`
and `gh search prs --repo browserslist/caniuse-lite "agents.js packed"`
returned no matches on 2026-12-17.
The automatic prototype condition does not hold because upstream fault fails.
No recommendation to file is made,
so there is no poster-risk decision to record.

## Check limits

The external source links in `Root cause` were loaded in `agent-browser` on 2026-12-17:
the unpacker page at commit `2192e0ac` showed lines 1 to 69 and contained
`packed[index] === null`,
`item.split` and `unpackUsage`;
the data page showed the packed `A` arrays,
`C` counts and space-separated version strings.
The runner's `conformance:regenerate` podman step was attempted on 2026-12-17 and failed because the container could not
change into the linked worktree path (`No such file or directory`);
the fixtures and `conformance/expected.json` were generated with the same npm `browserslist` 4.29.5 and the locked
tarballs outside the container instead,
and the Rust conformance suite passed against them.

[packer-commit]: https://github.com/browserslist/caniuse-lite/commit/2192e0ac2313ac045777f98478cb7f96cbdaac9b
[unpacker]: https://github.com/browserslist/caniuse-lite/blob/2192e0ac2313ac045777f98478cb7f96cbdaac9b/dist/unpacker/agents.js#L15-L60
[data-agents]: https://github.com/browserslist/caniuse-lite/blob/2192e0ac2313ac045777f98478cb7f96cbdaac9b/data/agents.js#L1
