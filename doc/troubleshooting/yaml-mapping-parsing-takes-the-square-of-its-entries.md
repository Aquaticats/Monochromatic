# `yaml` 3.0.0-2: parsing a mapping with many entries takes time in the square of its entries

Unapproved and not final.
**Written by Claude** on 2026-12-25.
Done and checked by that session:
the source reading at tag `v3.0.0-2`,
the harness runs on this computer,
the YAML scan of this repository,
the prototype patch and its before and after timings,
and the GitHub duplicate,
work-in-progress and policy searches.
Open:
no person and no model from another vendor reviewed the text;
the upstream test suite,
build,
type checks and `oxlint` did not run;
nothing was filed,
commented or opened upstream.

## Symptom

Nothing fails and every parsed document is correct.
A mapping with many entries takes CPU time in proportion to the square of its entries.
On this computer,
with the workspace's installed `yaml@3.0.0-2`,
the harness under "Harness" printed these best-of-five processor times for
a block mapping,
a flow mapping and a block `!!set`:

```text
  4000 block    24.2 ms flow    21.3 ms set    28.4 ms
  8000 block    83.9 ms flow    83.3 ms set   103.1 ms
 16000 block   337.0 ms flow   329.9 ms set   449.5 ms
```

Each doubling multiplies the time by about four,
where linear work would double it.
A stage split of the block mapping printed lexer 1,
1 and 3 ms,
parser 2,
4 and 7 ms,
and composer 21,
76 and 352 ms for 4,000,
8,000 and 16,000 entries,
so the lexer and parser stay near linear and the composer carries the square.

No YAML file of this repository has a mapping large enough to feel it today.
A scan of every `.yaml` and `.yml` file in the checkout,
including hidden directories,
found these largest mappings:

- `pnpm-lock.yaml`:
  683,455 bytes,
  6,857 mappings,
  largest mapping 963 entries,
  49.6 ms in the saved scan (38 to 57 ms across the day's runs).
- `.github/workflows/push-checks.yml`:
  151,394 bytes,
  479 mappings,
  largest mapping 310 entries,
  7.4 ms.
- `pnpm-workspace.yaml`:
  31,540 bytes,
  20 mappings,
  largest mapping 184 entries (the catalog),
  0.7 ms.
- `.github/workflows/music-player-release.yml`:
  39,937 bytes,
  139 mappings,
  largest mapping 14 entries,
  2.7 ms.
- Every other YAML file here has a largest mapping of 12 entries or fewer,
  and parsed in under 1.1 ms in that scan.

Taking roughly 100 ms as the point a command feels slow,
a single mapping first reaches it at about 8,000 entries,
which is about 320 KB of catalog lines on this computer.
A 16,000-entry mapping is about 0.35 s at the same catalog line shape.
The largest mapping in this repository,
the 963-entry `packages` and `snapshots` tables of `pnpm-lock.yaml`,
is below that by a factor of about eight.
The 184-entry catalog in `pnpm-workspace.yaml` is below 8,000 entries by a factor of about 43.
A file of 683 KB such as `pnpm-lock.yaml` would take about 0.35 s if all of it were one mapping,
but its entries sit in 6,857 small mappings,
so its parse stays at 38 to 57 ms.

### Which programs of this repository pass YAML to the library

- `package/dependency-catalog/core-pnpm/src/parse.ts` imports `parse` at line 11
  and calls it on workspace text at line 207.
  `package/dependency-catalog/cli-tighten` uses it at `src/index.ts:189`,
  and `package/dependency-catalog/cli-cube` declares the package as a dependency.
  Its input is `pnpm-workspace.yaml`,
  whose catalog holds 184 entries and parses in 0.7 ms.
- `package/deps-update/cli/src/exclude-list.ts` imports `parse` at line 9
  and parses workspace text at line 68,
  so it reads the same `pnpm-workspace.yaml`.
- `package/mutation-test/cli-unused-export/src/workspace.ts` imports `parse` at line 20
  and passes it to its manifest reader at line 177,
  which reads the workspace manifest.
- `package/config/pnpr/src/publish-plan.ts` imports `parse` at line 1
  and parses `package/config/pnpr/config.yaml` at line 79.
  That file's largest mapping has seven entries.
- `package/ssg/aquati.cat/src/lib/frontmatter.ts` imports `parse` at line 12
  and parses MDX frontmatter at line 176.
- `package/monorepo-task/core-exec/src/ci-push-checks-workflow-permissions-parse.ts` imports `parseDocument` at line 16
  and reads workflow text at line 310.
  The core-exec unit tests also parse workflow and config YAML;
  the largest workflow file,
  `.github/workflows/push-checks.yml`,
  has a 310-entry mapping and parses in 7.4 ms.
- The root `BUILD` tasks `lint.skills` (line 8956) and `lint.pnpm-overrides` (line 8984)
  call `parse` and `parseDocument` on skill frontmatter and on `pnpm-workspace.yaml`,
  through inline scripts near line 8780 and line 8994.
- No program here parses `pnpm-lock.yaml` with `yaml`.
  `package/pi-shared/subagent-driver/src/reading-the-pnpm-workspace-patterns-and-lock-importers.ts`
  and `package/monorepo-task/pants-build/src/compare-what-two-pnpm-lockfiles-hold-for-a-package.ts`
  read its text with hand-written parsers.

## Root cause

### Step 1: the composer checks every mapping key with `map.has(keyNode)`

`parse` calls `parseDocument` at [`src/public-api.ts` lines 142 to 143][public api parse],
and `parseDocument` at [`src/public-api.ts` lines 74 to 85][public api composer]
builds a `Parser` and a `Composer` and feeds `composer.compose(parser.parse(source))`:

```ts
// src/public-api.ts at tag v3.0.0-2, lines 74 to 76 and 81 to 85
  const { lineCounter, prettyErrors } = parseOptions(options)
  const parser = new Parser(lineCounter?.addNewLine)
  const composer = new Composer(options)

  for (const _doc of composer.compose(
    parser.parse(source),
    true,
    source.length
  )) {
```

[`Composer.compose`][composer compose] calls `this.next(token)` for each token,
and the `document` case at [`composer.ts` lines 182 to 188][composer document case]
hands the token to [`composeDoc`][compose doc]:

```ts
// src/compose/composer.ts at tag v3.0.0-2, lines 163 to 166 and 182 to 188
  ): Document.Parsed<Value, Strict>[] {
    this.docs = []
    for (const token of tokens) this.next(token)
    return this.end(forceDoc, endOffset)
  }

      case 'document': {
        const doc = composeDoc<Value, Strict>(
          this.options,
          this.directives,
          token,
          this.onError
        )
```

[`composeDoc`][compose doc] composes the root value with `composeNode`,
and [`composeNode`][compose node] sends collection tokens to `composeCollection`:

```ts
// src/compose/compose-doc.ts at tag v3.0.0-2, lines 57 to 59
  doc.value = value
    ? (composeNode(ctx, value, props, onError) as Value)
    : (composeEmptyNode(ctx, props.end, start, null, props, onError) as Value)

// src/compose/compose-node.ts at tag v3.0.0-2, lines 64 to 68
    case 'block-map':
    case 'block-seq':
    case 'flow-collection':
      try {
        node = composeCollection(CN, ctx, token, props, onError)
```

In [`src/compose/resolve-block-map.ts` lines 71 to 80][block map check] at tag `v3.0.0-2`,
each mapping item gets a freshly composed key node and is checked for a duplicate before it is stored:

```ts
// src/compose/resolve-block-map.ts at tag v3.0.0-2, lines 71 to 80
    ctx.atKey = true
    const keyStart = keyProps.end
    const keyNode = key
      ? composeNode(ctx, key, keyProps, onError)
      : composeEmptyNode(ctx, keyStart, start, null, keyProps, onError)
    if (ctx.schema.compat) flowIndentCheck(bm.indent, key, onError)
    ctx.atKey = false

    if (map.has(keyNode))
      onError(keyStart, 'DUPLICATE_KEY', 'Map keys must be unique')
```

The flow resolver makes the same call at
[`src/compose/resolve-flow-collection.ts` lines 198 to 200][flow has].
Those two lines are the only calls on a map or set's `has` in `src/compose`.

### Step 2: `YAMLMap.has` scans every entry after its Map lookup misses

[`YAMLMap.has`][yaml map has] first computes the schema's map key and checks the backing `values` Map,
then falls back to a loop over every stored pair comparing key node identity:

```ts
// src/nodes/YAMLMap.ts at tag v3.0.0-2, lines 143 to 152
  /** Check if the mapping includes a value with the key `key`.  */
  has(key: KeyArg<K, V>): boolean {
    let mk = this.schema.mapKey(key)
    if (this.values.has(mk)) return true
    mk = key instanceof Pair ? key.key : isNode(key) ? key : null
    if (mk) {
      for (const p of this.values.values()) if (p.key === mk) return true
    }
    return false
  }
```

The map key of a scalar is its primitive value,
so for a freshly composed scalar key the backing Map misses and the loop runs
at [`defaultMapKey` in `src/schema/Schema.ts` lines 61 to 65][schema defaultMapKey]:

```ts
// src/schema/Schema.ts at tag v3.0.0-2, lines 61 to 65
function defaultMapKey(value: unknown): unknown {
  if (value instanceof Pair) value = value.key
  if (value instanceof Scalar) value = value.value
  return value ?? null
}
```

The fallback sets `mk` to the key node itself.
Every stored pair's `p.key` is a different `Scalar` instance,
so the identity comparison `p.key === mk` is false for every earlier entry.
The first entry scans zero earlier pairs,
the second scans one,
and the last scans N minus one.
The composer therefore performs `N * (N - 1) / 2` identity comparisons for a mapping of N entries,
which is the line whose work grows with the square:

```ts
// src/nodes/YAMLMap.ts at tag v3.0.0-2, line 149
      for (const p of this.values.values()) if (p.key === mk) return true
```

### Step 3: flow mappings and sets repeat the same scan

The flow mapping resolver calls `map.has(keyNode)` at lines 198 and 199.
The `YAMLSet` class has its own identity scan in
[`YAMLSet.has`][yaml set has]:

```ts
// src/nodes/YAMLSet.ts at tag v3.0.0-2, lines 113 to 121
  /** Check if the set includes `value`.  */
  has(value: T | NodeOf<T>): boolean {
    const mk = this.schema.mapKey(value)
    if (this.values.has(mk)) return true
    if (isNode(value)) {
      for (const v of this.values.values()) if (v === value) return true
    }
    return false
  }
```

A block `!!set` is parsed as a block mapping whose node class is `YAMLSet`.
`resolve-block-map.ts` calls `map.add(keyNode)` at [line 127][block map set value]
and [line 146][block map set no value],
and [`YAMLSet.add`][yaml set add] calls `this.has(value)` at line 68 before storing the entry.
A flow `!!set` reaches [`YAMLSet.add`][yaml set add] from [`resolve-flow-collection.ts` line 200][flow set add].
That is why the set column in the harness grows with the square as well.

### Step 4: the fallback became unconditional after the `.values` Map refactor

Commit [`43fe536`][commit 43fe536],
"Use object itself rather than unique symbol as key for object keys",
changed `defaultMapKey` to return the object itself and changed `has` from the defined check to the unconditional scan:

```diff
-    const pk = this.schema.mapKey(key)
-    if (pk !== undefined) return this.values.has(pk)
+    let mk = this.schema.mapKey(key)
+    if (this.values.has(mk)) return true
     mk = key instanceof Pair ? key.key : isNode(key) ? key : null
```

`getPair`,
`keyOf` and `delete` got the same change.
Before that commit those methods scanned only when `mapKey` returned `undefined`.
The identity fallback is still needed for external callers:
a `YAMLMap` created from a JavaScript `Map` with an array key stores the raw array as its Map key,
while the pair's key is a `YAMLSeq` node,
so `has(pair.key)` and `get(pair.key)` need the node identity scan to find that pair.
The parser never has such a pair:
its freshly composed key nodes cannot equal any earlier key node by identity.

Commit [`53b3804`][commit 53b3804],
"Refactor YAMLMap around a .values Map",
removed the `uniqueKeys` option that `yaml` 2.9.1 still had.
The source at tag `v3.0.0-2` has no `uniqueKeys` reference at all:
`git grep --fixed-strings uniqueKeys v3.0.0-2 -- src` prints nothing,
so passing `uniqueKeys: false` to `yaml@3.0.0-2` changes no behavior.

## Verification

### Versions under test

- `yaml@3.0.0-2`,
  resolved from `package/dependency-catalog/core-pnpm` in this workspace,
  whose catalog line in `pnpm-workspace.yaml:236` is `'yaml': '>=3.0.0-2'`.
  The source clone is tag `v3.0.0-2`,
  commit `15aa653fa2b94c4c9041a04964e83b9d794cf345`,
  fetched from the upstream GitHub repository on 2026-12-25.
  Its `src/nodes/YAMLMap.ts` line 149 is the loop quoted under "Root cause".
- `yaml@2.9.1`,
  used only for the pin workaround under "Verified workarounds".

### Harness

Run from the repository root,
where `yaml` resolves.
The script takes an optional module path in `YAML_MODULE`,
defaults to the workspace's installed `yaml`,
and prints best-of-five processor times and correctness checks.

```bash
# doc/troubleshooting/yaml-mapping-parsing-takes-the-square-of-its-entries.md, run from the repository root
node --input-type=module-typescript -e '
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
const specifier = process.env.YAML_MODULE ?? createRequire(process.cwd() + "/package.json").resolve("yaml");
const yaml = await import(specifier.startsWith("/") ? pathToFileURL(specifier).href : specifier);
const entry = (i) => `"package-${i}": "^${i}.0.0"`;
const blockMap = (n) => "catalog:\n" + Array.from({ length: n }, (_, i) => `  ${entry(i)}`).join("\n") + "\n";
const flowMap = (n) => "{ " + Array.from({ length: n }, (_, i) => entry(i)).join(", ") + " }\n";
const blockSet = (n) => "!!set\n" + Array.from({ length: n }, (_, i) => `? package-${i}`).join("\n") + "\n";
const cpuMs = (f) => {
  let best = Infinity;
  for (let round = 0; round < 5; round++) {
    const a = process.threadCpuUsage();
    f();
    const b = process.threadCpuUsage(a);
    best = Math.min(best, (b.user + b.system) / 1000);
  }
  return best;
};
for (const n of [4000, 8000, 16000]) {
  const block = blockMap(n);
  const flow = flowMap(n);
  const set = blockSet(n);
  console.log(
    String(n).padStart(6),
    "block", cpuMs(() => yaml.parse(block)).toFixed(1).padStart(7) + " ms",
    "flow", cpuMs(() => yaml.parse(flow)).toFixed(1).padStart(7) + " ms",
    "set", cpuMs(() => yaml.parse(set, { version: "1.1" })).toFixed(1).padStart(7) + " ms",
  );
}
const codes = (source, options = {}) =>
  yaml.parseDocument(source, options).errors
    .map((error) => error.code).join(",") || "none";
console.log("duplicate block", codes("a: 1\nb: 2\na: 3\n"));
console.log("duplicate flow", codes("{ a: 1, b: 2, a: 3 }\n"));
console.log("duplicate set", codes("!!set\n? a\n? b\n? a\n", { version: "1.1" }));
console.log("mapKey symbol", codes("a: 1\nb: 2\na: 3\n", { mapKey: () => Symbol() }));
console.log("mapKey true", codes("a: 1\nb: 2\na: 3\n", { mapKey: () => true }));
const setDoc = new yaml.Document([1, 2, [3]], { tag: "!!set", version: "1.1" });
const setSeq = Array.from(setDoc.value.values.values()).at(-1);
setDoc.value.add(setSeq);
const objKey = [1];
const mapDoc = new yaml.Document(new Map([[1, 2], ["1", "2"], [objKey, [2]]]));
const pair = Array.from(mapDoc.value.values.values()).at(-1);
console.log(
  "set add existing node keeps size", setDoc.value.size,
  "map has raw object", mapDoc.value.has(objKey),
  "map has node", mapDoc.value.has(pair.key),
);
'
```

Output on the installed `yaml@3.0.0-2`:

```text
  4000 block    24.2 ms flow    21.3 ms set    28.4 ms
  8000 block    83.9 ms flow    83.3 ms set   103.1 ms
 16000 block   337.0 ms flow   329.9 ms set   449.5 ms
duplicate block DUPLICATE_KEY
duplicate flow DUPLICATE_KEY
duplicate set DUPLICATE_KEY
mapKey symbol none
mapKey true DUPLICATE_KEY,DUPLICATE_KEY
set add existing node keeps size 3 map has raw object true map has node true
```

### Failing catalog

- A block mapping of 4,000,
  8,000 and 16,000 entries grows 24.2 to 83.9 to 337.0 ms,
  near four times per doubling.
- A flow mapping of the same sizes grows 21.3 to 83.3 to 329.9 ms.
- A block `!!set` of the same sizes grows 28.4 to 103.1 to 449.5 ms.
- A set or flow mapping whose keys are sequences also grows with the square before the patch:
  a sequence-key `!!set` took 13.7,
  34.3 and 124.8 ms,
  and a sequence-key flow mapping took 12.1,
  33.3 and 109.4 ms at 2,000,
  4,000 and 8,000 keys.
- `uniqueKeys: false` on 3.0.0-2 keeps the square:
  22.9,
  84.5 and 355.4 ms at 4,000,
  8,000 and 16,000 entries.
- `mapKey: () => Symbol()` on 3.0.0-2 keeps the square:
  22.0,
  81.4 and 366.5 ms at the same sizes.

### Clean catalog

- Duplicate keys in a block mapping,
  a flow mapping and a `!!set` each report `DUPLICATE_KEY`.
- `mapKey: () => Symbol()` reports no duplicate error,
  as that option intends.
- `mapKey: () => true` reports two `DUPLICATE_KEY` errors for three keys,
  as that option intends.
- A set built from JavaScript keeps its size when `add` receives its existing collection node,
  a map finds a raw array key and finds the composed node key by identity,
  and all three report the values shown in the harness output.
- Every YAML file of this repository parses without an error from this bug,
  because none has a single mapping near the quadratic size.

## Repository YAML scan

The numbers under "Symptom" come from parsing every YAML file in the checkout with the installed
`yaml@3.0.0-2`,
timing three rounds of `parse`,
then walking `parseDocument` to count maps and the largest `values.size`.
The file list came from `rg --files --hidden -g '*.yaml' -g '*.yml' -g '!node_modules' -g '!.git'`.

## Prototype of the smallest fix

The prototype is [the patch file beside this page](yaml-mapping-parsing-takes-the-square-of-its-entries.patch).
It changes five lines in two files of the library:

- in [`src/compose/resolve-block-map.ts` line 79][block map check]
  and [`src/compose/resolve-flow-collection.ts` line 198][flow has],
  the duplicate check reads the backing Map by `mapKey` instead of calling `map.has(keyNode)`;
- in the two `YAMLSet` branches of [`resolve-block-map.ts` line 127][block map set value]
  and [`resolve-block-map.ts` line 146][block map set no value],
  and in the `YAMLSet` branch of [`resolve-flow-collection.ts` line 200][flow set add],
  the entry is written with `map.values.set(ctx.schema.mapKey(keyNode), keyNode)` after the duplicate check,
  instead of calling `map.add(keyNode)` and letting `add` scan identity again.

Fresh composed key nodes cannot match any earlier key node by identity,
so the identity scan is dead work for the composer in every key shape,
including collection keys.
The public `has`,
`get`,
`getPair`,
`keyOf`,
`delete` and `add` methods
keep their identity fallback for external callers.

The clone at tag `v3.0.0-2` was patched and checked out with the patch,
and the harness was run with `YAML_MODULE` naming the patched clone's `src/index.ts`.
Timings of three interleaved rounds,
alternating the installed `yaml@3.0.0-2` and the patched clone in the same process for a block mapping:

```text
  4000 baseline 36.4/29.6/24.4 ms patched 17.1/12.9/8.9 ms min ratio 2.7x
  8000 baseline 98.7/88.0/98.3 ms patched 18.9/15.6/16.8 ms min ratio 5.7x
 16000 baseline 334.9/405.5/426.6 ms patched 21.4/21.6/29.1 ms min ratio 15.7x
```

The host was loaded during these runs,
so absolute times moved between rounds;
the ratio to the unpatched arm is the claim.
The harness output on the patched clone:

```text
  4000 block     5.8 ms flow     4.9 ms set     4.9 ms
  8000 block     7.8 ms flow     9.8 ms set     9.9 ms
 16000 block    20.6 ms flow    19.6 ms set    18.7 ms
duplicate block DUPLICATE_KEY
duplicate flow DUPLICATE_KEY
duplicate set DUPLICATE_KEY
mapKey symbol none
mapKey true DUPLICATE_KEY,DUPLICATE_KEY
set add existing node keeps size 3 map has raw object true map has node true
```

The sequence-key shapes after the patch measured 8.7,
10.8 and 23.9 ms for the set,
and 12.7,
17.8 and 32.7 ms for the flow mapping,
at 2,000,
4,000 and 8,000 keys.
Duplicate collection keys report no error before and after the patch,
because `defaultMapKey` returns the node itself for a collection key.

## Verified workarounds

### Keep each mapping small

Splitting one 16,000-entry mapping into four mappings of 4,000 entries under four top-level keys
reduced the measured parse from 344.4 ms to 90.5 ms on installed `yaml@3.0.0-2`:

```text
one mapping 16000 344.4 ms
four mappings 4000 each 90.5 ms
```

Tradeoffs:
the document structure changes from one mapping to four,
so a consumer must read all four and merge them,
and every future mapping must stay small or the cost returns.
The repository's guard test
`package/dependency-catalog/core-pnpm/src/catalog-parsing-time-grows-with-its-entries.unit.test.ts`
already fails a catalog whose parse ratio per doubling exceeds 3,
which catches growth before it lands.

### Pin `yaml@2.9.1` and pass `uniqueKeys: false`

The older major line has a working switch that skips duplicate-key checks.
On this computer,
parsing a catalog of 4,000,
8,000 and 16,000 entries took:

```text
2.9.1 default            4000: 75.3 ms  8000: 302.4 ms  16000: 1459.4 ms
2.9.1 uniqueKeys false   4000: 16.9 ms  8000:  33.5 ms  16000:   72.9 ms
```

Tradeoffs:
`2.9.1` lacks the 3.0 `mapKey` option and the `.values` Map collection API,
and this repository's catalog requires `>=3.0.0-2` at `pnpm-workspace.yaml:236`,
so using it needs a manifest and lockfile change.
`uniqueKeys: false` also turns off duplicate-key errors entirely:
`parseDocument("a: 1\nb: 2\na: 3\n")` gives `DUPLICATE_KEY` by default on 2.9.1
and `none` with the option.
`2.9.1` with its default option is slower than `3.0.0-2` (1,459.4 ms against 333.1 ms at 16,000 entries).

### The prototype patch

The patch under "Prototype of the smallest fix" is the workaround for a consumer that can build or patch the library.
Its tradeoff is that it changes the composer's duplicate check to use the map key index directly,
so duplicate detection for a custom `mapKey` that returns a fresh value per call is unchanged,
but the library's public collection methods keep their slower identity fallback for direct callers.
The prototype numbers under "Prototype of the smallest fix" are the verification of this workaround.

## What does not work

- `uniqueKeys: false` on `yaml@3.0.0-2`.
  The option was removed by commit `53b3804`,
  and the source at tag `v3.0.0-2` has no `uniqueKeys` reference.
  The measured times stayed square:
  22.9,
  84.5 and 355.4 ms.
- `mapKey: () => Symbol()` as a way to skip duplicate checks during parse.
  On 3.0.0-2 the `has` fallback still scans every earlier pair after the Map miss,
  giving 22.0,
  81.4 and 366.5 ms,
  and it removes the duplicate-key error.
- Removing the duplicate check in the composer.
  The issue author measured that as fast in [issue #740][issue 740],
  but it drops the YAML duplicate-key requirement the library enforces,
  so it is not a fix for this repository.
- Moving only the caller to `parseDocument` or to the `Composer` stage.
  All three entry points share the same composer functions quoted under "Root cause",
  so the quadratic check is in the shared path.
- Blaming the lexer or the CST parser.
  The stage split measured them at 1 to 3 ms and 2 to 7 ms for the same 16,000 entries.
- A WeakMap identity index is not a dead end;
  it is the approach of upstream [pull request #744][pr 744],
  recorded under "Upstream filing decision".

## Upstream filing decision

### `.out-of-scope/` check

`ls .out-of-scope` lists:
`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codeberg.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`
and `typescript-project-references.md`.
None names `yaml`,
YAML parsing,
mapping keys or a performance class,
so no exemption matches and the 6-constraint check runs.

### Duplicate and work-in-progress search

Searched on 2026-12-25 with `gh search issues --repo eemeli/yaml` and `gh search prs --repo eemeli/yaml`
for the terms `quadratic`,
`performance`,
`YAMLMap.has`,
`resolve-block-map`,
`map.has` and `duplicate keys`.
Two direct hits exist:

- [Issue #740][issue 740],
  "(Performance) Duplicate keys are checked in quadratic time",
  opened 2026-10-30 by JacobLey and still open with the `bug` label and no comments.
  Its body names `YAMLMap#has` and the block mapping duplicate check,
  reproduces the square at 1,000,
  10,000 and 100,000 keys on `yaml@3.0.0-2`,
  and asks for a fix.
- [Pull request #744][pr 744],
  "perf(map,set):
  index node keys in a WeakMap for O(1) identity lookups",
  opened 2026-11-20 by princejain756 and still open.
  It says `fixes #740`,
  adds `src/nodes/util-node-key-index.ts` and changes `YAMLMap.ts`,
  `YAMLSet.ts` and `util-clone-map-or-set.ts`,
  and reports 100,000 keys dropping from multi-second square time to about 164 ms.
  Its body discloses LLM use for the code change,
  and has no comments or reviews yet.
  Its head commit is `21717bb6aa550aa4e955a6f92abc07ebec0d0ee4` on `princejain756:fix/map-node-key-lookup`.

The local clone is at `origin/main` commit `528ef30d6ded4bd9f2c3521b670eb2b29d503c5c`,
dated 2026-09-23.
The latest commit touching `YAMLMap.ts` or `resolve-block-map.ts` is that same commit,
so there is no newer maintainer churn on the path.
The newest release tags are `v3.0.0-2` and `v2.9.1`.
No other matching issue or pull request appeared in those searches.

### Trust and blocklist search

Searched the clone at commit `528ef30d6ded4bd9f2c3521b670eb2b29d503c5c` on 2026-12-25
for `vouch`,
`blocklist` and `trust` in `.github/workflows`,
`.github/ISSUE_TEMPLATE`,
`.github/pull_request_template.md`,
`docs/CONTRIBUTING.md` and `README.md`.
No trust or blocklist system was found.
The contribution policy has an LLM section instead:

- [docs/CONTRIBUTING.md lines 79 to 81][contributing llm]:
  "Prose contributions and comments must be your own writing,
  not the product of large language models (LLMs) or other tools.
  This includes code comments added in PRs,
  as well as all issue and PR contents."
- [docs/CONTRIBUTING.md lines 83 to 87][contributing llm]:
  "If you would like to use an LLM to contribute code to `yaml`,
  please request and discuss this in an appropriate issue first.
  LLM use MUST be clearly indicated and pre-approved.
  If there is indication of undeclared LLM assistance,
  the issue or pull request will be declined."
- [`.github/ISSUE_TEMPLATE/bug_report.yaml` line 13][bug form]:
  the required checkbox says "I affirm that I am submitting my own writing,
  and not the output of an LLM or similar tool."
- [`.github/ISSUE_TEMPLATE/config.yml`][issue config] sets `blank_issues_enabled: false`.
- [`.github/pull_request_template.md` lines 2 to 3 and 11 to 18][pr template] require
  a pre-existing issue for a non-maintainer and an "LLM Use" section;
  a non-maintainer pull request that does not use the template is closed.

Automation in `.github/workflows` is Node,
TypeScript,
Deno,
browsers,
CodeQL and JSR publish;
no triage,
auto-close or trust-list workflow was found.
The issue form applies the `bug` label.
The filer must check the live repository again on the day of posting.

### Candidate-fix applicability gate

The candidate issue is #740 on `yaml@3.0.0-2`.
The installed `3.0.0-2` source and the clone at tag `v3.0.0-2` both have the identity fallback loop at
`src/nodes/YAMLMap.ts:149` and the unconditional `map.has(keyNode)` call at
`src/compose/resolve-block-map.ts:79`.
The source at `origin/main` commit `528ef30` still has the same loop and call,
and PR #744 is unmerged.
No fix is present in the installed release,
so the reproduction and prototype are not excluded as pre-fix history.

### The 6-constraint check

1.  Upstream fault:
    yes.
    The identity scan runs on every fresh scalar key even though the key is new,
    and the `.values` Map exists precisely to make key lookup O(1).
    The behavior is unintended work in the library's own composer,
    not a requirement of YAML or a wording issue.
2.  Could upstream fix it:
    yes.
    The prototype changes two compose files and five lines,
    and the larger WeakMap fix in PR #744 shows the same direction.
    No architectural restriction blocks a fix.
3.  Supporting this use case:
    yes.
    Parsing YAML mappings is the library's core job,
    duplicate-key detection is documented in `docs/03_options.md` and tested in `tests/doc/parse.ts`,
    and the issue is filed against the current 3.0 release.
4.  Contribution welcome:
    no.
    The issue form requires an affirmation that the submission is the poster's own writing and not LLM output,
    and `docs/CONTRIBUTING.md` bans LLM prose in issues,
    pull requests and comments
    and requires LLM code contributions to be pre-approved in an issue first.
    An agent-written report,
    comment or pull request cannot truthfully satisfy this policy.
5.  Likely fix:
    plausible.
    Issue #740 is open with the `bug` label,
    PR #744 is open with a fix and no maintainer rejection,
    and no maintainer comment leans against it,
    but no maintainer has responded yet in the fetched data.
6.  Minimal fix prototyped:
    yes.
    The two-file,
    five-line patch is attached beside this page,
    applied to a clone at tag `v3.0.0-2`,
    and the harness shows the square and identity checks before and after.

Decision:
do not file upstream.
The default policy is not to file,
constraint 4 fails on the repository's LLM prose policy,
duplicate issue #740 exists with open pull request #744,
and the run brief says to file nothing,
comment nowhere and open no pull request.
No new-issue draft is kept as fileable;
the additive comment draft below is marked do not post as-is.

### Readiness check

Recorded on 2026-12-25 against `v3.0.0-2` (`15aa653fa2b94c4c9041a04964e83b9d794cf345`)
and `origin/main` (`528ef30d6ded4bd9f2c3521b670eb2b29d503c5c`):

1.  Latest release and maintained major lines:
    tested `yaml@3.0.0-2` and `yaml@2.9.1`;
    both reproduce the square,
    and 2.9.1 with `uniqueKeys: false` is linear.
    `yaml` v1 was not tested and is not a maintained line.
2.  Prior art:
    read issue #740 and PR #744 in full,
    including their bodies and file diffs,
    and the uniqueKeys history in PR #271 and commit `53b3804`.
    No maintainer stated a reason for the current behavior in those threads.
3.  Target intake:
    read the bug report form,
    feature request form,
    config,
    PR template and `docs/CONTRIBUTING.md`;
    blank issues are disabled,
    the bug form requires the own-writing affirmation,
    the PR template requires a pre-existing issue and an LLM Use section,
    and the LLM policy requires pre-approval.
4.  Automation:
    read `.github/workflows`;
    no triage,
    auto-close or trust-list workflow was found;
    the issue form adds the `bug` label.
5.  Re-run on the day:
    the searches in "Duplicate and work-in-progress search" and the trust search above
    were run on 2026-12-25,
    and the cited code still exists at the cited lines in the clone.
6.  Draft reproduction as written:
    the harness under "Harness" was run from the repository root exactly as written,
    and its output is recorded under "Harness";
    the patched run used the same harness with `YAML_MODULE` and its output is recorded under
    "Prototype of the smallest fix".
7.  Runnable minimal reproduction repository:
    not run.
    The run brief forbids filing and publishing,
    and upstream's issue form and policy require a human's own writing for the filing.
    This item cannot be closed by the agent.
8.  Verdict:
    not ready to file.
    The blockers are the upstream LLM policy (constraint 4),
    the existing duplicate issue #740 with open PR #744,
    and the brief's ban on filing or commenting.
    The risk to the poster is that an LLM-written issue or comment is declined under the stated policy;
    filing is the poster's decision.

### Draft comment (do not post as-is)

This is the additive part our findings would bring to #740 or #744 if a person could post it:

~~~md
A smaller alternative to the WeakMap index fixes the parser's duplicate checks without
changing the collection API: in `src/compose/resolve-block-map.ts` and
`src/compose/resolve-flow-collection.ts`, check `map.values.has(ctx.schema.mapKey(keyNode))`
and write `YAMLSet` entries with `map.values.set(ctx.schema.mapKey(keyNode), keyNode)`
after the duplicate check. The five-line change leaves `has`, `get`, `getPair`, `keyOf`,
`delete` and `add` identity fallbacks untouched for external callers.

On `yaml@3.0.0-2` with alternating arms in one process, a block mapping went from
36.4/29.6/24.4 ms to 17.1/12.9/8.9 ms at 4,000 entries,
98.7/88.0/98.3 ms to 18.9/15.6/16.8 ms at 8,000,
and 334.9/405.5/426.6 ms to 21.4/21.6/29.1 ms at 16,000.
Duplicate-key errors, custom `mapKey` behavior and collection-node identity lookups are unchanged.
~~~

This draft is not postable as-is because upstream's issue form requires an affirmation of the poster's own writing
and `docs/CONTRIBUTING.md` bans LLM prose in issue and PR contents.

### Risk to the poster

Filing or commenting is the poster's decision.
An LLM-written comment or issue would fail the issue form's required affirmation
and the `docs/CONTRIBUTING.md` rule,
so a maintainer would likely decline or close it.
No trust or blocklist system was found on 2026-12-25,
but a declined report is still public.
No filing or comment is recommended.

[flow has]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/compose/resolve-flow-collection.ts#L198-L200
[block map check]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/compose/resolve-block-map.ts#L71-L80
[block map set value]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/compose/resolve-block-map.ts#L127
[block map set no value]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/compose/resolve-block-map.ts#L146
[flow set add]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/compose/resolve-flow-collection.ts#L200
[schema defaultMapKey]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/schema/Schema.ts#L61-L65
[yaml set add]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/nodes/YAMLSet.ts#L64-L75
[yaml map has]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/nodes/YAMLMap.ts#L143-L152
[yaml set has]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/nodes/YAMLSet.ts#L113-L121
[commit 43fe536]: https://github.com/eemeli/yaml/commit/43fe536f978322954390136820f0f4ea5bbcf6d4
[commit 53b3804]: https://github.com/eemeli/yaml/commit/53b3804363e9728be66cac6fe472cb5f1267b7da
[issue 740]: https://github.com/eemeli/yaml/issues/740
[pr 744]: https://github.com/eemeli/yaml/pull/744
[contributing llm]: https://github.com/eemeli/yaml/blob/528ef30d6ded4bd9f2c3521b670eb2b29d503c5c/docs/CONTRIBUTING.md?plain=1#L79-L87
[bug form]: https://github.com/eemeli/yaml/blob/528ef30d6ded4bd9f2c3521b670eb2b29d503c5c/.github/ISSUE_TEMPLATE/bug_report.yaml?plain=1#L13
[issue config]: https://github.com/eemeli/yaml/blob/528ef30d6ded4bd9f2c3521b670eb2b29d503c5c/.github/ISSUE_TEMPLATE/config.yml
[pr template]: https://github.com/eemeli/yaml/blob/528ef30d6ded4bd9f2c3521b670eb2b29d503c5c/.github/pull_request_template.md?plain=1#L1-L18
[public api composer]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/public-api.ts#L74-L85
[public api parse]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/public-api.ts#L142-L143
[composer compose]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/compose/composer.ts#L163-L166
[composer document case]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/compose/composer.ts#L182-L188
[compose doc]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/compose/compose-doc.ts#L57-L59
[compose node]: https://github.com/eemeli/yaml/blob/15aa653fa2b94c4c9041a04964e83b9d794cf345/src/compose/compose-node.ts#L64-L68
