# Round 068 of 098: the open documentation review issues read against the tree

This file is an unapproved and non-final record of reading the 20 open issues labelled `documentation`
that round 068 of 098 was given,
each against the tree at `origin/main` on 2026-12-15,
commit `c66596952b917ebb2d590c91ae8d40c9dc1524d7`.
A Pi run on the project's writer wrote it and nobody has checked it.
Nothing here was committed or posted.

## Counts

Verdicts:

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 4744

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-map.fuzz/src/coverage-report.ts:109` reads
`packageRelative('file:///repo/package/upstream-fork/p-map/src/p-map.ts');`
and line 110 reads `// => 'parse.ts'`.
Line 126 returns `path.slice(markerIndex + SOURCE_MARKER.length,)` past the `...p-map/src/` marker at line 69,
so that URL yields `p-map.ts`,
not `parse.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The `@example` prints a return value the function cannot produce,
so a reader who trusts it expects the wrong path.

### Issue 4745

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-map.fuzz/src/coverage-report.ts:265` reads
`checkBaseline({ baseline: { 'a.ts': 1 }, current: { 'a.ts': 1 } });`,
while lines 272 and 273 type both parameters as `ReadonlyMap<string, number>`,
so the documented call does not type-check.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller who copies the documented example passes plain records where the signature requires a map,
so the call fails to type-check.

### Issue 4746

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-map.fuzz/src/workload-iterable.ts:123-124` says the call is
"found by element id and by input position so both lookup surfaces stay exercised",
while lines 127-129 only run a `calls.find` whose predicate tests `candidate.id === element`.
The positional fallback `?? nonNullishOrThrow(calls.at(index,),);` stands only in
`package/upstream-fork/p-map.fuzz/src/map-workload.ts:259`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comment misstates an internal fuzz lookup path,
and it changes no result anyone runs or reads.

### Issue 4747

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-map.fuzz/README.md:6` reads ``mirroring `css-edit.fuzz`:``
and line 92 reads ``mirroring `jsonc-edit.fuzz`'s gate.``.
No tracked package path matches either name;
the actual sidecars are `package/css/core-edit.fuzz` and `package/jsonc-edit/core-ts.fuzz`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both references name sibling packages that exist nowhere in the tree,
so a reader who follows either finds no path.

### Issue 4748

Verdict:
`holds`.
Evidence:
`package/upstream-fork/conf/src/test-support.ts:227-228` reads
`@returns Recorded version,` and `or an empty string when none is recorded.`,
while line 257 of the else arm returns `undefined`.
`package/upstream-fork/conf/src/test-support.unit.test.ts:122` asserts `toBeUndefined()`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller who guards the documented empty string tests the wrong sentinel,
and so misreads an unrecorded version as recorded.

### Issue 4749

Verdict:
`holds`.
Evidence:
`package/upstream-fork/conf/src/migrate.ts:6` reads `steps run in ascending order,`,
while line 186 builds `const newerVersions = Object.keys(migrations,)`
and line 184 describes them as "in their configured order".
`package/upstream-fork/conf/src/migrate.unit.test.ts:474` pins
`runMigrationSteps runs steps in their configured key order`,
with `'2.0.0'` before `'1.0.0'` at lines 490 and 493.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller who trusts the documented ascending order gets steps in insertion order,
which range keys make observable in the version recorded.

### Issue 4750

Verdict:
`holds`.
Evidence:
`package/upstream-fork/conf.fuzz/src/coverage-report.ts:258` reads
`checkBaseline({ baseline: { 'a.ts': 1 }, current: { 'a.ts': 1 } });`,
while lines 265 and 266 type both parameters as `ReadonlyMap<string, number>`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller who copies the documented example passes plain records where the signature requires a map,
so the call fails to type-check.

### Issue 4757

Verdict:
`holds`.
Evidence:
`package/upstream-fork/conf/src/conf.migrations.unit.test.ts:396` names the test
`runs migration steps in ascending version order`,
and lines 416-428 pass the keys `'1.0.0'`,
`'1.5.0'`,
`'2.0.0'`,
`'3.0.0'` already in that order,
so the fixture passes under insertion order and under a sort alike.
The real contract is pinned at `package/upstream-fork/conf/src/migrate.unit.test.ts:474`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The test feeds keys already in order,
so it fails under no ordering change and gives nobody a wrong result.

### Issue 4760

Verdict:
`holds`.
Evidence:
`package/upstream-fork/deepmerge-ts.fuzz/src/alias-graph.ts:73` reads
``Whether every root must be a record, as `deepmergeInto` targets are.``
and line 167 reads `the first node is forced to a record when roots must be.`,
while lines 210-219 map every node to `kind: 'record' as const` when `options.recordRoots` is true.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comment and option doc misstate what the fuzz generator does,
while the generator's own results stay correct.

### Issue 4761

Verdict:
`holds`.
Evidence:
`package/upstream-fork/deepmerge-ts.fuzz/src/declared-type-campaign.ts:7-8` reads
`Run large campaigns inside the podman caps (see the package README's heavy-run rule).`
A search for `heavy` in `package/upstream-fork/deepmerge-ts.fuzz/README.md` matches nothing,
and the README gives no `fuzz:declared-types` invocation;
capped containers are stated only for mutation at line 149,
recall at line 171,
surface at line 197,
and `fork:build` at line 229,
while the task itself lives at `package/upstream-fork/deepmerge-ts.fuzz/mise.toml:161`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader sent to a README rule that is not there must search the README and `mise.toml` to find the caps.

### Issue 4762

Verdict:
`holds`.
Evidence:
`package/upstream-fork/deepmerge-ts.fuzz/src/fork-build.ts:104` reads `@param from - Snippet expected exactly once.`,
while line 126 only checks `if (!text.includes(from,))` and line 128 calls `return text.replace(from, to,)`,
which rewrites the first match only.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc promises a throw on a duplicated snippet that the body never performs,
so a reader who relies on it gets a silently half-patched fork build.

### Issue 4769

Verdict:
`holds`.
Evidence:
`package/upstream-fork/deepmerge-ts.fuzz/src/surface-toolchain.ts:143-144` says the shared prefix keeps
"library declarations checked",
and lines 183-184 pass `'--skipLibCheck'`,
`'false'`.
`package/upstream-fork/deepmerge-ts.fuzz/src/surface-type-cost.ts:159` then appends `'--skipLibCheck'` after the prefix,
and tsc keeps the last value,
so cost runs skip library checking while matrix runs keep it on.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
One of the two reports is measured with library checking off and the other with it on,
so the two reports compared on that metric are wrong.

### Issue 4772

Verdict:
`holds`.
Evidence:
`package/upstream-fork/deepmerge-ts.fuzz/src/type-record.unit.test.ts:4-5` says each case pins
"the static result type with `expectTypeOf`",
"and the runtime value with `expect`".
The readonly-properties case at lines 103-108 calls only
`expectTypeOf(merged,).toEqualTypeOf<{ a: number; b: string; }>();` at line 108 and has no `expect`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The test-module doc overstates one case's coverage,
while the test runs green and no reader is sent to a wrong action.

### Issue 4774

Verdict:
`holds`.
Evidence:
`package/vm-builder/cli/README.md:238-241` gives Network as `` `default` (NAT via libvirt) ``
and Display as `SPICE + QXL`,
while `package/vm-builder/cli/src/domain-xml.ts:121` emits `attrs: { type: 'user', },`
and line 149 sets the video model `type: 'virtio',`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The Configuration section states a network model and video device the generated domain does not have,
so a user predicting connectivity or display works from a wrong configuration.

### Issue 4775

Verdict:
`holds`.
Evidence:
`package/vm-builder/cli/README.md:12` still reads `sudo dnf install podman libvirt-client virt-install`,
and `git grep virt-install origin/main -- package/vm-builder/` matches only that line,
while `package/vm-builder/cli/src/libvirt-import.ts:166` calls `'define'` through `virsh`.
The Usage step that said `virt-install --import` is gone since commit `c8f5348a13df2bdebd63cfdd9a9d3a218a1856f3`,
which made line 86 read `virsh --connect qemu:///session define`;
the prerequisite claim still stands.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A user provisioning exactly the listed prerequisites installs a package the scripts never call.

### Issue 4783

Verdict:
`holds`.
Evidence:
`package/vmsync/cli/src/config.ts:325` reads
``@mutates config - `JSON.stringify` may invoke `toJSON`, getters, or proxy traps.``
on an input the CLI builds from parsed JSON or object literals.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The contract breaks rule `JCH` by declaring a runtime effect those inputs cannot have,
and nobody is led to a wrong action.

### Issue 4788

Verdict:
`holds`.
Evidence:
`package/watch-restart/cli/README.md:98` documents `--events` as
`` comma-separated subset of `add,change,unlink,addDir,unlinkDir`. ``,
while `package/watch-restart/cli/src/cli-helpers.ts:54-63` maps only `create`,
`change` and `delete`
and throws `Unknown --events token "${token}"; expected one of create, change, delete` at lines 61-62.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Every token the README names except `change` makes the CLI abort with that error,
so a user following the docs gets a failed command.

### Issue 4789

Verdict:
`holds`.
Evidence:
`package/watch-restart/cli/README.md:165-169` lists the accepted `--signal` names as `SIGTERM`,
`SIGINT`,
`SIGHUP`,
`SIGUSR1` and `SIGUSR2`,
while `package/watch-restart/cli/src/cli-helpers.ts:114` includes `'SIGKILL',` in `KILL_SIGNALS`,
documented at line 101 as `SIGKILL (force kill; rare but the user may explicitly want it)`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who needs a force kill must read `cli-helpers.ts` to learn `SIGKILL` is accepted.

### Issue 4792

Verdict:
`holds`.
Evidence:
`package/watch-restart/cli/src/cli.ts:21` holds the example `watch-restart -w src --no-initial; npm test`,
so `npm test` is a second shell command after a blocking watcher.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the usage example gets `npm test` run after the watcher exits instead of under it,
so the test never runs in the dev loop.

### Issue 4795

Verdict:
`holds`.
Evidence:
`package/watch-restart/cli/src/filter/content-hash.unit.test.ts:39` says the tiny cap
``forces `hashFile` to return `null`.``,
and line 265 reads `// 5 bytes > 4-byte cap → hashFile returns null.`.
`package/watch-restart/cli/src/hash-cache.ts:142` returns `OVERSIZED`,
and the same test file branches on `OVERSIZED` at lines 133-138.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
These test comments name the wrong sentinel,
while the test and the code agree and nobody follows them to a result.
