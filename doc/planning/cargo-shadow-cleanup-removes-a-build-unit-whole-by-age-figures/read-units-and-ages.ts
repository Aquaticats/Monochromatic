// Reads build units of a bounded sample of a Cargo build base and reports what
// an age bar would remove, in units and allocated bytes.
//
// The enumeration and the fields mirror `package/cargo-shadow/cli/src/lean_unit_reader.rs`
// and `lean_build_trees.rs` of cargo-shadow 0.1.5-alpha.20, so the numbers can be set
// beside the tool's own dry run on the same base (`--sweep` prints the tool's rule).
//
// Usage:
//   node read-units-and-ages.ts <base> [--shards 00,01,02] [--max-trees N] [--budget-seconds S] [--json out.json]
//
// Every read is bounded: the shard list decides what is visited, --max-trees caps
// the number of trees, and --budget-seconds stops the scan and says what it reached.

import { readdirSync, statSync, openSync, readSync, closeSync, lstatSync, existsSync, writeFileSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const HASH_LENGTH = 16;
const PROFILE_DEPTH = 3;
const INSIDE_PROFILE = ['build', 'deps', 'incremental', '.fingerprint', 'examples'];
const LOCK_FILE_NAMES = ['.cargo-build-lock', '.cargo-artifact-lock', '.cargo-lock'];
const DAY = 86_400;

type Unit = {
  label: string;
  profile: string;
  tree: string;
  compiler: string;
  invoked: number;
  paths: string[];
};

function isDirectory(path: string): boolean {
  try {
    return lstatSync(path).isDirectory();
  } catch {
    return false;
  }
}

function isDirectoryFollowing(path: string): boolean {
  try {
    return statSync(path).isDirectory();
  } catch {
    return false;
  }
}

function directoriesOf(path: string): string[] {
  let names: string[] = [];
  try {
    names = readdirSync(path);
  } catch {
    return [];
  }
  const found: string[] = [];
  for (const name of names) {
    const child = join(path, name);
    if (isDirectory(child)) {
      found.push(child);
    }
  }
  found.sort();
  return found;
}

function allHex(text: string): boolean {
  return text.length > 0 && /^[0-9a-f]+$/.test(text);
}

function nameOf(path: string): string {
  const cut = path.lastIndexOf('/');
  return cut === -1 ? path : path.slice(cut + 1);
}

function listTrees(base: string): { path: string; kind: 'legacy' | 'keyed'; toolchain?: string }[] {
  const trees: { path: string; kind: 'legacy' | 'keyed'; toolchain?: string }[] = [];
  for (const child of directoriesOf(base)) {
    const name = nameOf(child);
    if (name === 'toolchain') {
      for (const toolchain of directoriesOf(child)) {
        for (const shard of directoriesOf(toolchain)) {
          for (const tree of directoriesOf(shard)) {
            trees.push({ path: tree, kind: 'keyed', toolchain: nameOf(toolchain) });
          }
        }
      }
    } else if (name.length === 2 && allHex(name)) {
      for (const tree of directoriesOf(child)) {
        trees.push({ path: tree, kind: 'legacy' });
      }
    }
  }
  return trees;
}

function profileDirsOf(tree: string): string[] {
  const found: string[] = [];
  const stack: [string, number][] = [[tree, 0]];
  while (stack.length > 0) {
    const [directory, depth] = stack.pop()!;
    let hasLock = false;
    for (const lockName of LOCK_FILE_NAMES) {
      if (existsSync(join(directory, lockName))) {
        hasLock = true;
      }
    }
    if (hasLock && depth > 0) {
      found.push(directory);
      continue;
    }
    if (depth >= PROFILE_DEPTH) {
      continue;
    }
    for (const child of directoriesOf(directory)) {
      const name = nameOf(child);
      if (depth > 0 && INSIDE_PROFILE.includes(name)) {
        continue;
      }
      stack.push([child, depth + 1]);
    }
  }
  found.sort();
  return found;
}

// The `rustc` field is a 64-bit hash, so it is kept as the text Cargo wrote:
// a 20-digit value like 15734891128331254522 does not survive a JavaScript number.
function compilerOf(head: string): string | undefined {
  const match = /^\{"rustc":(\d+)/.exec(head.trimStart());
  if (match === null) {
    return undefined;
  }
  return match[1];
}

function readHead(path: string): string | undefined {
  let fd: number;
  try {
    fd = openSync(path, 'r');
  } catch {
    return undefined;
  }
  try {
    const buffer = Buffer.alloc(512);
    const count = readSync(fd, buffer, 0, 512, 0);
    return buffer.subarray(0, count).toString('utf8');
  } finally {
    closeSync(fd);
  }
}

function mtimeSeconds(path: string, follow: boolean): number | undefined {
  try {
    const stats = follow ? statSync(path) : lstatSync(path);
    return Math.floor(stats.mtimeMs / 1000);
  } catch {
    return undefined;
  }
}

function compilerIn(fingerprintDirectory: string): { compiler: string; invoked: number } | undefined {
  let names: string[] = [];
  try {
    names = readdirSync(fingerprintDirectory);
  } catch {
    return undefined;
  }
  const jsonFiles: string[] = [];
  for (const name of names) {
    if (name.endsWith('.json')) {
      jsonFiles.push(join(fingerprintDirectory, name));
    }
  }
  jsonFiles.sort();
  if (jsonFiles.length === 0) {
    return undefined;
  }
  const head = readHead(jsonFiles[0]!);
  if (head === undefined) {
    return undefined;
  }
  const compiler = compilerOf(head);
  if (compiler === undefined) {
    return undefined;
  }
  const invoked =
    mtimeSeconds(join(fingerprintDirectory, 'invoked.timestamp'), false) ??
    mtimeSeconds(jsonFiles[0]!, false);
  if (invoked === undefined) {
    return undefined;
  }
  return { compiler, invoked };
}

function unitHashOfFileName(name: string): string | undefined {
  const stem = name.split('.')[0]!;
  if (stem.length <= HASH_LENGTH + 1) {
    return undefined;
  }
  const front = stem.slice(0, stem.length - HASH_LENGTH);
  const hash = stem.slice(stem.length - HASH_LENGTH);
  if (!front.endsWith('-') || !allHex(hash)) {
    return undefined;
  }
  return hash;
}

function depsByHash(deps: string): Map<string, string[]> {
  const groups = new Map<string, string[]>();
  let names: string[] = [];
  try {
    names = readdirSync(deps);
  } catch {
    return groups;
  }
  for (const name of names) {
    const hash = unitHashOfFileName(name);
    if (hash === undefined) {
      continue;
    }
    const path = join(deps, name);
    if (!existsSync(path)) {
      continue;
    }
    const list = groups.get(hash);
    if (list === undefined) {
      groups.set(hash, [path]);
    } else {
      list.push(path);
    }
  }
  return groups;
}

function readProfile(profile: string, tree: string): { units: Unit[]; unreadable: string[]; incremental: string[] } {
  const units: Unit[] = [];
  const unreadable: string[] = [];
  const incremental: string[] = [];
  const oldMarker = isDirectory(join(profile, '.fingerprint'));
  const newMarker = isDirectory(join(profile, 'build'));
  if (oldMarker) {
    const deps = depsByHash(join(profile, 'deps'));
    for (const entry of directoriesOf(join(profile, '.fingerprint'))) {
      const label = nameOf(entry);
      const cut = label.lastIndexOf('-');
      if (cut === -1) {
        continue;
      }
      const hash = label.slice(cut + 1);
      if (hash.length !== HASH_LENGTH) {
        unreadable.push(label);
        continue;
      }
      const facts = compilerIn(entry);
      if (facts === undefined) {
        unreadable.push(label);
        continue;
      }
      const paths: string[] = [entry];
      const build = join(profile, 'build', label);
      if (isDirectoryFollowing(build)) {
        paths.push(build);
      }
      const artifacts = deps.get(hash);
      if (artifacts !== undefined) {
        paths.push(...artifacts);
      }
      units.push({ label, profile, tree, compiler: facts.compiler, invoked: facts.invoked, paths });
      void deps;
    }
    void deps;
  }
  if (newMarker) {
    for (const packageDirectory of directoriesOf(join(profile, 'build'))) {
      if (existsSync(join(profile, '.fingerprint', nameOf(packageDirectory)))) {
        continue;
      }
      for (const unitDirectory of directoriesOf(packageDirectory)) {
        const fingerprint = join(unitDirectory, 'fingerprint');
        if (!isDirectoryFollowing(fingerprint)) {
          continue;
        }
        const label = `${nameOf(packageDirectory)}-${nameOf(unitDirectory)}`;
        const facts = compilerIn(fingerprint);
        if (facts === undefined) {
          unreadable.push(label);
          continue;
        }
        units.push({
          label,
          profile,
          tree,
          compiler: facts.compiler,
          invoked: facts.invoked,
          paths: [unitDirectory],
        });
      }
    }
  }
  for (const directory of directoriesOf(join(profile, 'incremental'))) {
    incremental.push(directory);
  }
  return { units, unreadable, incremental };
}

// Allocated bytes of a path, hardlinks counted once per scan (the tool's seen set).
function allocatedBytes(path: string, seen: Set<string>, budget: () => boolean): number {
  const stack: string[] = [path];
  let bytes = 0;
  while (stack.length > 0) {
    if (!budget()) {
      return bytes;
    }
    const current = stack.pop()!;
    let stats;
    try {
      stats = lstatSync(current, { bigint: true });
    } catch {
      continue;
    }
    if (stats.isSymbolicLink()) {
      continue;
    }
    const key = `${stats.dev}:${stats.ino}`;
    if (!seen.has(key)) {
      seen.add(key);
      bytes += Number(stats.blocks) * 512;
    }
    if (stats.isDirectory()) {
      try {
        for (const name of readdirSync(current)) {
          stack.push(join(current, name));
        }
      } catch {
        // A directory this user may not read holds bytes this scan cannot see.
      }
    }
  }
  return bytes;
}

function newestIn(directory: string, newest: number): number {
  let value = newest;
  const own = mtimeSeconds(directory, false);
  if (own !== undefined) {
    value = Math.max(value, own);
  }
  let names: string[] = [];
  try {
    names = readdirSync(directory);
  } catch {
    return value;
  }
  for (const name of names) {
    const child = join(directory, name);
    const childTime = mtimeSeconds(child, true);
    if (childTime !== undefined) {
      value = Math.max(value, childTime);
    }
  }
  return value;
}

function lastActivity(tree: string, profiles: string[]): number {
  let newest = newestIn(tree, 0);
  for (const profile of profiles) {
    newest = newestIn(profile, newest);
    for (const name of INSIDE_PROFILE) {
      newest = newestIn(join(profile, name), newest);
    }
    for (const unit of directoriesOf(join(profile, '.fingerprint'))) {
      newest = newestIn(unit, newest);
    }
    for (const packageDirectory of directoriesOf(join(profile, 'build'))) {
      for (const unitDirectory of directoriesOf(packageDirectory)) {
        newest = newestIn(join(unitDirectory, 'fingerprint'), newest);
      }
    }
  }
  return newest;
}

// The tool's mechanism B: the newest compiler group and every group invoked within
// the grace period are kept; the rest go.
function olderCompilerSweep(units: Unit[], now: number, grace: number): Unit[] {
  if (units.length === 0) {
    return [];
  }
  let newest = units[0]!;
  for (const unit of units) {
    if (unit.invoked > newest.invoked) {
      newest = unit;
    }
  }
  let other = false;
  for (const unit of units) {
    if (unit.compiler !== newest.compiler) {
      other = true;
    }
  }
  if (!other) {
    return [];
  }
  const graceStart = now - grace;
  return units.filter((unit) => unit.compiler !== newest.compiler && unit.invoked < graceStart);
}

function main(): void {
  const argv = process.argv.slice(2);
  const base = argv[0]!;
  let shards: string[] | undefined;
  let maxTrees = Number.POSITIVE_INFINITY;
  let budgetSeconds = 600;
  let jsonOut: string | undefined;
  let treesFrom: string | undefined;
  for (let index = 1; index < argv.length; index += 1) {
    const flag = argv[index];
    if (flag === '--shards') {
      shards = argv[index + 1]!.split(',');
      index += 1;
    } else if (flag === '--max-trees') {
      maxTrees = Number(argv[index + 1]);
      index += 1;
    } else if (flag === '--budget-seconds') {
      budgetSeconds = Number(argv[index + 1]);
      index += 1;
    } else if (flag === '--json') {
      jsonOut = argv[index + 1];
      index += 1;
    } else if (flag === '--trees-from') {
      treesFrom = argv[index + 1];
      index += 1;
    }
  }
  const began = Date.now();
  const budget = (): boolean => (Date.now() - began) / 1000 < budgetSeconds;

  const allTrees = treesFrom === undefined ? listTrees(base) : [
    ...new Set(
      readFileSyncPlain(treesFrom)
        .split('\n')
        .map((line) => line.split('\t')[0]!.trim())
        .filter((line) => line.length > 0),
    ),
  ].map((path) => ({
    path,
    // A tree the caller named is read the way the tool reads one of its own:
    // what matters is the layout of its profile directories, not this label.
    kind: (path.includes('/toolchain/') ? 'keyed' : 'legacy') as 'keyed' | 'legacy',
  }));
  const chosen = allTrees.filter((tree) => {
    if (shards === undefined) {
      return true;
    }
    const parent = tree.path.slice(0, tree.path.lastIndexOf('/'));
    return shards.includes(nameOf(parent));
  });
  const limited = chosen.slice(0, maxTrees);
  const now = Math.floor(Date.now() / 1000);

  const units: Unit[] = [];
  const trees: { path: string; kind: string; toolchain?: string; profiles: string[]; activity: number; units: number; bytes: number }[] = [];
  let reached = 0;
  let unreadable = 0;
  const incremental: string[] = [];
  for (const tree of limited) {
    if (!budget()) {
      break;
    }
    const profiles = profileDirsOf(tree.path);
    let treeUnits = 0;
    for (const profile of profiles) {
      if (!budget()) {
        break;
      }
      const read = readProfile(profile, tree.path);
      units.push(...read.units);
      unreadable += read.unreadable.length;
      incremental.push(...read.incremental);
      treeUnits += read.units.length;
    }
    const activity = lastActivity(tree.path, profiles);
    trees.push({
      path: tree.path,
      kind: tree.kind,
      toolchain: tree.toolchain,
      profiles,
      activity,
      units: treeUnits,
      bytes: 0,
    });
    reached += 1;
  }

  // Bytes once per scan, like the tool's seen set.
  const seen = new Set<string>();
  const unitBytes = new Map<Unit, number>();
  for (const unit of units) {
    let bytes = 0;
    for (const path of unit.paths) {
      bytes += allocatedBytes(path, seen, budget);
    }
    unitBytes.set(unit, bytes);
  }
  let incrementalBytes = 0;
  for (const directory of incremental) {
    incrementalBytes += allocatedBytes(directory, seen, budget);
  }
  for (const tree of trees) {
    let bytes = 0;
    for (const unit of units) {
      if (unit.tree === tree.path) {
        bytes += unitBytes.get(unit) ?? 0;
      }
    }
    tree.bytes = bytes;
  }

  const bars = [1, 3, 7, 30];
  const rows: string[] = [];
  for (const bar of bars) {
    const gone = units.filter((unit) => now - unit.invoked > bar * DAY);
    const kept = units.filter((unit) => now - unit.invoked <= bar * DAY);
    const goneBytes = gone.reduce((total, unit) => total + (unitBytes.get(unit) ?? 0), 0);
    const keptBytes = kept.reduce((total, unit) => total + (unitBytes.get(unit) ?? 0), 0);
    const activityByTree = new Map(trees.map((tree) => [tree.path, tree.activity]));
    const liveTrees = new Set(
      trees.filter((tree) => now - tree.activity <= DAY).map((tree) => tree.path),
    );
    const goneInLiveTree = gone.filter((unit) => liveTrees.has(unit.tree));
    const goneInLiveTreeBytes = goneInLiveTree.reduce((total, unit) => total + (unitBytes.get(unit) ?? 0), 0);
    const liveTreesGone = new Set(goneInLiveTree.map((unit) => unit.tree));
    rows.push(
      `bar ${bar}d: would remove ${gone.length} units (${gib(goneBytes)}), keep ${kept.length} units (${gib(keptBytes)}); ` +
        `of the removed, ${goneInLiveTree.length} units (${gib(goneInLiveTreeBytes)}) sit in ${liveTreesGone.size} of the ${liveTrees.size} trees written to within a day; ` +
        `trees with any unit older than the bar: ${new Set(gone.map((unit) => unit.tree)).size}`,
    );
    void activityByTree;
  }

  const sweep = olderCompilerSweep(units, now, 7 * DAY);
  const sweepBytes = sweep.reduce((total, unit) => total + (unitBytes.get(unit) ?? 0), 0);

  const byLayout = new Map<string, number>();
  for (const tree of trees) {
    byLayout.set(tree.kind, (byLayout.get(tree.kind) ?? 0) + 1);
  }

  const report = {
    base,
    began: new Date(began).toISOString(),
    now,
    treesListed: allTrees.length,
    treesChosen: chosen.length,
    treesReached: reached,
    truncatedByBudget: reached < limited.length,
    profiles: trees.reduce((total, tree) => total + tree.profiles.length, 0),
    treesByLayout: Object.fromEntries(byLayout),
    units: units.length,
    unitsUnreadable: unreadable,
    incrementalDirectories: incremental.length,
    incrementalBytes,
    unitBytesTotal: units.reduce((total, unit) => total + (unitBytes.get(unit) ?? 0), 0),
    bars: rows,
    olderCompilerSweep: {
      units: sweep.length,
      bytes: sweepBytes,
      perProfile: sweep.length,
    },
    treeActivity: trees.map((tree) => ({
      path: tree.path,
      kind: tree.kind,
      toolchain: tree.toolchain,
      profiles: tree.profiles.length,
      units: tree.units,
      bytes: tree.bytes,
      activity: tree.activity,
      idleDays: Math.round(((now - tree.activity) / DAY) * 10) / 10,
    })),
    unitRows: units.map((unit) => ({
      label: unit.label,
      profile: unit.profile,
      tree: unit.tree,
      compiler: unit.compiler,
      invoked: unit.invoked,
      idleDays: Math.round(((now - unit.invoked) / DAY) * 10) / 10,
      bytes: unitBytes.get(unit) ?? 0,
      paths: unit.paths.length,
      pathsList: unit.paths,
    })),
  };

  for (const row of rows) {
    console.log(row);
  }
  console.log(
    `trees ${reached} of ${allTrees.length} listed (${chosen.length} in the chosen shards)${report.truncatedByBudget ? ', stopped by the budget' : ''}; ` +
      `profiles ${report.profiles}; units ${report.units} (${report.unitsUnreadable} unreadable); ` +
      `unit bytes ${gib(report.unitBytesTotal)}; incremental directories ${incremental.length} (${gib(incrementalBytes)})`,
  );
  console.log(
    `the tool's older-compiler sweep over this sample would remove ${sweep.length} units (${gib(sweepBytes)})`,
  );
  if (jsonOut !== undefined) {
    writeFileSync(jsonOut, JSON.stringify(report, null, 2));
    console.log(`json written to ${jsonOut}`);
  }
}

function readFileSyncPlain(path: string): string {
  return readFileSync(path, 'utf8');
}

function gib(bytes: number): string {
  return `${(bytes / 2 ** 30).toFixed(2)} GiB`;
}

await main();
