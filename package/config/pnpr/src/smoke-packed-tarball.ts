import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import spawn from 'nano-spawn';

import {
  binPathInside,
  binTargetsFor,
  importSpecifiersFor,
  type PackedTarballEntry,
  readPackedTarballEntry,
} from './packed-tarball-smoke-targets.ts';

//region Packed tarball smoke testing

/**
 Timeout for one installed package import or one CLI `--help` command.
 The smoke command over the logger and fs-path tarballs took 2.9 s on 2026-12-15;
 the bound only keeps a package that hangs from holding the release job forever.
 */
const SMOKE_PROCESS_TIMEOUT_MS = 30_000;

/**
 Timeout for installing all packed tarballs into the disposable consumer.
 The smoke command over the two published tarballs took 2.9 s on 2026-12-15;
 a package with registry dependencies has until this bound to finish.
 */
const SMOKE_INSTALL_TIMEOUT_MS = 120_000;

/**
 The option CLI smoke tests pass so a bin starts its inert help path.
 */
const CLI_HELP_ARGUMENT = '--help';

/**
 Script the consumer runs to import one tarball's runtime export specifiers.
 */
const IMPORT_SMOKE_SCRIPT = [
  'for (const specifier of process.argv.slice(2)) {',
  '  console.log(\'importing \' + specifier);',
  '  await import(specifier);',
  '}',
  '',
].join('\n',);

/**
 Error for a packed tarball whose installed package cannot be imported or started outside the workspace.
 */
export class PackedTarballSmokeError extends Error {
  /**
   Tarball that failed the smoke test.
   */
  readonly tarball: string;
  /**
   Package name from the packed manifest.
   */
  readonly packageName: string;
  /**
   Package version from the packed manifest.
   */
  readonly version: string;

  /**
   Creates the error naming the tarball, its package version, the failed phase, and the captured output.

   @param tarball - Path of the inspected tarball.

   @param name - Package name from the packed manifest.

   @param version - Package version from the packed manifest.

   @param phase - Smoke phase that failed, such as `import` or `CLI`.

   @param details - Command output or diagnostic explaining the failure.
   */
  constructor(
    {
      tarball,
      name,
      version,
      phase,
      details,
    }: {
      readonly tarball: string;
      readonly name: string;
      readonly version: string;
      readonly phase: string;
      readonly details: string;
    },
  ) {
    super([
      `Packed tarball ${tarball} for ${name}@${version} failed its ${phase} smoke test:`,
      details,
      'The package was not published. Fix the packed package so it installs and runs outside the workspace.',
    ].join('\n',),);
    this.name = 'PackedTarballSmokeError';
    this.tarball = tarball;
    this.packageName = name;
    this.version = version;
  }
}

/**
 Reads captured subprocess output, or the error message when none was captured.

 @param error - Value a failed spawn rejected with.

 @returns Text to include in the smoke-test diagnostic.
 */
function outputOfError(error: unknown,): string {
  if (Error.isError(error,)
    && ('output' in error)
    && ((typeof error.output) === 'string'))
    return error.output;
  if (Error.isError(error,))
    return error.message;
  return String(error,);
}

/**
 Directory under which one disposable consumer directory is created.

 Uses `RUNNER_TEMP` inside Actions or the user cache outside it, both outside the checkout so workspace links cannot satisfy imports.

 @returns Existing or creatable parent directory outside any workspace.
 */
export function smokeParent(): string {
  /**
   Explicit runner temporary directory used by Actions.
   */
  const runnerTemp = process.env
    .RUNNER_TEMP;
  if ((runnerTemp !== undefined) && (runnerTemp !== ''))
    return join(
      runnerTemp,
      'monochromatic-pnpr-smoke',
    );
  /**
   User cache root, or the home cache when XDG_CACHE_HOME is unset.
   */
  const cacheHome = process.env
    .XDG_CACHE_HOME;
  /**
   Base directory that holds the tool's disposable consumer parent.
   */
  const base = ((cacheHome === undefined) || (cacheHome === ''))
    ? join(
      homedir(),
      '.cache',
    )
    : cacheHome;
  return join(
    base,
    'monochromatic-dev',
    'pnpr-smoke',
  );
}

/**
 Installs every packed tarball into one disposable consumer so workspace dependencies in the batch resolve together.

 @param entries - Tarballs and their manifests.

 @param consumer - Disposable directory outside the workspace.

 @throws Error naming every tarball and npm's output when installation fails.
 */
async function installPackedTarballs(
  {
    entries,
    consumer,
  }: {
    readonly entries: readonly PackedTarballEntry[];
    readonly consumer: string;
  },
): Promise<void> {
  await writeFile(
    join(
      consumer,
      'package.json',
    ),
    `${JSON.stringify(
      {
        name: 'pnpr-smoke-consumer',
        private: true,
        type: 'module',
      },
      null,
      2,
    )}\n`,
  );
  /**
   Tarball paths passed to npm in manifest order.
   */
  const tarballs = entries.map(function toTarball(entry,) {
    return entry.tarball;
  },);
  try {
    await spawn(
      'npm',
      [
        'install',
        '--ignore-scripts',
        '--no-audit',
        '--no-fund',
        '--no-save',
        '--package-lock=false',
        '--legacy-peer-deps',
        '--loglevel=error',
        ...tarballs,
      ],
      {
        cwd: consumer,
        timeout: SMOKE_INSTALL_TIMEOUT_MS,
      },
    );
  }
  catch (error: unknown) {
    /**
     Comma-separated tarball list for the failure diagnostic.
     */
    const tarballList = tarballs.join(', ',);
    throw new Error(
      `Packed tarball install smoke test failed for ${tarballList}:\n${outputOfError(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Imports one installed package's runtime specifiers from the disposable consumer.

 @param entry - Tarball and manifest facts.

 @param consumer - Disposable consumer directory holding the installed package.

 @param specifiers - Runtime package specifiers to import.

 @throws {@link PackedTarballSmokeError} when one import fails.
 */
async function importPackedTarball(
  {
    entry,
    consumer,
    specifiers,
  }: {
    readonly entry: PackedTarballEntry;
    readonly consumer: string;
    readonly specifiers: readonly string[];
  },
): Promise<void> {
  try {
    await spawn(
      process.execPath,
      [
        'import-smoke.mjs',
        ...specifiers,
      ],
      {
        cwd: consumer,
        timeout: SMOKE_PROCESS_TIMEOUT_MS,
      },
    );
  }
  catch (error: unknown) {
    throw new PackedTarballSmokeError({
      tarball: entry.tarball,
      name: entry.name,
      version: entry.version,
      phase: 'import',
      details: `Could not import ${specifiers.join(', ',)}:\n${outputOfError(error,)}`,
    },);
  }
}

/**
 Runs one installed bin on its inert `--help` path from the disposable consumer.

 @param entry - Tarball and manifest facts.

 @param consumer - Disposable consumer directory holding the installed package.

 @param target - Bin target as written in the packed manifest.

 @throws {@link PackedTarballSmokeError} when the command fails.
 */
async function runPackedBin(
  {
    entry,
    consumer,
    target,
  }: {
    readonly entry: PackedTarballEntry;
    readonly consumer: string;
    readonly target: string;
  },
): Promise<void> {
  /**
   Path of the installed bin inside the consumer's node_modules.
   */
  const binPath = binPathInside({
    packageRoot: join(
      consumer,
      'node_modules',
      ...entry.segments,
    ),
    target,
  },);
  try {
    await spawn(
      process.execPath,
      [
        binPath,
        CLI_HELP_ARGUMENT,
      ],
      {
        cwd: consumer,
        timeout: SMOKE_PROCESS_TIMEOUT_MS,
      },
    );
  }
  catch (error: unknown) {
    throw new PackedTarballSmokeError({
      tarball: entry.tarball,
      name: entry.name,
      version: entry.version,
      phase: 'CLI',
      details: `Could not run ${target} ${CLI_HELP_ARGUMENT}:\n${outputOfError(error,)}`,
    },);
  }
}

/**
 Installs packed tarballs into a disposable consumer outside the workspace and smoke-tests every runtime export and bin.

 @param tarballs - Paths of the packed tarballs to test.

 @param temporaryParent - Optional parent for the disposable consumer, for tests; defaults outside the workspace.

 @throws {@link PackedTarballSmokeError} when a packed package fails to import or start.

 @throws Error when a tarball's manifest is unusable, no tarballs were given, or installation fails.

 @example
 ```ts
 await smokeTestPackedTarballs({ tarballs: ['pack/package.tgz'] });
 ```
 */
export async function smokeTestPackedTarballs(
  {
    tarballs,
    temporaryParent,
  }: {
    readonly tarballs: readonly string[];
    readonly temporaryParent?: string;
  },
): Promise<void> {
  if (tarballs.length === 0)
    throw new Error('No packed tarballs to smoke test',);
  /**
   Manifests and install paths of every tarball in the batch.
   */
  const entries = await Promise.all(tarballs.map(async function readEntry(tarball,) {
    return await readPackedTarballEntry({ tarball, },);
  },),);
  /**
   Parent directory that holds the disposable consumer outside the workspace.
   */
  const parent = temporaryParent ?? smokeParent();
  await mkdir(
    parent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   Disposable consumer directory for this batch.
   */
  const consumer = await mkdtemp(join(
    parent,
    'consumer-',
  ),);
  /**
   Disposable handle that removes the consumer directory when this scope exits.
   */
  await using _removedAfterSmokeTest = {
    [Symbol.asyncDispose]: async function removeConsumer(): Promise<void> {
      await rm(
        consumer,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
  await installPackedTarballs({
    entries,
    consumer,
  },);
  await writeFile(
    join(
      consumer,
      'import-smoke.mjs',
    ),
    IMPORT_SMOKE_SCRIPT,
  );
  await Promise.all(entries.map(async function smokeEntry(entry,) {
    /**
     Runtime package specifiers the packed manifest exposes.
     */
    const specifiers = importSpecifiersFor({
      name: entry.name,
      manifest: entry.manifest,
    },);
    /**
     Bin targets the packed manifest declares.
     */
    const bins = binTargetsFor(entry.manifest,);
    if ((specifiers.length === 0) && (bins.length === 0))
      throw new PackedTarballSmokeError({
        tarball: entry.tarball,
        name: entry.name,
        version: entry.version,
        phase: 'entry',
        details: 'Packed manifest declares neither an importable runtime entry nor a bin to smoke test.',
      },);
    /**
     Every check this package must pass from the disposable consumer.
     */
    const checks: Promise<void>[] = bins.map(function toBinCheck(target,) {
      return runPackedBin({
        entry,
        consumer,
        target,
      },);
    },);
    if (specifiers.length > 0) {
      checks.push(importPackedTarball({
        entry,
        consumer,
        specifiers,
      },),);
    }
    await Promise.all(checks,);
  },),);
}

//endregion Packed tarball smoke testing
