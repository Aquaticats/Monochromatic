#!/usr/bin/env node
// Counts this machine's processes by the control-group path they sit in, by
// reading the unified line of /proc/<pid>/cgroup for every process. Process
// names are not read, no argument list is read, and nothing is signalled.
//
// Usage: node census.mjs

import { readdir, readFile } from 'node:fs/promises';

async function unifiedLine(pid) {
  try {
    const text = await readFile(`/proc/${pid}/cgroup`, 'utf8');
    const found = text.split('\n').find((line) => line.startsWith('0::'));
    return found ? found.slice(3) : null;
  } catch {
    return null;
  }
}

function classOf(path) {
  if (path === null) return 'gone';
  if (path === '/') return 'root';
  if (/\/agent\.slice\//.test(path)) return 'agent.slice (matched)';
  if (/\/app\.slice\/pi-[^/]+$/.test(path)) return 'app.slice/pi-* (matched)';
  if (/\/claude-code-bash$/.test(path)) return 'app.slice/claude-code-bash';
  if (/\/app\.slice\/launch-batch-[^/]+$/.test(path)) return 'app.slice/launch-batch-*';
  if (/\/app\.slice\/run-p[0-9]+-i[0-9]+\.scope$/.test(path)) return 'app.slice/run-p...scope (a per-command scope with no slice)';
  if (/\/app\.slice\/app-[^/]+$/.test(path)) return 'app.slice/app-* (desktop units)';
  if (/\/app\.slice\/[^/]+\.slice\/[^/]+$/.test(path)) return 'a named slice under app.slice (the commit service, one project)';
  if (/\/app\.slice\/[^/]+$/.test(path)) return 'other app.slice unit';
  if (/\/session-[0-9]+\.scope$/.test(path)) return 'session-N.scope';
  if (/^\/user\.slice\/user-[0-9]+\.slice\/user@[0-9]+\.service$/.test(path)) return 'the user manager itself';
  if (/^\/system\.slice\//.test(path) || path === '/init.scope') return 'system.slice or init.scope';
  if (/^\/user\.slice\/user-[0-9]+\.slice$/.test(path)) return 'user-N.slice (nothing under it yet)';
  return 'other';
}

const pids = (await readdir('/proc')).filter((name) => /^[0-9]+$/.test(name));
const counts = new Map();
const examples = new Map();
for (const pid of pids) {
  const path = await unifiedLine(pid);
  const kind = classOf(path);
  counts.set(kind, (counts.get(kind) ?? 0) + 1);
  if (path !== null && !examples.has(kind)) examples.set(kind, path);
}

const line = (text) => process.stdout.write(`${text}\n`);
line(`process entries read: ${pids.length}`);
line(`counted: ${[...counts.values()].reduce((sum, count) => sum + count, 0)}`);
line('');
for (const [kind, count] of [...counts.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))) {
  line(`${kind}\t${count}`);
  if (examples.has(kind)) line(`\texample: ${examples.get(kind)}`);
}
