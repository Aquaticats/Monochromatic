// Checks every `path:line` and `path:from-to` the proposal cites:
// the file is found (cargo and cargo-sweep at the commit the page names, everything else in the worktree),
// the range lies inside the file and does not run backwards,
// and for the ranges the page's claims lean on, a token the claim depends on stands inside the range.
//
// Run: node check-cited-lines.ts <page> <worktree> <fetched-cargo-dir> <fetched-cargo-sweep-dir>

import { readFileSync, readdirSync } from 'node:fs';
import { join, basename } from 'node:path';

const [, , pagePath, worktree, cargoDirectory, sweepDirectory] = process.argv;
const page = readFileSync(pagePath, 'utf8');

/** Every source and doc file of this repository a citation may name, by basename. */
const toolFiles = new Map();
const toolPaths = [];
const roots = [
  'package/cargo-shadow/cli/src',
  'package/pi-shared/subagent-driver/doc',
  'package/git-policy/cli/src/native/repair',
  'package/git-policy/cli/doc',
  'doc/planning',
  'doc/troubleshooting',
  'doc/decision',
];
for (const root of roots) walk(join(worktree, root));
function walk(directory) {
  let entries;
  try {
    entries = readdirSync(directory, { withFileTypes: true });
  } catch {
    return;
  }
  for (const entry of entries) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) walk(path);
    else if (entry.name.endsWith('.rs') || entry.name.endsWith('.md')) {
      toolFiles.set(entry.name, path);
      toolPaths.push(path);
    }
  }
}

function upstreamFiles() {
  return [
    ...readdirSync(cargoDirectory).map((name) => join(cargoDirectory, name)),
    ...readdirSync(sweepDirectory).map((name) => join(sweepDirectory, name)),
  ];
}
/** Where a cited path's text lives: upstream fetched, or this repository's file. */
function sourceOf(path) {
  if (path.startsWith('src/') || path.startsWith('doc/book/')) {
    const cargo = join(cargoDirectory, path.replace(/\//g, '_'));
    try {
      readFileSync(cargo);
      return { file: cargo, upstream: 'cargo' };
    } catch {}
    const sweep = join(sweepDirectory, path.replace(/\//g, '_'));
    try {
      readFileSync(sweep);
      return { file: sweep, upstream: 'cargo-sweep' };
    } catch {}
    return undefined;
  }
  const direct = join(worktree, path);
  try {
    readFileSync(direct);
    return { file: direct, upstream: 'this repository' };
  } catch {}
  // A bare `layout.rs:239` or `fingerprint/mod.rs:761` continues a path named just before it,
  // so it is resolved by the suffix it keeps.
  const suffix = path.replace(/^\.\//, '');
  const flattened = `_${suffix.replace(/\//g, '_')}`;
  const upstream = upstreamFiles().filter((one) => one.endsWith(flattened));
  if (upstream.length === 1) return { file: upstream[0], upstream: upstream[0].includes('sweep') ? 'cargo-sweep' : 'cargo' };
  const tool = toolPaths.filter((one) => one.endsWith(`/${suffix}`));
  if (tool.length === 1) return { file: tool[0], upstream: 'this repository' };
  if (!suffix.includes('/')) {
    const byName = toolFiles.get(suffix);
    if (byName !== undefined) return { file: byName, upstream: 'this repository' };
  }
  return undefined;
}

function linesOf(path) {
  return readFileSync(path, 'utf8').split('\n');
}

/** Every `path:N` and `path:N-M` the page writes, in full or as a shorthand continuing a named path. */
const citations = [];
for (const match of page.matchAll(/([A-Za-z0-9_./-]+\.(?:rs|md)):(\d+)(?:-(\d+))?/g)) {
  citations.push({ path: match[1], from: Number(match[2]), to: Number(match[3] ?? match[2]), where: match[0], index: match.index });
}
// The page with every blockquoted line blanked out: a shorthand continues a path this page names in its own voice,
// never one that stands inside another document's quotation.
const pageInOwnVoice = page
  .split('\n')
  // Blanked to the same length, so an offset taken in the page is an offset in this copy too.
  .map((line) => (line.trimStart().startsWith('>') ? ' '.repeat(line.length) : line))
  .join('\n');
for (const match of page.matchAll(/`:\s?(\d+)(?:-(\d+))?`/g)) {
  const before = pageInOwnVoice.slice(Math.max(0, match.index - 2500), match.index);
  // A shorthand continues the file named most recently with a line number, and only that: a path written without a
  // line number names a file to read, not the file the shorthand continues.
  const withLine = [...before.matchAll(/([A-Za-z0-9_./-]+\.(?:rs|md)):(\d+)/g)].pop();
  const named = withLine ?? [...before.matchAll(/([A-Za-z0-9_./-]+\.(?:rs|md))/g)].pop();
  citations.push({
    path: named === undefined ? undefined : named[1],
    from: Number(match[1]),
    to: Number(match[2] ?? match[1]),
    where: match[0],
    index: match.index,
  });
}

/** What each range the page leans on must hold, as a token that stands for the claim. */
const expected = [
  ['src/compiler/layout.rs', 225, 225, 'will block'],
  ['src/compiler/layout.rs', 239, 243, 'short_name()'],
  ['src/compiler/layout.rs', 261, 305, 'open_rw_exclusive_create'],
  ['src/compiler/layout.rs', 264, 271, 'fine_grain_locking'],
  ['src/compiler/layout.rs', 284, 305, 'cargo-artifact-lock'],
  ['src/util/flock.rs', 418, 445, 'Blocking'],
  ['src/util/flock.rs', 494, 506, 'try_lock()'],
  ['src/compiler/build_runner/mod.rs', 169, 195, 'prepare_units()'],
  ['src/compiler/build_runner/mod.rs', 417, 448, 'host_layout'],
  ['src/compiler/fingerprint/mod.rs', 140, 144, '.timestamp'],
  ['src/compiler/fingerprint/mod.rs', 251, 258, 'rewind'],
  ['src/compiler/fingerprint/mod.rs', 503, 503, 'Job::new_fresh'],
  ['src/compiler/fingerprint/mod.rs', 549, 556, 'paths::write'],
  ['src/compiler/fingerprint/mod.rs', 599, 611, 'DepFingerprint'],
  ['src/compiler/fingerprint/mod.rs', 761, 773, 'hash_u64'],
  ['src/compiler/fingerprint/mod.rs', 1225, 1229, 'UnitDependencyInfoChanged'],
  ['src/compiler/fingerprint/mod.rs', 1294, 1310, 'StaleDepFingerprint'],
  ['src/compiler/fingerprint/mod.rs', 1316, 1330, 'StaleDependency'],
  ['src/compiler/fingerprint/mod.rs', 1411, 1437, 'DepFingerprint'],
  ['src/compiler/fingerprint/mod.rs', 1970, 1988, 'write_fingerprint'],
  ['src/compiler/fingerprint/mod.rs', 1977, 1977, 'to_hex(hash)'],
  ['src/compiler/fingerprint/mod.rs', 2016, 2028, 'mtime_on_use'],
  ['src/compiler/build_runner/compilation_files.rs', 312, 315, 'fingerprint_dir'],
  ['src/compiler/build_runner/compilation_files.rs', 318, 321, 'timestamp'],
  ['src/compiler/build_runner/compilation_files.rs', 324, 329, '.lock'],
  ['src/compiler/build_runner/compilation_files.rs', 362, 365, 'message_cache_path'],
  ['src/compiler/build_runner/compilation_files.rs', 974, 980, 'hash_metadata'],
  ['src/compiler/mod.rs', 243, 243, 'prepare_target'],
  ['src/compiler/mod.rs', 286, 291, 'unit_deps'],
  ['src/ops/cargo_clean.rs', 126, 139, 'grabbing a lock'],
  ['src/ops/cargo_clean.rs', 201, 201, 'Layout::new'],
  ['src/workspace/gc.rs', 282, 288, 'other gc operations go here'],
  ['src/workspace/source_id.rs', 562, 579, 'strip_prefix(workspace)'],
  ['doc/book/src/reference/unstable.md', 174, 183, 'mtime-on-use'],
  ['doc/book/src/reference/unstable.md', 176, 184, 'ENV variable'],
  ['doc/book/src/reference/unstable.md', 181, 183, 'ignored by stable'],
  ['src/fingerprint.rs', 109, 123, 'accessed()'],
  ['src/main.rs', 63, 67, 'target_directory'],
  // This repository's own source, at the lines the page's claims lean on.
  ['lean_idle_trees/tree_qualification.rs', 116, 119, 'toolchain_retired'],
  ['lean_idle_trees/tree_qualification.rs', 135, 142, 'WorkspacePresent'],
  ['lean_run/retired_toolchains.rs', 43, 67, 'retired_toolchain_names'],
  ['lean_rustup_toolchains/pins.rs', 309, 366, 'fn pins_in'],
  ['lean_run/retired_toolchains.rs', 48, 58, 'no tree is retired'],
  ['lean_policy.rs', 41, 41, 'TREE_IDLE_SECONDS'],
  ['lean_policy.rs', 48, 48, 'UNIDENTIFIED_TREE_IDLE_SECONDS'],
  ['lean_policy.rs', 70, 92, 'HOST_PROFILE_CAP_BYTES'],
  ['lean_unit_removal.rs', 126, 134, 'items_of_unit'],
  ['lean_unit_removal.rs', 144, 160, 'bytes_of_removals'],
  ['lean_unit_removal.rs', 332, 345, 'units.is_empty()'],
  ['lean_unit_removal.rs', 385, 407, 'PartlyRemoved'],
  ['lean_run_steps.rs', 91, 175, 'sweep_and_cap'],
  ['lean_run_steps.rs', 133, 133, 'judged += 1'],
  ['lean_run_steps.rs', 167, 167, 'retried by the next run'],
  ["lean_run/toolchain_step.rs", 189, 246, "retire_nightlies"],
  ['lean_rustup_toolchains.rs', 311, 417, 'fn judge'],
  ['lean_run/mechanisms_and_options.rs', 76, 82, 'RUN_ORDER'],
  ['lean_keyed_folder.rs', 228, 246, 'leave_ledger'],
  ['lean_sweep_plan.rs', 81, 86, 'grace_seconds'],
  ['lean_size_caps.rs', 120, 127, 'grace_seconds'],
  ['lean_run/unit_profile_listing.rs', 44, 65, 'unit_profiles'],
  ['lean_build_trees/profile_directories.rs', 146, 190, 'profile_dirs_read'],
];

const failures = [];
const checkedFiles = new Set();
let boundsChecked = 0;
let quoted = 0;
const pageLines = page.split('\n');
for (const citation of citations) {
  // A citation inside a blockquote is another document's citation, quoted here: this page is not making the claim,
  // so it is counted and not checked. The page's quotations of records are checked by `check-quotes-against-records.ts`.
  const lineOfCitation = page.slice(0, citation.index ?? 0).split('\n').length;
  if (pageLines[lineOfCitation - 1]?.trimStart().startsWith('>')) {
    quoted += 1;
    continue;
  }
  if (citation.path === undefined) {
    failures.push({ kind: 'a shorthand with no path before it', citation });
    continue;
  }
  const source = sourceOf(citation.path);
  if (source === undefined) {
    failures.push({ kind: 'no file for the cited path', citation });
    continue;
  }
  const lines = linesOf(source.file);
  checkedFiles.add(`${source.upstream}:${citation.path}`);
  boundsChecked += 1;
  if (citation.to < citation.from) failures.push({ kind: 'range runs backwards', citation });
  if (citation.from < 1 || citation.to > lines.length) {
    // A bare file name can be ambiguous in a repository that holds many files of that name, so a range that does not
    // fit the file the name resolved to is accepted when it fits another file of the same name.
    const sameName = toolPaths.filter((one) => one.endsWith(`/${citation.path}`));
    const fitsAnother = sameName.some((one) => linesOf(one).length >= citation.to);
    if (!fitsAnother) {
      failures.push({ kind: `range outside the file (${lines.length} lines)`, citation });
    }
  }
}

let contentsChecked = 0;
for (const [path, from, to, token] of expected) {
  const source = sourceOf(path);
  if (source === undefined) {
    failures.push({ kind: 'no file for the expected range', citation: { path } });
    continue;
  }
  const range = linesOf(source.file).slice(from - 1, to).join('\n');
  contentsChecked += 1;
  if (!range.includes(token)) {
    failures.push({ kind: `the token ${JSON.stringify(token)} is not in ${path}:${from}-${to}`, citation: { path } });
  }
}

console.log(`# citations: ${citations.length}; bounds checked: ${boundsChecked}; inside a quotation, not checked: ${quoted}`);
console.log(`# files reached: ${checkedFiles.size}`);
for (const name of [...checkedFiles].sort()) console.log(`  ${name}`);
console.log(`# ranges checked for content: ${contentsChecked}`);
console.log(`# failures: ${failures.length}`);
for (const failure of failures) console.log(`  [${failure.kind}] ${JSON.stringify(failure.citation)}`);
