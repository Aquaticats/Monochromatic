/**
 The nested compositor (`package/nested-wayland-session/cli`) that every window test of the Rust tests check starts: its
 build, taken from the GitHub cache when its source has not changed, once a leg, and what it draws with on the runner.

 A build restored from the cache is checked before a test uses it: it starts and names the version its manifest
 declares. A missing, unreachable or unusable cached build makes the leg build the compositor as it did before, and says
 so. A leg that tests the compositor crate itself always builds it fresh.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  mkdir,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  NESTED_COMPOSITOR_BINARY_PATH,
  NESTED_COMPOSITOR_CACHE_VERIFIED_MARKER,
} from './ci-push-checks-nested-compositor-cache-key-rules.ts';
import {
  redReasonOf,
} from './ci-push-checks-package-tests-task.ts';
import { WINDOW_COMPOSITOR_CRATE, } from './ci-push-checks-rust-tests-other-checks.ts';
import type {
  CrateFetcher,
  NeededStepRunner,
} from './ci-push-checks-rust-tests-run.ts';
import {
  runProgram,
  say,
  type ProgramRequest,
  type ProgramResult,
} from './github-actions-step-support.ts';

//region Constants

/**
 The task that builds the compositor, which every window test starts.
 */
export const WINDOW_COMPOSITOR_BUILD_TASK: string = `//${WINDOW_COMPOSITOR_CRATE}:build`;

//endregion Constants

//region Checking and building it

/**
 What a check of a cached compositor build found.
 */
export type CachedCompositorVerdict = {
  /**
   Whether the build starts and names its declared version.
   */
  readonly usable: boolean;
  /**
   Whether nothing was restored at the program's path at all.
   */
  readonly missing: boolean;
  /**
   What the check printed or why the build is unusable.
   */
  readonly detail: string;
};

/**
 What became of the compositor before a leg's window tests ran.
 */
export type CompositorPreparation = {
  /**
   Why no window test can run, or an empty string.
   */
  readonly reason: string;
  /**
   Whether this leg built a fresh compositor.
   */
  readonly built: boolean;
  /**
   Whether a cached compositor passed the check and was taken.
   */
  readonly fromCache: boolean;
};

/**
 Reads the name and version a crate's manifest declares in its `[package]` table.

 @param manifestText - Contents of `Cargo.toml`

 @returns The package name and version

 @throws {@link Error} When the manifest lacks either field

 @example
 ```ts
 compositorIdentityOf({ manifestText: '...' });
 ```
 */
function compositorIdentityOf({ manifestText, }: { readonly manifestText: string; },): {
  readonly name: string;
  readonly version: string;
} {
  /**
   The manifest's lines, trimmed.
   */
  const lines = manifestText.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },);
  /**
   Where the `[package]` table starts, or -1 when there is none.
   */
  const packageStart = lines.indexOf('[package]',);
  /**
   Where the table after it starts, or the end of the manifest.
   */
  const nextTable = lines.findIndex(function afterPackage(
    line: string,
    at: number,
  ): boolean {
    return (at > packageStart)
      && line.startsWith('[',)
      && line.endsWith(']',);
  },);
  /**
   The lines of the `[package]` table, empty when it is absent.
   */
  const packageLines = packageStart === (-1)
    ? []
    : lines.slice(
      packageStart + 1,
      nextTable === (-1) ? undefined : nextTable,
    );
  /**
   The values found so far, by manifest key.
   */
  const fields = new Map<string, string>();
  for (const line of packageLines) {
    for (const key of [
      'name',
      'version',
    ]) {
      /**
       The value when this line assigns the key.
       */
      const start = `${key} = "`;
      if (!line.startsWith(start,)) continue;
      /**
       Where the value ends.
       */
      const end = line.indexOf(
        '"',
        start.length,
      );
      if (end !== (-1)) fields.set(
        key,
        line.slice(
          start.length,
          end,
        ),
      );
    }
  }
  /**
   The manifest's name.
   */
  const name = fields.get('name',);
  /**
   The manifest's version.
   */
  const version = fields.get('version',);
  if ((name === undefined) || (version === undefined)) {
    throw new Error('the nested compositor manifest names no package name or version',);
  }
  return {
    name,
    version,
  };
}

/**
 Checks a build restored from the cache: it must be there, start, and print the name and version its manifest declares.

 @param cwd - The checkout root

 @param run - Runs a program, replaced by tests

 @returns Whether the build is usable, with what it printed or why it is not

 @example
 ```ts
 await cachedCompositorVerdictOf({ cwd: process.cwd() });
 ```
 */
export async function cachedCompositorVerdictOf({
  cwd,
  run = runProgram,
}: {
  readonly cwd: string;
  readonly run?: (request: ProgramRequest,) => Promise<ProgramResult>;
},): Promise<CachedCompositorVerdict> {
  /**
   The path the cache restores to.
   */
  const program = join(
    cwd,
    NESTED_COMPOSITOR_BINARY_PATH,
  );
  try {
    await stat(program,);
  }
  catch (error) {
    return {
      usable: false,
      missing: true,
      detail: `no cached build is there (${String(error,)})`,
    };
  }
  /**
   The package name and version the build must name.
   */
  const identity = compositorIdentityOf({ manifestText: await readFile(
    join(
      cwd,
      WINDOW_COMPOSITOR_CRATE,
      'Cargo.toml',
    ),
    'utf8',
  ), },);
  /**
   What the restored program answered to `--version`.
   */
  const answer = await run({
    file: program,
    args: ['--version',],
    cwd,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  if (answer.startErrorCode !== undefined) {
    return {
      usable: false,
      missing: false,
      detail: `it could not be started (${answer.startErrorCode})`,
    };
  }
  if (answer.status !== 0) {
    return {
      usable: false,
      missing: false,
      detail: `its --version ended with status ${String(answer.status,)}`,
    };
  }
  /**
   What it printed.
   */
  /**
   What the restored build printed.
   */
  const { stdout, } = answer;
  /**
   That output without its trailing line break.
   */
  const printed = stdout.trim();
  /**
   The line the manifest's name and version make.
   */
  const expected = `${identity.name} ${identity.version}`;
  if (printed !== expected) {
    return {
      usable: false,
      missing: false,
      detail: `its --version printed ${JSON.stringify(printed,)}, not ${JSON.stringify(expected,)}`,
    };
  }
  return {
    usable: true,
    missing: false,
    detail: printed,
  };
}

/**
 Says which driver the window tests draw with, in the compositor's own words.

 @param cwd - the checkout root

 @returns the lines the compositor answered

 @example
 ```ts
 await drawingLinesOf({ cwd: process.cwd() });
 ```
 */
export async function drawingLinesOf({ cwd, }: { readonly cwd: string; },): Promise<readonly string[]> {
  /**
   What the compositor lists of this runner.
   */
  const listed = await runProgram({
    file: join(
      cwd,
      NESTED_COMPOSITOR_BINARY_PATH,
    ),
    args: ['--list-gpus',],
    cwd,
    captureStdout: true,
  },);
  return [
    `Window tests draw on the processor, a hosted runner has no graphics card. The compositor's --list-gpus ended with status ${String(listed.status,)}:`,
    ...listed.stdout
      .trimEnd()
      .split('\n',)
      .map(function indented(line: string,): string {
        return `    ${line}`;
      },),
  ];
}

/**
 Takes the nested compositor from the cache when its checked build is usable, or builds it as before, and says which
 happened.

 @param cwd - the checkout root

 @param fetch - fetches the compositor's locked dependencies before a build

 @param runNeeded - meets the build task

 @param freshBuild - whether this leg tests the compositor crate itself, so it builds it fresh

 @param verify - checks a cached build, replaced by tests

 @param print - where the step's lines go

 @returns why no window test can run, and whether a fresh build or a cached one is there

 @example
 ```ts
 await compositorFailureOf({ cwd: process.cwd(), fetch, runNeeded });
 ```
 */
export async function compositorFailureOf({
  cwd,
  fetch,
  runNeeded,
  freshBuild = false,
  verify = cachedCompositorVerdictOf,
  print = say,
}: {
  readonly cwd: string;
  readonly fetch: CrateFetcher;
  readonly runNeeded: NeededStepRunner;
  readonly freshBuild?: boolean;
  readonly verify?: (request: { readonly cwd: string; },) => Promise<CachedCompositorVerdict>;
  readonly print?: (line: string,) => void;
},): Promise<CompositorPreparation> {
  /**
   What the cache check found, skipped when the leg builds a fresh compositor.
   */
  const verdict = freshBuild
    ? {
      usable: false,
      missing: true,
      detail: 'the leg tests the nested compositor crate itself',
    }
    : await verify({ cwd, },);
  if ((!freshBuild) && verdict.usable) {
    print(`The nested compositor build comes from the GitHub cache: ${verdict.detail}`,);
    await mkdir(
      dirname(join(
        cwd,
        NESTED_COMPOSITOR_CACHE_VERIFIED_MARKER,
      ),),
      { recursive: true, },
    );
    await writeFile(
      join(
        cwd,
        NESTED_COMPOSITOR_CACHE_VERIFIED_MARKER,
      ),
      `${verdict.detail}\n`,
      'utf8',
    );
    return {
      reason: '',
      built: false,
      fromCache: true,
    };
  }
  if (freshBuild) {
    print('This leg tests the nested compositor crate itself, so its compositor is built fresh here, not taken from the GitHub cache',);
  }
  else if (verdict.missing) {
    print('No nested compositor build came from the GitHub cache (no matching entry, or the cache could not be reached); building it as before',);
  }
  else {
    print(`The nested compositor build in the GitHub cache cannot be used (${verdict.detail}); removing it and building it as before`,);
  }
  // A restored program must not survive an unusable check or stand in the way of a fresh build.
  await rm(
    join(
      cwd,
      NESTED_COMPOSITOR_BINARY_PATH,
    ),
    { force: true, },
  );
  await rm(
    join(
      cwd,
      NESTED_COMPOSITOR_CACHE_VERIFIED_MARKER,
    ),
    { force: true, },
  );
  /**
   What fetching the compositor's locked dependencies left.
   */
  const fetched = await fetch({
    folder: WINDOW_COMPOSITOR_CRATE,
    cwd,
  },);
  if (fetched.status !== 0) {
    return {
      reason: `the locked dependencies of the nested compositor could not be fetched: cargo ended with exit status ${String(fetched.status,)}`,
      built: false,
      fromCache: false,
    };
  }
  /**
   What building it left.
   */
  const built = await runNeeded({
    step: {
      kind: 'task',
      target: WINDOW_COMPOSITOR_BUILD_TASK,
    },
    cwd,
  },);
  /**
   Why the build is red, or an empty string.
   */
  const reason = redReasonOf({ run: built, },);
  if (reason === '') {
    return {
      reason: '',
      built: true,
      fromCache: false,
    };
  }
  return {
    reason: `the nested compositor could not be built: ${reason}`,
    built: false,
    fromCache: false,
  };
}

//endregion Checking and building it
