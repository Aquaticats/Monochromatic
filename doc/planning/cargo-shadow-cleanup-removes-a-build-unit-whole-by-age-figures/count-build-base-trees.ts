// Counts the trees of the host build base per toolchain folder, and, per dated nightly folder,
// how many trees hold a profile directory and how old each tree's own directory is.
// Read-only: `readdir` and `stat`, no walk below a profile directory, no deletion.
// The profile-directory test copies `profile_dirs_read`
// (`package/cargo-shadow/cli/src/lean_build_trees/profile_directories.rs:146-190`):
// a directory below the tree that holds a Cargo lock file or one of the five directories cargo writes inside a profile directory.
// Run: node count-build-base-trees.ts <base> <idle-days>

import { readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';

const base = process.argv[2];
const idleDays = Number(process.argv[3] ?? '7');
const now = Date.now() / 1000;
const INSIDE_PROFILE = new Set(['build', 'deps', 'incremental', '.fingerprint', 'examples']);
const LOCK_FILES = new Set(['.cargo-build-lock', '.cargo-lock', '.cargo-artifact-lock']);
const PROFILE_DEPTH = 3;

function entries(directory) {
  try {
    return readdirSync(directory, { withFileTypes: true });
  } catch {
    return [];
  }
}

function isDirectory(path) {
  try {
    return statSync(path).isDirectory();
  } catch {
    return false;
  }
}

function mtime(path) {
  try {
    return Math.floor(statSync(path).mtimeMs / 1000);
  } catch {
    return undefined;
  }
}

/** Whether `directory` is a profile directory: one of the lock files, or one of the five directories cargo makes inside one. */
function isProfile(directory) {
  for (const entry of entries(directory)) {
    if (entry.isFile() && LOCK_FILES.has(entry.name)) return true;
    if (entry.isDirectory() && INSIDE_PROFILE.has(entry.name)) return true;
  }
  return false;
}

/** Whether a directory holds one of the three Cargo lock files, the test the base commit's `profile_dirs_of` used. */
function holdsALockFile(directory) {
  for (const entry of entries(directory)) if (entry.isFile() && LOCK_FILES.has(entry.name)) return true;
  return false;
}

/** `profile_dirs_read`: the profile directories of one tree. */
function profileDirs(tree) {
  const found = [];
  const stack = [[tree, 0]];
  while (stack.length > 0) {
    const [directory, depth] = stack.pop();
    if (depth > 0 && isProfile(directory)) {
      found.push(directory);
      continue;
    }
    if (depth >= PROFILE_DEPTH) continue;
    for (const entry of entries(directory)) {
      if (!entry.isDirectory()) continue;
      if (depth > 0 && INSIDE_PROFILE.has(entry.name)) continue;
      stack.push([join(directory, entry.name), depth + 1]);
    }
  }
  return found;
}

/**
 * The tree directory's own newest write: its mtime and the mtimes of its profile directories and of the
 * directories cargo writes inside them, which is `last_activity` without the unit fingerprint directories
 * (`lean_build_trees.rs:261-303`). A lower bound on what that function reads, so a tree this counts as older
 * than the idle period may still be kept.
 */
function treeOwnActivity(tree, profiles) {
  let newest = mtime(tree) ?? 0;
  for (const profile of profiles) {
    newest = Math.max(newest, mtime(profile) ?? 0);
    for (const name of INSIDE_PROFILE) newest = Math.max(newest, mtime(join(profile, name)) ?? 0);
  }
  return newest;
}

const roots = entries(base).filter((entry) => entry.isDirectory());
const report = [];
let totalTrees = 0;
for (const root of roots) {
  const rootPath = join(base, root.name);
  if (root.name === 'toolchain') {
    for (const toolchain of entries(rootPath).filter((entry) => entry.isDirectory())) {
      const toolchainPath = join(rootPath, toolchain.name);
      let trees = 0;
      let withProfile = 0;
      let withLockFile = 0;
      let ownOlderThanIdle = 0;
      let unreadable = 0;
      for (const shard of entries(toolchainPath).filter((entry) => entry.isDirectory())) {
        for (const tree of entries(join(toolchainPath, shard.name)).filter((entry) => entry.isDirectory())) {
          trees += 1;
          const treePath = join(toolchainPath, shard.name, tree.name);
          const profiles = profileDirs(treePath);
          if (profiles.length > 0) withProfile += 1;
          if (profiles.some(holdsALockFile)) withLockFile += 1;
          const own = treeOwnActivity(treePath, profiles);
          if (own === 0) unreadable += 1;
          if (own > 0 && now - own > idleDays * 86_400) ownOlderThanIdle += 1;
        }
      }
      totalTrees += trees;
      report.push({ folder: `toolchain/${toolchain.name}`, trees, withProfile, withLockFile, ownOlderThanIdle, unreadable });
    }
    continue;
  }
  if (root.name.length === 2 && /^[0-9a-f]{2}$/.test(root.name)) {
    let trees = 0;
    let withProfile = 0;
    let withLockFile = 0;
    let ownOlderThanIdle = 0;
    let unreadable = 0;
    for (const tree of entries(rootPath).filter((entry) => entry.isDirectory())) {
      trees += 1;
      const treePath = join(rootPath, tree.name);
      const profiles = profileDirs(treePath);
      if (profiles.length > 0) withProfile += 1;
      if (profiles.some(holdsALockFile)) withLockFile += 1;
      const own = treeOwnActivity(treePath, profiles);
      if (own === 0) unreadable += 1;
      if (own > 0 && now - own > idleDays * 86_400) ownOlderThanIdle += 1;
    }
    totalTrees += trees;
    report.push({ folder: `template-shape shard ${root.name}`, trees, withProfile, withLockFile, ownOlderThanIdle, unreadable });
  }
}

const templateShape = report.filter((row) => row.folder.startsWith('template-shape'));
const sum = (rows, key) => rows.reduce((total, row) => total + row[key], 0);
console.log(`# base: ${base}`);
console.log(`# read at ${new Date().toISOString()} (clock), idle period ${idleDays} days`);
console.log(`# trees in all: ${totalTrees}`);
console.log('');
console.log('# per folder: trees | with a profile directory (today\'s test) | with a profile directory holding a lock file (the base commit\'s test) | tree own writes older than the idle period | tree dir not readable');
for (const row of report.filter((one) => !one.folder.startsWith('template-shape'))) {
  console.log(`${row.folder}\t${row.trees}\t${row.withProfile}\t${row.withLockFile}\t${row.ownOlderThanIdle}\t${row.unreadable}`);
}
console.log(`template-shape shards (${templateShape.length} shards)\t${sum(templateShape, 'trees')}\t${sum(templateShape, 'withProfile')}\t${sum(templateShape, 'withLockFile')}\t${sum(templateShape, 'ownOlderThanIdle')}\t${sum(templateShape, 'unreadable')}`);
