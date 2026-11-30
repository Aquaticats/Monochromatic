// Checks every `path:line` and `path:start-end` citation the page makes against the file in
// this worktree: the file must exist, the line must exist in it, and for a single-line
// citation the line must not be empty.
// Read-only. Used 2026-11-29 for
// doc/planning/github-hosted-runners-for-package-checks-and-a-guest.md.
import { readFile, stat } from 'node:fs/promises';
import { dirname, join } from 'node:path';

// Run as a file, so argv[1] is this script and the page is the argument after it.
const [pagePath] = process.argv.slice(2);
if (pagePath === undefined) throw new Error('usage: node check-cited-lines.ts <the page>');
const pageWhole = await readFile(pagePath as string, 'utf8');
// Fenced blocks quote logs and vendor text; only the prose around them makes citations.
const page = pageWhole.replace(/```[\s\S]*?```/g, '');
const pageFolder = dirname(pagePath as string);

/** Every citation of the form `path:line` or `path:line-line`, with the path in backticks or beside them. */
const pattern = /`?([A-Za-z0-9_@./-]+\.(?:md|yml|yaml|ts|json|jsonc|toml|rs)):(\d+)(?:-(\d+))?`?/g;
const seen = new Set<string>();
const failures: string[] = [];
let checked = 0;

for (const match of page.matchAll(pattern)) {
  const [, path, first, last] = match;
  const key = `${path}:${first}${last === undefined ? '' : `-${last}`}`;
  if (seen.has(key)) continue;
  seen.add(key);
  checked += 1;

  // A citation of `.github/...` or `package/...` is relative to the repository root; a citation of
  // `doc/...` is too. A bare file name is resolved beside the page.
  const candidates = [path!, join(pageFolder, path!), join(pageFolder, '..', '..', path!)];
  if (path!.startsWith('.')) candidates.push(path!.slice(1));
  let text: string | undefined;
  let used: string | undefined;
  for (const candidate of candidates) {
    try {
      await stat(candidate);
      text = await readFile(candidate, 'utf8');
      used = candidate;
      break;
    } catch {
      // the next candidate
    }
  }
  if (text === undefined) {
    failures.push(`${key}: no such file (tried ${candidates.join(', ')})`);
    continue;
  }
  const lines = text.split('\n');
  const start = Number(first);
  const end = last === undefined ? start : Number(last);
  if (start < 1 || end > lines.length) {
    failures.push(`${key}: line ${end} is past the file's ${lines.length} lines (${used})`);
    continue;
  }
  if (last === undefined && (lines[start - 1] ?? '').trim() === '') {
    failures.push(`${key}: line ${start} is blank in ${used}`);
  }
}

process.stdout.write(`${JSON.stringify({ checked, distinct: seen.size, failures, }, undefined, 1,)}\n`,);
