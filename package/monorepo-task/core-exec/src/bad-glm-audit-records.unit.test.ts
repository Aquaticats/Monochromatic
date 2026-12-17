/**
 Holds the bad-GLM resharp audit record to its own measurements and build variants.

 The ARM64-BUG-4 write-up states an ASAN multiplier that cannot reach its stated timeout, so a dated note beside the
 conclusion must carry the arithmetic. The standalone reproducer builds the compile target for each build variant its
 findings table names rather than replaying every entry on the pristine build alone.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Paths

/**
 Absolute path of the worktree root; this file sits four folders below it.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Audit directory of the 2026-06-10 bad-GLM resharp campaign.
 */
const auditDirectory = join(repositoryRoot, 'doc/audit/bad-glm-resharp-fuzz-2026-06-10',);

//endregion Paths

//region Parsing

/**
 The finding entries of the reproducer's bash array, each as its hex, config, variant and description.
 */
type FindingEntry = {
  readonly hex: string;
  readonly config: string;
  readonly variant: string;
  readonly description: string;
};

/**
 Parse the `findings=(...)` array entries, refusing an entry that does not carry the variant field.
 */
function findingEntries(script: string,): readonly (FindingEntry | string)[] {
  const array = /findings=\(([\s\S]*?)\n\)/u.exec(script,)?.[1] ?? '';
  const entries: (FindingEntry | string)[] = [];
  for (const line of array.split('\n',)) {
    const trimmed = line.trim();
    if (!trimmed.startsWith('"',)) {
      continue;
    }
    const literal = /^"([^"]+)"$/u.exec(trimmed,)?.[1];
    if (literal === undefined) {
      entries.push(trimmed,);
      continue;
    }
    const match = /^([^|]+)\|([^|]+)\|([^|]+)\|(.*)$/u.exec(literal,);
    if (match === null) {
      entries.push(literal,);
      continue;
    }
    entries.push({
      hex: match[1] as string,
      config: match[2] as string,
      variant: match[3] as string,
      description: match[4] as string,
    },);
  }
  return entries;
}

//endregion Parsing

//region Checks

await describe({
  name: '',
  children: [
    describe({
      name: 'ARM64-BUG-4 audit conclusion',
      children: [
        it({
          name: 'carries the arithmetic that contradicts its ASAN timeout conclusion',
          fn: async function check(): Promise<void> {
            const path = join(auditDirectory, 'arm64-bug-04-B-full-unicode-timeout.md',);
            const page = await readFile(path, 'utf8',);
            expect(page,).toMatch(/Note 2026-\d{2}-\d{2}T[^\n]+:/u,);
            expect(page,).toContain('817µs × 12',);
            expect(page,).toContain('9.8 ms',);
            expect(page,).toMatch(/contradicts/u,);
          },
        },),
      ],
    },),
    describe({
      name: 'bad-GLM ARM64 reproducer',
      children: [
        it({
          name: 'builds every variant its findings table names',
          fn: async function check(): Promise<void> {
            const path = join(auditDirectory, 'reproduce-arm64.sh',);
            const script = await readFile(path, 'utf8',);
            expect(script,).toContain('resharp-engine/src/simd/mod.rs',);
            expect(script,).toContain('resharp-algebra/src/lib.rs',);
            expect(script,).toContain('for variant in pristine nosimd fork',);
            const entries = findingEntries(script,);
            const variants = new Set<string>();
            const malformed: string[] = [];
            expect(entries.length,).toBeGreaterThan(0,);
            for (const entry of entries) {
              if (typeof entry === 'string') {
                malformed.push(entry,);
              }
              else {
                variants.add(entry.variant,);
              }
            }
            expect(malformed,).toStrictEqual([],);
            expect([...variants].sort(),).toStrictEqual(['fork', 'nosimd', 'pristine',],);
            const syntax = spawnSync('bash', ['-n', path,], { encoding: 'utf8', },);
            expect(syntax.stderr,).toBe('',);
            expect(syntax.status,).toBe(0,);
          },
        },),
      ],
    },),
  ],
},);

//endregion Checks
