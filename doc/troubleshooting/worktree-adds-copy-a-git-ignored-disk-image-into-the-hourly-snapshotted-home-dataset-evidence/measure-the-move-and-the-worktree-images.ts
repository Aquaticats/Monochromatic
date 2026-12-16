// What the pages must state as measured about the image after its move:
// how many worktrees stand, how many were born after 2026-11-30T02:54:48-05:00,
// and how many copies of the image they and the live stage folders hold.
// Run once from the revision round; its output is beside it.
import { readdirSync, statSync } from 'node:fs';
import { execFileSync } from 'node:child_process';

const WORKTREES = '/home/user/Monochromatic/.claude/worktrees';
const IMAGE = 'package/vm-builder/cli/output/qcow2/disk.qcow2';
const MOVE = Date.parse('2026-11-30T02:54:48-05:00');

const born = (p: string): number => statSync(p, { bigint: false }).birthtimeMs;

const entries = readdirSync(WORKTREES, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name);
const dirs = entries.filter((n) => !n.startsWith('.'));
const staging = entries.filter((n) => n.startsWith('.cli-git-worktree-copy-'));

const carries = (name: string): number | undefined => {
  try { return statSync(`${WORKTREES}/${name}/${IMAGE}`).size; } catch { return undefined; }
};

const after = dirs.filter((n) => born(`${WORKTREES}/${n}`) > MOVE).sort((a, b) => born(`${WORKTREES}/${a}`) - born(`${WORKTREES}/${b}`));
const before = dirs.filter((n) => born(`${WORKTREES}/${n}`) <= MOVE);

console.log(`read at ${new Date().toISOString()}`);
console.log(`worktree directories, dot entries included: ${entries.length}`);
console.log(`  worktrees (not dot-prefixed): ${dirs.length}`);
console.log(`  stage folders (.cli-git-worktree-copy-*): ${staging.length}`);
console.log(`worktrees born after 2026-11-30T02:54:48-05:00: ${after.length}`);
for (const n of after) console.log(`  ${new Date(born(`${WORKTREES}/${n}`)).toISOString()} ${n} image=${carries(n) ?? 'none'}`);
console.log(`  of those carrying the image: ${after.filter((n) => carries(n) !== undefined).length}`);
console.log(`worktrees born at or before that time: ${before.length}`);
console.log(`  of those carrying the image: ${before.filter((n) => carries(n) !== undefined).length}`);
const withoutOlder = before.filter((n) => carries(n) === undefined);
for (const n of withoutOlder) console.log(`  older worktree without the image: ${new Date(born(`${WORKTREES}/${n}`)).toISOString()} ${n}`);
console.log(`stage folders holding the image: ${staging.filter((n) => contains(`${WORKTREES}/${n}`)).length} of ${staging.length}`);
for (const n of staging) {
  const hit = contains(`${WORKTREES}/${n}`);
  console.log(`  ${new Date(born(`${WORKTREES}/${n}`)).toISOString()} ${n} image=${hit ?? 'none'}`);
}

function contains(root: string): number | undefined {
  try {
    const out = execFileSync('find', [root, '-maxdepth', '8', '-name', 'disk.qcow2', '-printf', '%s\\n'], { encoding: 'utf8' });
    const first = out.trim().split('\n')[0];
    return first ? Number(first) : undefined;
  } catch { return undefined; }
}
