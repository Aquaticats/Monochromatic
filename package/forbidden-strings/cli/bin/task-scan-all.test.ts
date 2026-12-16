// Reads the package task definition for scan:all and runs its body against a stand-in scanner binary.
// What: the argv and working directory the task hands the release scanner, and that it runs the binary instead of cargo.
// Why: the mise twin spawns the built binary with --builtin-rules --all at the repository root; a body that
// passes cargo an argv the scanner rejects, or looks for a file named scan, cannot scan the repository at all.
import assert from 'node:assert/strict';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';
import { test } from 'node:test';


void test('scan:all runs the built scanner with --builtin-rules --all at the repository root', async () => {
  const taskModule = await import(new URL('../task.ts', import.meta.url).href) as {
    readonly default: Readonly<Record<string, { readonly run?: unknown }>>;
  };
  const scanAll = taskModule.default['scan:all'];
  if (scanAll === undefined)
    throw new Error('task.ts has no scan:all task');
  assert.equal(typeof scanAll.run, 'object');
  const body = (scanAll.run as { readonly shell: string; readonly run: string }).run;
  const scratchRoot = join(process.cwd(), 'target', 'test-scratch');
  mkdirSync(scratchRoot, { recursive: true });
  const root = mkdtempSync(join(scratchRoot, 'task-scan-all-'));
  await using _cleanup = {
    [Symbol.dispose](): void {
      rmSync(root, { recursive: true, force: true });
    },
  };
  const binary = join(root, 'package', 'forbidden-strings', 'cli', 'target', 'release', 'forbidden-strings');
  mkdirSync(join(binary, '..'), { recursive: true });
  writeFileSync(binary, '#!/bin/sh\nprintf "%s\\n" "$@" > "$CAPTURE"\npwd >> "$CAPTURE"\n');
  chmodSync(binary, 0o755);
  const capture = join(root, 'capture.txt');
  const script = `const { execFileSync } = await import('node:child_process')\nconst { join } = await import('node:path')\nconst REPO_ROOT = process.env.TASK_REPO_ROOT\n{\n${body}\n}\n`;
  const result = spawnSync(process.execPath, ['--input-type=module-typescript', '-e', script], {
    cwd: process.cwd(),
    env: { ...process.env, TASK_REPO_ROOT: root, CAPTURE: capture },
    encoding: 'utf8',
  });
  assert.equal(result.status, 0, result.stderr);
  const captured = readFileSync(capture, 'utf8').trimEnd().split('\n');
  assert.deepEqual(captured.slice(0, 2), ['--builtin-rules', '--all']);
  assert.equal(captured[2], root);
});
