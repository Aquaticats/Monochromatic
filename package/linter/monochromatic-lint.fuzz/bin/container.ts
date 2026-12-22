#!/usr/bin/env node
/**
 Build instrumented targets with a read-only compiler, then fuzz without host mounts.
 Throws when an option other than `--build-only` is given, the compiler is not nightly, or a step fails.
 */
import {
  cp,
  mkdir,
  mkdtempDisposable,
  mkdtemp,
} from 'node:fs/promises';
import { join } from 'node:path';

import {
  fuzzBaseImage,
} from '@monochromatic-dev/test-container-core/ts/native-fuzz-base-image.ts';
import { runCommand } from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';
import { buildInstrumented } from './fuzz-build.ts';
import {
  FuzzVerificationError,
  scratchBase,
} from './fuzz-constants.ts';
import { prepareBuildContext } from './fuzz-context.ts';
import {
  buildRunImage,
  fuzzTargets,
} from './fuzz-run.ts';

/**
 Read one line of output from the host compiler.

 @param args - arguments of `rustc`

 @returns the trimmed standard output

 @throws NativeVerificationError when `rustc` exits nonzero

 @example
 ```ts
 const version = await rustc(['--version']);
 ```
 */
async function rustc(args: readonly string[]): Promise<string> {
  return (await runCommand({
    command: 'rustc',
    args,
    capture: true,
  })).stdout
    .trim();
}

if (process.argv
  .slice(2)
  .some(function isUnknown(argument) {
    return argument !== '--build-only';
  }))
  throw new FuzzVerificationError('Only --build-only is accepted.');
/**
 Whether to stop after the instrumented build.
 */
const buildOnly = process.argv
  .includes('--build-only');
/**
 The fuzz sidecar directory, which is the working directory of the task.
 */
const source = process.cwd();
/**
 The host compiler's sysroot.
 */
const compiler = await rustc([
  '--print',
  'sysroot',
]);
/**
 The host compiler's version text.
 */
const compilerVersion = await rustc(['--version']);
if (!compilerVersion.includes('nightly'))
  throw new FuzzVerificationError('Fuzz instrumentation requires the repository-managed nightly Rust toolchain.');
await mkdir(
  scratchBase,
  { recursive: true },
);
/**
 The disposable build context.
 */
await using context = await mkdtempDisposable(join(
  scratchBase,
  'monochromatic-lint-fuzz-',
));
/**
 Directory that holds one evidence directory per campaign.
 */
const outputRoot = join(
  source,
  'target',
  'verification',
);
await mkdir(
  outputRoot,
  { recursive: true },
);
/**
 The CachyOS image this host's CPU runs, on its latest tag, which both images of this campaign start from.
 */
const base = await fuzzBaseImage({ imageName: 'monochromatic-lint-fuzz', });
/**
 The evidence directory of this campaign.
 */
const evidence = await mkdtemp(join(
  outputRoot,
  'campaign-',
));
await prepareBuildContext({
  source,
  context: context.path,
});
await buildInstrumented({
  context: context.path,
  evidence,
  compiler,
  compilerVersion,
  base,
});
if (buildOnly) {
  await cp(
    join(
      context.path,
      'bin',
    ),
    join(
      evidence,
      'bin',
    ),
    { recursive: true },
  );
  console.log(`Instrumented binaries: ${evidence}`);
} else {
  await buildRunImage({
    context: context.path,
    source,
    base,
  });
  console.log(`Fuzz evidence: ${evidence}`);
  await fuzzTargets(evidence);
}
