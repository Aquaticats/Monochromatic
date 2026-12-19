#!/usr/bin/env node
/**
 Prove panic guards with real executable and public-loader controls in disposable source variants.
 Throws `ScannerVerificationError` when arguments are given or a control does not prove its boundary
 */
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join } from 'node:path';

import { mapInSequence } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

import {
  run,
  ScannerVerificationError,
  snapshot,
  type SnapshotContext,
} from './container-snapshot.ts';
import {
  guardVariants,
  inject,
} from './guard-injection.ts';
import { judge } from './guard-verdict.ts';
import { removalOf } from './removal-of.ts';

/**
 Cargo arguments of the panic-contract test, run in every variant.
 */
const contractCommand: readonly string[] = [
  'cargo',
  'test',
  '--offline',
  '--locked',
  '--test',
  'panic_contract',
  '--',
  '--nocapture',
  '--test-threads=1',
];

/**
 Run one control variant in its own snapshot and keep its verdict as evidence.

 @param variant - the control variant

 @param test - the frozen consumer test

 @throws ScannerVerificationError when the control did not prove the expected boundary

 @example
 ```ts
 await verifyVariant({ variant: 'protected', test });
 ```
 */
async function verifyVariant({
  variant,
  test,
}: {
  readonly variant: string;
  readonly test: string;
}): Promise<void> {
  /**
   The snapshot image and its evidence directory.
   */
  const fixture = await snapshot({
    name: `guard-${variant}`,
    command: contractCommand,
    async transform({
      context,
      scanner,
    }: SnapshotContext): Promise<void> {
      await inject({
        context,
        scanner,
        variant,
        test,
      });
    },
  });
  /**
   Removal of the build context when the variant ends.
   */
  await using _cleanup = removalOf(fixture.context);
  /**
   What the control container left behind.
   */
  const result = await run({
    command: 'podman',
    args: [
      'run',
      '--rm',
      ...fixture.limits,
      '--env',
      'SCANNER_GUARD_HOME=/tester-home',
      '--env',
      'FORBIDDEN_STRINGS_CACHE_DIR=/tester-home/cache',
      fixture.image,
    ],
    allowFailure: true,
    transcript: fixture.evidence,
  });
  /**
   The verdict of this run.
   */
  const verdict = judge({
    variant,
    result,
    stdout: await readFile(
      join(
        fixture.evidence,
        'stdout.log',
      ),
      'utf8',
    ),
    stderr: await readFile(
      join(
        fixture.evidence,
        'stderr.log',
      ),
      'utf8',
    ),
  });
  await writeFile(
    join(
      fixture.evidence,
      'control.json',
    ),
    `${JSON.stringify(
      {
        variant,
        status: verdict.status ?? null,
        expected: verdict.expected,
        protectedPass: verdict.protectedPass,
        disabledFailure: verdict.disabledFailure,
      },
      null,
      2,
    )}\n`,
  );
  if (!verdict.expected)
    throw new ScannerVerificationError(`Panic control did not prove the expected boundary: ${variant}; inspect ${fixture.evidence}.`);
}

if (process.argv
  .length
  !== 2) throw new ScannerVerificationError('This task accepts no arguments.');
/**
 The committed consumer, frozen once: edits during a multi-variant campaign must not change its assertions.
 */
const test = await readFile(
  join(
    import.meta.dirname,
    'guard-fixture.rs.txt',
  ),
  'utf8',
);
await mapInSequence({
  items: guardVariants,
  run: function verifyOf(variant) {
    return verifyVariant({
      variant,
      test,
    });
  },
});
