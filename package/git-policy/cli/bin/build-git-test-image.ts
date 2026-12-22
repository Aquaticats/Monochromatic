#!/usr/bin/env node
/**
 Build the gate's base image: the newest CachyOS image on its `latest` tag with the Rust toolchain `chromapm.lock.json`
 names, Git, Node, pnpm, `strace` and cargo-nextest, and report that compiler's own version line beside the release of
 each pacman package the image got.

 `native:test:container` does the same before it builds the gate image, so this runner exists to build the base ahead of
 time, to rebuild it after a CachyOS update with chosen limits, and to prove what it holds. It pulls the `latest` tag and
 builds only when the pull, `native-test-base.Containerfile` or the browserslist data lock that file's build reads is new
 to this host.
 */
import {
  mkdir,
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  parseContainerLimitOptions,
  runLimitArguments,
} from './container-limits.ts';
import { ensureTestBase, } from '@monochromatic-dev/test-container-core/ts/native-test-base.ts';
import {
  NativeVerificationError,
  runCommand,
} from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';

/**
 Spaces of indentation in the evidence files.
 */
const jsonIndent = 2;

/**
 Pacman packages whose installed releases the build reports: the tools the tests run, taken from the distribution as
 it is (the owner chose no pins, 2026-11-04), so the release each run got is evidence worth keeping.

 Rust is not one of them, and no pacman package replaces it: the image installs the toolchain the lock names with
 pacman's `rustup`, so the compiler is reported by its own version line below rather than as a package release.
 */
const reportedPackages = [
  'git',
  // The real program the upload controls prove against, which the image installs so the gate runs them instead of
  // printing the line that says they did not run
  // (`doc/troubleshooting/git-policy-cli-gate-skips-the-real-git-lfs-controls.md`).
  'git-lfs',
  'nodejs',
  'pnpm',
  'strace',
  'cargo-nextest',
] as const;

/**
 Container limits from the `--memory`, `--cpus` and `--pids-limit` options, and any extra arguments, which are a usage error.
 */
const {
  limits: containerLimits,
  rest: extra,
} = parseContainerLimitOptions({
  options: process.argv
    .slice(2),
  acceptPidsLimit: true,
});
if (extra.length > 0)
  throw new NativeVerificationError(`Only --memory <size>, --cpus <count> and --pids-limit <count> are accepted, got ${extra.join(' ')}.`);
/**
 Directory under the package's `target/` that keeps the evidence of every image build.
 */
const evidenceRoot = resolve('target/verification');
await mkdir(
  evidenceRoot,
  { recursive: true },
);
/**
 Evidence directory of this build.
 */
const evidence = await mkdtemp(join(
  evidenceRoot,
  'git-image-',
));
/**
 The base image, built now when the registry's current CachyOS image or its Containerfile is new to this host.
 */
const base = await ensureTestBase({ limits: containerLimits, });
/**
 Result of asking the base which release of each reported package it holds, in a container without network.
 */
const reported = await runCommand({
  command: 'podman',
  args: [
    'run',
    '--rm',
    '--init',
    '--network=none',
    ...runLimitArguments({
      limits: containerLimits,
      withPidsLimit: true,
    }),
    base.id,
    'pacman',
    '--query',
    ...reportedPackages,
  ],
  capture: true,
});
/**
 One `<package> <release>` line per reported package, as pacman printed them.
 */
const packages = reported.stdout
  .trim()
  .split('\n');
if (packages.length !== reportedPackages.length)
  throw new NativeVerificationError(`The base image reported ${String(packages.length)} packages, not the ${String(reportedPackages.length)} asked for: ${reported.stdout}`);
/**
 Result of asking the base's Git for its version line, in a container without network.
 */
const gitReported = await runCommand({
  command: 'podman',
  args: [
    'run',
    '--rm',
    '--init',
    '--network=none',
    ...runLimitArguments({
      limits: containerLimits,
      withPidsLimit: true,
    }),
    base.id,
    '/usr/bin/git',
    '--version',
  ],
  capture: true,
});
/**
 The version line the base's Git printed.
 */
const version = gitReported.stdout
  .trim();
if (!version.startsWith('git version '))
  throw new NativeVerificationError(`The base image returned an unexpected Git version line: ${version}`);
/**
 Result of asking the base's compiler for its version line, in a container without network: the toolchain the lock
 names, as `rustc` itself answers it.
 */
const compilerReported = await runCommand({
  command: 'podman',
  args: [
    'run',
    '--rm',
    '--init',
    '--network=none',
    ...runLimitArguments({
      limits: containerLimits,
      withPidsLimit: true,
    }),
    base.id,
    'rustc',
    '--version',
  ],
  capture: true,
});
/**
 The version line the base's compiler printed.
 */
const compiler = compilerReported.stdout
  .trim();
/**
 Whether that line is a nightly's, which is the only kind the lock records: a release number here means the image compiled
 with a distribution compiler, and the gate's evidence would then say nothing about the compiler the releases use.
 */
if (!compiler.includes('-nightly'))
  throw new NativeVerificationError(`The base image's compiler answered ${compiler || 'nothing'}, which is no nightly toolchain; it installs the name chromapm.lock.json records and nothing else.`);
await writeFile(
  join(
    evidence,
    'result.json',
  ),
  `${JSON.stringify(
    {
      ...base,
      version,
      compiler,
      packages,
    },
    null,
    jsonIndent,
  )}\n`,
);
console.log(`${base.built ? 'Built' : 'Found'} the gate base ${base.tag} (${base.id}) on ${base.cachyosImage} (${base.cachyosImageId}); ${compiler}; ${version}; ${packages.join(', ')}; evidence ${evidence}`);
