import { copyFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn from 'nano-spawn';
import {
  OXLINT_PLUGIN_TEST_ROOT,
} from './fixture-paths.ts';
import {
  type OxlintProcessOutput,
  outputFromSpawnError,
  OxlintOutputParseError,
} from './oxlint-process-output.ts';

/**
 Runs oxlint fixture invocations, copies temp fixtures, and collects rule codes.

 @module
 */

//region Diagnostic and process-output shapes
// The subset of oxlint's JSON diagnostics these helpers keep, the raw shape
// the runner filters it from, and the copied-fixture handle tests dispose of.

/**
 Single diagnostic from oxlint JSON output after plugin filtering.
 */
export type OxlintRuleDiagnostic = {
  /**
   Human-readable diagnostic message.
   */
  readonly message: string;
  /**
   Rule identifier in `plugin(rule-name)` format.
   */
  readonly code: string;
  /**
   Diagnostic severity reported by oxlint.
   */
  readonly severity: string;
  /**
   Source file path reported by oxlint.
   */
  readonly filename: string;
  /**
   Label spans oxlint attaches to the diagnostic, each locating the offending token.
   */
  readonly labels?: readonly {
    /**
     Exact source range the label names.
     */
    readonly span: {
      /**
       UTF-16 offset of the range start in the linted source.
       */
      readonly offset: number;
      /**
       UTF-16 length of the range.
       */
      readonly length: number;
      /**
       One-based line of the range start.
       */
      readonly line: number;
      /**
       One-based column of the range start.
       */
      readonly column: number;
    };
  }[];
};

/**
 Raw diagnostic shape emitted by oxlint before runner-level diagnostics are filtered out.
 */
type OxlintDiagnostic = Omit<OxlintRuleDiagnostic, 'code'> & {
  /**
   Rule identifier, absent for runner-level diagnostics.
   */
  readonly code?: string;
};

/**
 Top-level oxlint `--format json` output.
 */
type OxlintOutput = {
  /**
   Diagnostics emitted for the target file.
   */
  readonly diagnostics: readonly OxlintDiagnostic[];
};

/**
 Disposable temp copy of a fixture file.
 */
export type TempFixtureFile = {
  /**
   Absolute path to copied fixture file.
   */
  readonly filePath: string;
  /**
   Removes temp directory that contains fixture copy.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

//endregion Diagnostic and process-output shapes

/**
 Which fixes an oxlint run writes back to the target file.
 
 `fixes` passes `--fix`; `fixes-and-suggestions` also passes `--fix-suggestions`.
 */
export type OxlintFixMode = 'fixes' | 'fixes-and-suggestions';

/**
 Longest one fixture lint may run before its oxlint child is killed, in milliseconds.

 The 13-file package lint recorded in `doc/troubleshooting/oxlint-prefer-readonly-incremental-cache.md`
 (section `Final Linux x64 measurements over 13 files and 479 rules all reported zero diagnostics`)
 took 1.41 to 2.03 seconds wall, and single fixture runs are a fraction of that;
 a minute leaves wide room for a loaded host while cutting off a child that can never finish.
 */
const OXLINT_FIXTURE_TIMEOUT_MS = 60_000;

/**
 Options for running oxlint against a fixture target.
 */
export type RunOxlintFixtureParams = {
  /**
   Diagnostic code prefix to keep, including opening parenthesis.
   */
  readonly codePrefix: `${string}(`;
  /**
   Config flag spelling accepted by the plugin's fixture setup.
   */
  readonly configFlag: '-c' | '--config';
  /**
   Absolute path to fixture oxlint config.
   */
  readonly fixtureConfig: string;
  /**
   Absolute path to target source file.
   */
  readonly target: string;
  /**
   Optional Oxlint worker count for resource-sensitive plugin tests.
   */
  readonly threads?: number;
  /**
   Fixes to write back to the target. When absent the run only lints and leaves the target untouched.
   */
  readonly fix?: OxlintFixMode;
  /**
   Variables added to the environment of the oxlint process, such as a fault injection loaded through
   `NODE_OPTIONS`. Absent variables keep the environment of the test process.
   */
  readonly environment?: Readonly<Record<string, string>>;
  /**
   When true, a non-empty standard error fails the run, naming the target and the captured stderr.
   */
  readonly requireEmptyStderr?: boolean;
  /**
   Longest the oxlint process may run, in milliseconds. Defaults to {@link OXLINT_FIXTURE_TIMEOUT_MS}.
   */
  readonly timeoutMs?: number;
};

/**
 Options for copying a source fixture into a disposable temp directory.
 */
export type CreateTempFixtureFileParams = {
  /**
   Basename for copied temp file.
   */
  readonly fileName: string;
  /**
   Source fixture path to copy into temp directory.
   */
  readonly sourcePath: string;
  /**
   Temp directory prefix passed to `mkdtempSync`.
   */
  readonly tempPrefix: string;
};


//region Output parsing and fix flags
// Turning the process output into typed diagnostics, and the flags that make
// oxlint write its fixes back to the target file.

/**
 Parses oxlint JSON output into typed diagnostics.
 
 @param params - target, config and process output of the run
 
 @returns parsed oxlint output
 
 @throws {@link OxlintOutputParseError} naming the target and config and carrying the stdout, stderr and command
 when the stdout is not JSON, with the JSON parse failure as `cause`
 
 @example
 ```ts
 const output = parseOxlintOutput({ target, fixtureConfig, output: processOutput });
 ```
 */
function parseOxlintOutput(
  params: {
    readonly target: string;
    readonly fixtureConfig: string;
    readonly output: OxlintProcessOutput;
  },
): OxlintOutput {
  /**
   Run details the failure message reports.
   */
  const {
    target,
    fixtureConfig,
    output: processOutput,
  } = params;
  try {
    /* oxlint-disable typescript/no-unsafe-assignment -- JSON.parse returns unknown JSON; OxlintOutput validates the consumed shape for tests. */
    /**
     Parsed oxlint output trusted by fixture tests.
     */
    const output: OxlintOutput = JSON.parse(processOutput.stdout,);
    /* oxlint-enable typescript/no-unsafe-assignment */
    return output;
  }
  catch (error: unknown) {
    throw new OxlintOutputParseError({
      target,
      fixtureConfig,
      output: processOutput,
      cause: error,
    },);
  }
}

/**
 Returns the oxlint flags that write fixes back to the target.
 
 @param fix - requested fix mode
 
 @returns the flags of the mode
 
 @example
 ```ts
 fixFlags('fixes-and-suggestions');
 ```
 */
function fixFlags(fix: OxlintFixMode,): readonly string[] {
  if (fix === 'fixes')
    return ['--fix',];
  return [
    '--fix',
    '--fix-suggestions',
  ];
}

//endregion Output parsing and fix flags

//region Fixture runs and temp copies
// Running oxlint against one fixture target with plugin filtering, and copying
// a source fixture into a disposable directory its disposer removes.

/**
 Whether a spawn failure was caused by the timeout's abort signal.

 @param error - rejected value from `spawn`

 @returns `true` when nano-spawn reports the child was canceled by its signal

 @example
 ```ts
 isCanceledProcessError({ isCanceled: true });
 ```
 */
function isCanceledProcessError(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('isCanceled' in error)
    && (error.isCanceled === true);
}

/**
 Runs oxlint with a fixture config and filters diagnostics to one plugin.

 Oxlint reports a plugin that threw, and a source it could not parse, as a diagnostic with no rule code. Keeping
 only the diagnostics of one plugin would drop those silently, and a fixture expecting no findings would pass
 while the plugin crashed, so such a diagnostic fails the run instead.

 A fix run (the `fix` option) rewrites the target and applies the same rule. A plugin that crashes fixes
 nothing, so a test that reads the target back to show a source was left alone would otherwise pass through
 the crash.

 @param params - oxlint fixture invocation details

 @returns plugin diagnostics left after the run, sorted exactly as oxlint emitted them

 @throws {@link Error} naming the target and every message when oxlint emitted a diagnostic with no rule code

 @throws {@link OxlintOutputParseError} when oxlint printed text instead of JSON, such as when a plugin failed to load

 @example
 ```ts
 await runOxlintFixture({ codePrefix: 'tsdoc(', configFlag: '--config', fixtureConfig, target });
 ```
 */
export async function runOxlintFixture(
  params: RunOxlintFixtureParams,
): Promise<readonly OxlintRuleDiagnostic[]> {
  /**
   Oxlint invocation details for this fixture run.
   */
  const {
    codePrefix,
    configFlag,
    fixtureConfig,
    target,
    threads,
    fix,
    environment,
    requireEmptyStderr,
    timeoutMs = OXLINT_FIXTURE_TIMEOUT_MS,
  } = params;
  /**
   Captures the output of oxlint whether diagnostics make the process exit non-zero or not.
   
   @returns captured oxlint output
   */
  async function captureOutput(): Promise<OxlintProcessOutput> {
    try {
      /**
       Successful oxlint process output.
       */
      const result = await spawn(
        'oxlint',
        [
          ...threads === undefined ? [] : [
            '--threads',
            String(threads,),
          ],
          ...fix === undefined ? [] : fixFlags(fix,),
          '--format',
          'json',
          configFlag,
          fixtureConfig,
          target,
        ],
        {
          cwd: OXLINT_PLUGIN_TEST_ROOT,
          ...environment === undefined ? {} : { env: environment, },
          signal: AbortSignal.timeout(timeoutMs,),
          killSignal: 'SIGKILL',
        },
      );
      return {
        command: result.command,
        stdout: result.stdout,
        stderr: result.stderr,
      };
    }
    catch (error: unknown) {
      if (isCanceledProcessError(error,)) {
        throw new Error(
          `oxlint did not finish within ${String(timeoutMs,)} ms while linting ${target} with the config ${fixtureConfig}; its process was killed.`,
          { cause: error, },
        );
      }
      return outputFromSpawnError({ error, },);
    }
  }

  /**
   Captured process output and command line of this fixture run.
   */
  const processOutput = await captureOutput();
  /**
   Standard error with surrounding whitespace removed, so a bare newline does not fail a check.
   */
  const stderrText = processOutput.stderr
    .trim();
  if ((requireEmptyStderr === true) && (stderrText.length > 0))
    throw new Error(`oxlint wrote to standard error while linting ${target}:\n${processOutput.stderr}`,);
  /**
   Parsed oxlint JSON output for the fixture run.
   */
  const output = parseOxlintOutput({
    target,
    fixtureConfig,
    output: processOutput,
  },);
  /**
   Diagnostics emitted by oxlint before plugin filtering.
   */
  const { diagnostics, } = output;
  /**
   Diagnostics oxlint emitted for something other than a rule, such as a plugin that threw.
   */
  const runnerFailures = diagnostics
    .filter(function hasNoRuleCode(diagnostic,): boolean {
      return (typeof diagnostic.code) !== 'string';
    },);
  if (runnerFailures.length > 0) {
    throw new Error(
      [
        `oxlint emitted ${String(runnerFailures.length,)} diagnostic(s) with no rule code while linting ${target},`,
        'which is how it reports a plugin that threw or a source it could not parse:',
        ...runnerFailures.map(function describeFailure(diagnostic,): string {
          return diagnostic.message;
        },),
      ]
        .join('\n',),
    );
  }
  /**
   Diagnostics belonging to the requested plugin only.
   */
  const pluginDiagnostics = diagnostics
    .filter(
    function keepPluginDiagnostic(
      diagnostic,
    ): diagnostic is OxlintRuleDiagnostic {
      if ((typeof diagnostic.code) !== 'string')
        return false;
      return diagnostic.code
        .startsWith(codePrefix,);
    },
    );
  return pluginDiagnostics;
}

/**
 Creates a temp fixture copy with disposal-backed directory cleanup.
 
 @param params - fixture source, temp basename, and directory prefix
 
 @returns copied temp fixture file handle
 
 @example
 ```ts
 using fixture = createTempFixtureFile({ fileName: 'case.ts', sourcePath, tempPrefix: 'oxlint-case-' });
 ```
 */
export async function createTempFixtureFile(
  params: CreateTempFixtureFileParams,
): Promise<TempFixtureFile> {
  /**
   Temp fixture source, basename, and directory prefix.
   */
  const {
    fileName,
    sourcePath,
    tempPrefix,
  } = params;
  /**
   Unique temp directory owning this fixture copy, removed again if copying
   fails.
   */
  const directory = await usingTempDirectory({ prefix: tempPrefix, },);
  /**
   Disposables transferred to the returned fixture file.
   */
  await using cleanup = new AsyncDisposableStack();
  cleanup.use(directory,);
  /**
   Absolute path to temp fixture copy.
   */
  const filePath = resolve(
    directory.path,
    fileName,
  );
  await copyFile(
    sourcePath,
    filePath,
  );
  /**
   Disposables restored by the returned fixture file scope.
   */
  const owned = cleanup.move();
  return {
    filePath,
    async [Symbol.asyncDispose](): Promise<void> {
      await owned.disposeAsync();
    },
  };
}

//endregion Fixture runs and temp copies

//region Rule code collection
// Collapsing the diagnostics of a run into the sorted unique rule codes a test
// asserts against.

/**
 Extracts sorted unique rule codes from diagnostics.
 
 @param diagnostics - plugin diagnostics
 
 @returns sorted unique diagnostic codes
 
 @example
 ```ts
 uniqueRuleCodes(diagnostics);
 ```
 */
export function uniqueRuleCodes(
  diagnostics: readonly OxlintRuleDiagnostic[],
): readonly string[] {
  return [
    ...new Set(diagnostics.map(
      function pickCode(diagnostic,): string {
        return diagnostic.code;
      },
    ),),
  ].toSorted();
}

//endregion Rule code collection
