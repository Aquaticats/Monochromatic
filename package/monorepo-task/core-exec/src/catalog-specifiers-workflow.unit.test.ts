/**
 Checks that the `catalog-specifiers` check gets its git policy CLI from the GitHub release archive that
 `chromapm.lock.json` pins, the way the repository tools action fetches and verifies the other repository tools, and never
 from crates.io.

 A version that carries an `-alpha.N` label is published to GitHub releases only, so asking crates.io for the version the
 lock pins fails with `no version matching requirement` (the cause of every red run of the check before this suite).
 The occurrence this suite pinned lived in `.github/workflows/catalog-specifiers.yml`, which was deleted on 2026-12-06 when
 `.github/workflows/push-checks.yml` replaced it; the workflow read below is the one that runs the check now, and the step
 it reads is that check's own. The files are read as text; nothing is executed.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';

/**
 Length of a SHA-256 in lowercase hex digits.
 */
const SHA256_HEX_LENGTH = 64;

/**
 The workflow under test.
 */
const WORKFLOW = await readFile(new URL('../../../../.github/workflows/push-checks.yml', import.meta.url,), 'utf8',);

/**
 The lock the workflow installs from.
 */
const LOCK = JSON.parse(await readFile(new URL('../../../../chromapm.lock.json', import.meta.url,), 'utf8',),) as {
  readonly tools: Readonly<Record<string, { readonly artifacts: Readonly<Record<string, { readonly url: string; readonly sha256: string; }>>; }>>;
};

await describe({
  name: 'catalog-specifiers check install',
  children: [
    it({
      name: 'installs the git policy CLI with the repository tools action, not with cargo-binstall',
      fn: async function usesRepositoryToolsAction() {
        expect(WORKFLOW,).toContain('uses: ./.github/actions/repo-tools-setup',);
        expect(WORKFLOW,).toContain('tools: git-policy-cli',);
        // A `TOOLS` line hands tool ids to chromapm, which takes cargo-binstall for the crates it installs itself.
        expect(WORKFLOW.split('\n',).filter(function namesItOutsideChromapm(line: string,): boolean {
          return line.includes('binstall',) && (!line.trimStart().startsWith('TOOLS:',));
        },),).toEqual([],);
        expect(WORKFLOW,).not.toContain('cargo-bins',);
      },
    },),
    it({
      name: 'runs the policy by the names the step env gives, which are the names of the installed program',
      fn: async function namesMatch() {
        expect(WORKFLOW,).toContain('          CLI_PROGRAM: monochromatic-git-policy-cli\n',);
        expect(WORKFLOW,).toContain('          CLI_WORD: monochromatic-git-policy-cli\n',);
        expect(WORKFLOW,).toContain('          CLI_SETTINGS: monochromatic-git-policy-cli.config.jsonc\n',);
        expect(WORKFLOW,).toContain('node package/monorepo-task/core-exec/src/catalog-specifiers-negative-control.ts',);
      },
    },),
    it({
      name: 'has a GitHub release archive address and a SHA-256 in the lock for both Linux platforms the action supports',
      fn: async function lockHasArchives() {
        /**
         The lock row of the git policy CLI.
         */
        const row = LOCK.tools['cargo:monochromatic-git-policy-cli'];
        for (const platform of ['linux-x64', 'linux-arm64',] as const) {
          const artifact = row?.artifacts[platform];
          expect(artifact?.url.startsWith('https://github.com/Aquaticats/Monochromatic/releases/download/',),).toBe(true,);
          expect(artifact?.sha256.length,).toBe(SHA256_HEX_LENGTH,);
          expect(Array.from(artifact?.sha256 ?? '',).every(function isHexDigit(character: string,) {
            return '0123456789abcdef'.includes(character,);
          },),).toBe(true,);
        }
      },
    },),
  ],
},);
