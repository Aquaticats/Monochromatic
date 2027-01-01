/**
 A policy claim record that cannot be read as a claim.

 A claim is what tells a start which table and suppression preference another tunnel holds,
 and a record that is not JSON names none of them. Refusing every start and teardown over
 it wedged the machine until root removed the file, so the record is moved aside, kept
 under a name that says what it is, and treated as absent.

 @module
 */

import {
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  POLICY_CLAIM_ABSENT,
  policyClaimPath,
  readPolicyClaim,
} from '../dist/final/node/tunnel-policy-claim.mjs';
import {
  policyResourcesTakenByOthers,
  readAllPolicyClaims,
} from '../dist/final/node/tunnel-policy-claims.mjs';

/**
 Interface whose damaged claim the case writes.
 */
const INTERFACE = 'wgdamaged';

/**
 Interface of the other tunnel whose start scans the same runtime directory.
 */
const OTHER_INTERFACE = 'wgother';

/**
 What one read of a damaged claim answered and what the directory holds afterwards.
 */
type DamagedClaimRead = {
  /**
   What the interface's own read answered.
   */
  readonly claim: Awaited<ReturnType<typeof readPolicyClaim>>;

  /**
   Interface names another interface's allocation scan read.
   */
  readonly scanned: readonly string[];

  /**
   Tables another interface's allocator sees as taken.
   */
  readonly takenTables: number;

  /**
   Text of the record as it was kept beside the original, absent when none was kept.
   */
  readonly keptText?: string;
};

/**
 Runs one case in an empty runtime directory of its own.

 @param text - What the damaged claim record holds.

 @returns What the reads answered and what was kept.
 */
async function readsOfDamagedClaim({ text, }: { readonly text: string; },): Promise<DamagedClaimRead> {
  /**
   Scratch runtime directory of this case.
   */
  const runtime = await mkdtemp(join(scratchRoot(), 'wg-quicker-damaged-claim-',),);
  /**
   The setting this case had before it started.
   */
  const previous = process.env.WG_QUICKER_RUNTIME_DIRECTORY;
  process.env.WG_QUICKER_RUNTIME_DIRECTORY = runtime;
  await using restore = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (previous === undefined)
        delete process.env.WG_QUICKER_RUNTIME_DIRECTORY;
      else
        process.env.WG_QUICKER_RUNTIME_DIRECTORY = previous;
      await rm(runtime, { force: true, recursive: true, },);
    },
  };
  await writeFile(policyClaimPath({ interfaceName: INTERFACE, },), text,);
  /**
   What the interface's own read answered.
   */
  const claim = await readPolicyClaim({ interfaceName: INTERFACE, },);
  /**
   The claims another interface's allocation scan reads.
   */
  const scanned = (await readAllPolicyClaims()).map(function named(entry,): string {
    return entry.interfaceName;
  },);
  /**
   What another interface's allocator sees as taken.
   */
  const taken = await policyResourcesTakenByOthers({ interfaceName: OTHER_INTERFACE, },);
  /**
   Name the unreadable record was moved to, when one was moved.
   */
  const kept = (await readdir(runtime,)).find(function isKept(name,): boolean {
    return name.includes('.policy.json.unreadable-',);
  },);
  return {
    claim,
    scanned,
    takenTables: taken.tables.size,
    ...(kept === undefined ? {} : { keptText: await readFile(join(runtime, kept,), 'utf8',), }),
  };
}

await describe({
  name: 'a damaged policy claim record',
  // One at a time: each case owns the runtime directory setting of the process.
  concurrency: 1,
  children: [
    it({
      name: 'is moved beside itself and treated as absent, so the interface is not refused and another interface still allocates',
      fn: async () => {
        /**
         Text that is not JSON at all.
         */
        const damaged = 'not json';
        const { claim, scanned, takenTables, keptText, } = await readsOfDamagedClaim({ text: damaged, },);
        expect(claim,).toBe(POLICY_CLAIM_ABSENT,);
        expect(scanned,).toEqual([],);
        expect(takenTables,).toBe(0,);
        expect(keptText,).toBe(damaged,);
      },
    },),
    it({
      name: 'is also moved aside when it is JSON but names none of the fields a claim has',
      fn: async () => {
        const { claim, scanned, takenTables, keptText, } = await readsOfDamagedClaim({ text: '{}', },);
        expect(claim,).toBe(POLICY_CLAIM_ABSENT,);
        expect(scanned,).toEqual([],);
        expect(takenTables,).toBe(0,);
        expect(keptText,).toBe('{}',);
      },
    },),
  ],
},);
