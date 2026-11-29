// Counts, per dated nightly toolchain, how many of this repository's checkouts pin it,
// by the same four files the tool reads in `pins_in`
// (`package/cargo-shadow/cli/src/lean_rustup_toolchains/pins.rs:299-372`)
// plus rustup's own `settings.toml` (`pinned_by`, `pins.rs:507-545`).
// Read-only. Run: node count-worktree-toolchain-pins.ts <start-checkout> <rustup-home>

import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join, resolve } from 'node:path';

const start = resolve(process.argv[2] ?? '.');
const rustupHome = resolve(process.argv[3] ?? join(process.env['HOME'] ?? '/', '.rustup'));

/** The common Git directory of a checkout: `<checkout>/.git`, or the `commondir` its `.git` file names. */
function commonGitDirectory(checkout) {
  const dotGit = join(checkout, '.git');
  let own = dotGit;
  if (!existsSync(join(dotGit, 'commondir')) && existsSync(dotGit) && !isDir(dotGit)) {
    const text = readFileSync(dotGit, 'utf8').trim();
    if (!text.startsWith('gitdir:')) return undefined;
    own = text.slice('gitdir:'.length).trim();
    if (!own.startsWith('/')) own = join(checkout, own);
  } else if (isDir(dotGit)) {
    return dotGit;
  }
  const common = readFileSync(join(own, 'commondir'), 'utf8').trim();
  return resolve(join(own, common));
}

function isDir(path) {
  try {
    return readdirSync(path) !== undefined;
  } catch {
    return false;
  }
}

/** The main checkout and every registered worktree whose directory exists (`list_checkouts`). */
function listCheckouts(startPath) {
  const common = commonGitDirectory(startPath);
  if (common === undefined) return [];
  const checkouts = [];
  checkouts.push(resolve(join(common, '..')));
  let entries = [];
  try {
    entries = readdirSync(join(common, 'worktrees'));
  } catch {
    return checkouts;
  }
  for (const entry of entries) {
    let text;
    try {
      text = readFileSync(join(common, 'worktrees', entry, 'gitdir'), 'utf8').trim();
    } catch {
      continue;
    }
    const worktree = resolve(join(text, '..'));
    if (existsSync(worktree)) checkouts.push(worktree);
  }
  checkouts.sort();
  return checkouts;
}

const NIGHTLY = 'nightly-';

/** `dated_nightly_name` (`lean_rustup_toolchains.rs:141-163`). */
function datedNightlyName(directoryName) {
  if (!directoryName.startsWith(NIGHTLY)) return undefined;
  const rest = directoryName.slice(NIGHTLY.length);
  const date = rest.slice(0, 10);
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) return undefined;
  const after = rest.slice(10);
  if (!(after === '' || after.startsWith('-'))) return undefined;
  return `${NIGHTLY}${date}`;
}

/** One checkout's pins, with the file each came from, as `pins_in` reads them. */
function pinsOf(checkout) {
  const found = [];
  const lock = join(checkout, 'toolchain.lock.json');
  try {
    const value = JSON.parse(readFileSync(lock, 'utf8'));
    const version = value?.tools?.rust?.version;
    if (typeof version === 'string') found.push({ file: 'toolchain.lock.json', name: version });
  } catch {}
  const environment = join(checkout, '.cache', 'toolchain.env.json');
  try {
    const value = JSON.parse(readFileSync(environment, 'utf8'));
    const name = value?.['RUSTUP_TOOLCHAIN'];
    if (typeof name === 'string') found.push({ file: '.cache/toolchain.env.json', name });
  } catch {}
  for (const [file, toml] of [['rust-toolchain', false], ['rust-toolchain.toml', true]]) {
    const path = join(checkout, file);
    if (!existsSync(path)) continue;
    const text = readFileSync(path, 'utf8');
    if (toml) {
      const match = /^\s*channel\s*=\s*"([^"]*)"/m.exec(text);
      if (match) found.push({ file, name: match[1] });
    } else {
      const line = text.split('\n').find((one) => one.trim() !== '');
      if (line !== undefined) {
        const cut = line.split('#')[0].trim().replace(/^"|"$/g, '');
        if (cut !== '') found.push({ file, name: cut });
      }
    }
  }
  return found;
}

const checkouts = listCheckouts(start);
const byToolchain = new Map();
const rows = [];
for (const checkout of checkouts) {
  const found = pinsOf(checkout);
  const dated = found.filter((one) => one.name.startsWith(NIGHTLY));
  rows.push({ checkout, found });
  for (const one of dated) {
    const short = datedNightlyName(one.name) ?? one.name;
    byToolchain.set(short, (byToolchain.get(short) ?? 0) + 1);
  }
}

let settings = 'absent';
try {
  settings = readFileSync(join(rustupHome, 'settings.toml'), 'utf8');
} catch {}
const settingsNames = settings
  .split('\n')
  .filter((line) => line.includes('='))
  .map((line) => line.slice(line.indexOf('=') + 1).trim().replace(/^"|"$/g, ''))
  .filter((value) => value.startsWith(NIGHTLY));
// `pinned_by` adds every `nightly-` name, and only `dated_nightly_name` picks the dated ones out of them.
const settingsNightlies = settingsNames.filter((value) => datedNightlyName(value) !== undefined);

console.log(`# checkouts found (main checkout + registered worktrees whose directory exists): ${checkouts.length}`);
console.log(`# rustup settings.toml names starting nightly-: ${settingsNames.join(', ') || '(none)'}`);
console.log(`# rustup settings.toml names that are a dated nightly (what dated_nightly_name returns): ${settingsNightlies.length} ${settingsNightlies.join(', ')}`);
console.log('');
for (const row of rows) {
  const named = row.found.length === 0 ? '(none)' : row.found.map((one) => `${one.name} from ${one.file}`).join('; ');
  console.log(`${row.checkout}\t${named}`);
}
console.log('');
console.log('# checkouts per dated nightly pin:');
for (const [name, count] of [...byToolchain].sort()) console.log(`${count}\t${name}`);
