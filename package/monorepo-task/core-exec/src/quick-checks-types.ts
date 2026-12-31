/**
 The shapes the quick-checks command reads its table, its change and its results through.

 One check says what in a change calls for it and what runs; the change view says what the changed files hold that a
 pattern cannot say; a result says whether one check passed, failed, could not start or was not needed.

 @module
 */

//region What one check is

/**
 One program action: the program and its arguments, with the base commit passed as `SINCE` when the program reads a
 range of changed files.

 @example
 ```ts
 const action: QuickCheckProgramAction = { kind: 'program', program: 'node', args: ['script.ts'], setsSince: true };
 ```
 */
export type QuickCheckProgramAction = {
  /**
   The action kind that starts one program.
   */
  readonly kind: 'program';
  /**
   The program's name, found on `PATH`.
   */
  readonly program: string;
  /**
   The arguments after the program's name, which no shell reads.
   */
  readonly args: readonly string[];
  /**
   Whether the base commit is given as the `SINCE` environment variable.
   */
  readonly setsSince?: boolean;
};

/**
 One action a check runs: a program, named unit-test files through the repository's test discovery, or the core-exec
 unit tests that name the workflow and action folders.

 @example
 ```ts
 const action: QuickCheckAction = { kind: 'unit-tests', files: ['package/a/b/src/x.unit.test.ts'] };
 ```
 */
export type QuickCheckAction =
  | QuickCheckProgramAction
    | {
      /**
       The action kind that runs named unit-test files through the repository's discovery program.
       */
      readonly kind: 'unit-tests';
      /**
       The repository-relative unit-test files to run.
       */
      readonly files: readonly string[];
    }
    | {
      /**
       The action kind that runs every core-exec unit test naming the workflow or action folders.
       */
      readonly kind: 'workflow-folder-tests';
    };

/**
 What in a change calls for a check.

 A changed-paths selector reuses the push-checks catalogue's choice when it names a catalogue check, and otherwise reads
 its own patterns through the same matcher and dependency graph. The other two selectors read facts about a changed
 file's text that a path pattern cannot say.

 @example
 ```ts
 const selector: QuickCheckSelector = { kind: 'changed-paths', reads: ['package/a/b/'], sharedInputs: [] };
 ```
 */
export type QuickCheckSelector =
  | {
    /**
     The selector kind that chooses a check by the changed paths it reads.
     */
    readonly kind: 'changed-paths';
    /**
     The id of the push-checks catalogue entry whose reads and shared inputs choose this check, when one does.
     */
    readonly catalogueCheckId?: string;
    /**
     The check's own path patterns, when no catalogue entry chooses it.
     */
    readonly reads?: readonly string[];
    /**
     Whether every tracked path selects this check, when no catalogue entry chooses it.
     */
    readonly wholeTree?: boolean;
    /**
     The patterns that replace the plan's shared inputs, when no catalogue entry chooses it.
     */
    readonly sharedInputs?: readonly string[];
  }
    | {
      /**
       The selector kind that chooses a check when a changed file's old or new text names one of its program words.
       */
      readonly kind: 'changed-files-name-a-program';
      /**
       The program names a changed file can hold, such as `podman` or `docker`.
       */
      readonly programs: readonly string[];
    }
    | {
      /**
       The selector kind that chooses a check when the Rust version in `chromapm.lock.json` changed.
       */
      readonly kind: 'rust-toolchain-version-changed';
    };

/**
 One quick check: its id, its name, what in a change calls for it and what runs.

 @example
 ```ts
 const check: QuickCheck = {
   id: 'lint',
   name: 'the repository linter',
   calledBy: { kind: 'changed-paths', catalogueCheckId: 'lint' },
   runs: [{ kind: 'program', program: 'node', args: ['script.ts'], setsSince: true }],
 };
 ```
 */
export type QuickCheck = {
  /**
   The stable id a result line names.
   */
  readonly id: string;
  /**
   Plain words saying what the check is for.
   */
  readonly name: string;
  /**
   What in a change calls for the check.
   */
  readonly calledBy: QuickCheckSelector;
  /**
   What the check runs, in order.
   */
  readonly runs: readonly QuickCheckAction[];
  /**
   Whether the core-exec package is built once before the check starts, for a check that reads its built output.
   */
  readonly buildsCoreExecFirst?: boolean;
};

//endregion What one check is

//region What a change looks like

/**
 What the selection and the run read of one change between its base and its head.

 @example
 ```ts
 const change: ChangeView = {
   changedPaths: new Set(['package/a/b/src/index.ts']),
   pathsNamingPrograms: new Set(),
   rustToolchainVersionChanged: false,
   baseCommit: 'base',
   headCommit: 'head',
 };
 ```
 */
export type ChangeView = {
  /**
   The repository-relative paths that differ between the base and the head.
   */
  readonly changedPaths: ReadonlySet<string>;
  /**
   The changed paths whose old or new text names a program word a selector asks for.
   */
  readonly pathsNamingPrograms: ReadonlySet<string>;
  /**
   Whether the Rust version in `chromapm.lock.json` differs between the base and the head.
   */
  readonly rustToolchainVersionChanged: boolean;
  /**
   The commit the change starts after.
   */
  readonly baseCommit: string;
  /**
   The commit the change ends at.
   */
  readonly headCommit: string;
};

//endregion What a change looks like

//region What running a program answers

/**
 What one program run answered.

 @example
 ```ts
 const result: QuickCheckProgramResult = { status: 0, stdout: '', stderr: '' };
 ```
 */
export type QuickCheckProgramResult = {
  /**
   The exit status the program ended with, or 127 when it could not start.
   */
  readonly status: number;
  /**
   Everything the program wrote to standard output.
   */
  readonly stdout: string;
  /**
   Everything the program wrote to standard error.
   */
  readonly stderr: string;
  /**
   The operating system's error code when the program could not start at all.
   */
  readonly startErrorCode?: string;
};

/**
 One request to run a program.

 @example
 ```ts
 const request: RunProgramRequest = { program: 'node', args: ['script.ts'], cwd: '/repo', env: { SINCE: 'base' } };
 ```
 */
export type RunProgramRequest = {
  /**
   The program's name, found on `PATH`.
   */
  readonly program: string;
  /**
   The arguments after the program's name.
   */
  readonly args: readonly string[];
  /**
   The folder the program runs in.
   */
  readonly cwd: string;
  /**
   Environment variables added to this process's own for the child.
   */
  readonly env: Readonly<Record<string, string>>;
};

/**
 What runs one program for the quick-checks command.

 An injected runner lets a unit test answer with stand-in results, including a program that cannot start.
 */
export type RunProgram = (request: RunProgramRequest,) => Promise<QuickCheckProgramResult>;

//endregion What running a program answers

//region What a check's result says

/**
 What one check ended as.

 `not-needed` names a check no changed path called for, `cannot-start` one whose program never started, and `failed`
 one whose program ran and refused.

 @example
 ```ts
 const status: QuickCheckStatus = 'passed';
 ```
 */
export type QuickCheckStatus = 'passed' | 'failed' | 'cannot-start' | 'not-needed';

/**
 One check's result.

 @example
 ```ts
 const result: QuickCheckResult = { id: 'lint', name: 'the repository linter', status: 'passed', seconds: 1.2, reasons: [] };
 ```
 */
export type QuickCheckResult = {
  /**
   The check's stable id.
   */
  readonly id: string;
  /**
   The check's plain-word name.
   */
  readonly name: string;
  /**
   What the check ended as.
   */
  readonly status: QuickCheckStatus;
  /**
   How many seconds the check took, zero when it was not needed.
   */
  readonly seconds: number;
  /**
   The lines that say why a red check is red.
   */
  readonly reasons: readonly string[];
};

/**
 Every check's result and whether any check was red.

 @example
 ```ts
 const outcome: QuickChecksRun = { results: [], failed: false };
 ```
 */
export type QuickChecksRun = {
  /**
   One result per check in the table, in table order.
   */
  readonly results: readonly QuickCheckResult[];
  /**
   Whether any check failed or could not start.
   */
  readonly failed: boolean;
};

//endregion What a check's result says
