/**
 Controls for the claim around the hook deadline: a handed-in writer that never
 returns stands for a stalled drive, and neither its write nor a removal that
 never returns may change the verdict, the limit, or whether the process ends.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import { fileURLToPath, } from 'node:url';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Absolute path of the runtime under test, imported by every child script.
 */
const RUNTIME_PATH = fileURLToPath(new URL('handler-runtime.ts', import.meta.url,),);

/**
 Directory whose `node_modules` resolves `@monochromatic-dev/logger-core` for
 the child script.
 */
const PACKAGE_ROOT = fileURLToPath(new URL('../..', import.meta.url,),);

/**
 Milliseconds the deadline controls give their hanging handler.
 */
const SHORT_DEADLINE_MS = 150;

/**
 Milliseconds the normal-verdict controls give their handler, above any real run.
 */
const LONG_DEADLINE_MS = 5_000;

/**
 Longest one child may run before the control kills it and fails.
 */
const CHILD_TIMEOUT_MS = 4_000;

/**
 What one child run answered.
 */
type ChildRun = Readonly<{
  exit: string;
  stdout: string;
  stderr: string;
  timedOut: boolean;
}>;

/**
 Builds a hook entry script from the lines that vary by control.

 @param options - the script's claim and handler functions

 @returns the entry source

 @example
 ```ts
 entryScript({ deadlineMs: 150, writeClaim: neverReturns, handler: neverResolves, deadlineAnswer: denies });
 ```
 */
function entryScript({
  deadlineMs,
  writeClaim,
  removeClaim,
  handler,
  deadlineAnswer,
  waitsOutsideItsProcesses,
}: Readonly<{
  deadlineMs: number;
  writeClaim: string;
  removeClaim?: string;
  handler: string;
  deadlineAnswer?: string;
  waitsOutsideItsProcesses?: boolean;
}>): string {
  /**
   The optional remover line, absent when the control uses the real remover.
   */
  const remover = removeClaim === undefined ? '' : `  removeClaim: ${removeClaim},\n`;
  /**
   The optional deadline answer line, absent for an entry that decides nothing.
   */
  const answer = deadlineAnswer === undefined ? '' : `  deadlineAnswer: ${deadlineAnswer},`;
  /**
   The optional line saying the entry waits outside its own processes, absent when the control leaves the default.
   */
  const waits = waitsOutsideItsProcesses === undefined
    ? ''
    : `  waitsOutsideItsProcesses: ${String(waitsOutsideItsProcesses,)},`;
  return [
    `import { runHookPlugin } from ${JSON.stringify(RUNTIME_PATH,)};`,
    'await runHookPlugin({',
    "  name: 'claim-probe',",
    `  deadlineMs: ${String(deadlineMs,)},`,
    `  writeClaim: ${writeClaim},`,
    remover.trimEnd(),
    answer,
    waits,
    '  parser: function parse(raw: string): unknown { return JSON.parse(raw); },',
    `  handler: ${handler},`,
    '  writer: function write(output: unknown): string { return JSON.stringify(output); },',
    '});',
  ]
    .filter(function isLine(line,): boolean {
      return line !== '';
    },)
    .join('\n',);
}

/**
 Writer that never returns, standing for a stalled drive.
 */
const NEVER_RETURNS_WRITER = 'function writeClaim(): Promise<never> { return new Promise(function neverResolves() {}); }';

/**
 Remover that never returns, standing for a stalled drive.
 */
const NEVER_RETURNS_REMOVER =
  "function removeClaim(): Promise<never> { setInterval(function holdsTheLoop() {}, 1_000); return new Promise(function neverResolves() {}); }";

/**
 Writer that answers at once that its claim was written.
 */
const CLAIMED_WRITER =
  "function writeClaim(): Promise<{ state: 'claimed'; path: string }> { return Promise.resolve({ state: 'claimed', path: '/state/claims/probe.json' }); }";

/**
 Writer that refuses to write, as an unwritable folder does.
 */
const REJECTING_WRITER = "function writeClaim(): Promise<never> { return Promise.reject(new Error('stalled drive')); }";

/**
 Marker the recording writer prints on standard error when the runtime asks it to place a claim.
 */
const CLAIM_WRITTEN_MARKER = 'claim-writer-called';

/**
 Writer that says on standard error that it was asked to place a claim, then answers that it did.
 */
const RECORDING_WRITER = `function writeClaim(): Promise<{ state: 'claimed'; path: string }> { process.stderr.write('${CLAIM_WRITTEN_MARKER}\\n'); return Promise.resolve({ state: 'claimed', path: '/state/claims/probe.json' }); }`;

/**
 Handler that answers a verdict at once.
 */
const VERDICT_HANDLER = "function handle(): { verdict: string } { return { verdict: 'decided' }; }";

/**
 Handler that never settles, so only the deadline can end the run.
 */
const HANGING_HANDLER = 'function handle(): Promise<never> { return new Promise(function neverResolves() {}); }';

/**
 Deadline answer a deciding entry returns.
 */
const DENYING_DEADLINE_ANSWER = "function deadlineAnswer(): { denied: boolean } { return { denied: true }; }";

/**
 Runs one entry in a child process with one hook event on its stdin.

 @param options - the entry script and the bound on its life

 @returns what the child answered when it ended, or that it timed out

 @example
 ```ts
 await runChild({ script, timeoutMs: 4_000, });
 ```
 */
async function runChild({
  script,
  timeoutMs = CHILD_TIMEOUT_MS,
}: Readonly<{
  script: string;
  timeoutMs?: number;
}>): Promise<ChildRun> {
  /**
   Streams and timeout flag the child fills while it runs.
   */
  const captured = {
    stdout: '',
    stderr: '',
    timedOut: false,
  };
  /**
   Child process running the entry, with a bound on its life.
   */
  const child = spawn(
    process.execPath,
    [
      '--input-type=module-typescript',
      '-e',
      script,
    ],
    {
      cwd: PACKAGE_ROOT,
      env: {
        ...process.env,
        MONOCHROMATIC_LOG_CONSOLE: 'off',
      },
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  child.stdout
    .on(
    'data',
    function collectStdout(chunk: Buffer,): void {
      captured.stdout += String(chunk,);
    },
    );
  child.stderr
    .on(
    'data',
    function collectStderr(chunk: Buffer,): void {
      captured.stderr += String(chunk,);
    },
    );
  /**
   Exit notification resolved when the child closes its streams.
   */
  const exited = Promise.withResolvers<string>();
  child.on(
    'close',
    function onClose(
      status,
      signal,
    ): void {
      exited.resolve((status === null) ? `signal:${String(signal,)}` : `code:${String(status,)}`,);
    },
  );
  /**
   Timer that kills a child which outlives its bound.
   */
  const watchdog = setTimeout(
    function stopHungChild(): void {
      captured.timedOut = true;
      child.kill('SIGKILL',);
    },
    timeoutMs,
  );
  child.stdin.end('{"probe":true}',);
  /**
   How the child ended when it closed.
   */
  const exit = await exited.promise;
  clearTimeout(watchdog,);
  return {
    exit,
    stdout: captured.stdout,
    stderr: captured.stderr,
    timedOut: captured.timedOut,
  };
}

/**
 Asserts a child answered its verdict and ended on its own before its bound.

 @param run - the child run to check

 @param expectedStdout - the exact JSON answer it must carry

 @throws Error when the child timed out, failed, or answered another text
 */
function expectAnswerBeforeTimeout(run: ChildRun, expectedStdout: string,): void {
  if (run.timedOut || (run.exit !== 'code:0') || (run.stdout !== expectedStdout)) {
    throw new Error(
      `expected exit 0 with ${expectedStdout}; timedOut=${String(run.timedOut,)} exit=${run.exit} `
        + `stdout=${JSON.stringify(run.stdout,)} stderr=${JSON.stringify(run.stderr,)}`,
    );
  }
}

await describe({
  name: 'hook runtime claim controls',
  children: [
    it({
      name: 'the deadline runs and answers while the claim writer never returns',
      fn: async () => {
        /**
         Child whose writer never returns and whose handler never settles.
         */
        const run = await runChild({
          script: entryScript({
            deadlineMs: SHORT_DEADLINE_MS,
            writeClaim: NEVER_RETURNS_WRITER,
            handler: HANGING_HANDLER,
            deadlineAnswer: DENYING_DEADLINE_ANSWER,
          },),
        },);
        expectAnswerBeforeTimeout(run, '{"denied":true}',);
      },
    },),
    it({
      name: 'a claim writer that never returns does not hold back the verdict or the process end',
      fn: async () => {
        /**
         Child whose writer never returns and whose handler decides at once.
         */
        const run = await runChild({
          script: entryScript({
            deadlineMs: LONG_DEADLINE_MS,
            writeClaim: NEVER_RETURNS_WRITER,
            handler: VERDICT_HANDLER,
            deadlineAnswer: DENYING_DEADLINE_ANSWER,
          },),
        },);
        expectAnswerBeforeTimeout(run, '{"verdict":"decided"}',);
      },
    },),
    it({
      name: 'a claim that cannot be written does not hold back the verdict',
      fn: async () => {
        /**
         Child whose writer rejects and whose handler decides at once.
         */
        const run = await runChild({
          script: entryScript({
            deadlineMs: LONG_DEADLINE_MS,
            writeClaim: REJECTING_WRITER,
            handler: VERDICT_HANDLER,
            deadlineAnswer: DENYING_DEADLINE_ANSWER,
          },),
        },);
        expectAnswerBeforeTimeout(run, '{"verdict":"decided"}',);
      },
    },),
    it({
      name: 'a remover that never returns still lets the normal answer out and the process end',
      fn: async () => {
        /**
         Child whose writer claims at once, whose remover never returns, and whose handler decides.
         */
        const run = await runChild({
          script: entryScript({
            deadlineMs: LONG_DEADLINE_MS,
            writeClaim: CLAIMED_WRITER,
            removeClaim: NEVER_RETURNS_REMOVER,
            handler: VERDICT_HANDLER,
            deadlineAnswer: DENYING_DEADLINE_ANSWER,
          },),
        },);
        expectAnswerBeforeTimeout(run, '{"verdict":"decided"}',);
      },
    },),
    it({
      name: 'a remover that never returns still lets the deadline answer out and the process end',
      fn: async () => {
        /**
         Child whose writer claims at once, whose remover never returns, and whose handler hangs.
         */
        const run = await runChild({
          script: entryScript({
            deadlineMs: SHORT_DEADLINE_MS,
            writeClaim: CLAIMED_WRITER,
            removeClaim: NEVER_RETURNS_REMOVER,
            handler: HANGING_HANDLER,
            deadlineAnswer: DENYING_DEADLINE_ANSWER,
          },),
        },);
        expectAnswerBeforeTimeout(run, '{"denied":true}',);
      },
    },),
    it({
      name: 'an entry that waits outside its own processes writes its claim though it decides nothing',
      fn: async () => {
        /**
         Child with no deadline answer that names its wait outside its own processes.
         */
        const run = await runChild({
          script: entryScript({
            deadlineMs: LONG_DEADLINE_MS,
            writeClaim: RECORDING_WRITER,
            handler: VERDICT_HANDLER,
            waitsOutsideItsProcesses: true,
          },),
        },);
        expectAnswerBeforeTimeout(run, '{"verdict":"decided"}',);
        expect(run.stderr,).toContain(CLAIM_WRITTEN_MARKER,);
      },
    },),
    it({
      name: 'an entry that neither decides nor waits outside its own processes writes no claim',
      fn: async () => {
        /**
         Child with no deadline answer and the default for waiting outside its own processes.
         */
        const run = await runChild({
          script: entryScript({
            deadlineMs: LONG_DEADLINE_MS,
            writeClaim: RECORDING_WRITER,
            handler: VERDICT_HANDLER,
          },),
        },);
        expectAnswerBeforeTimeout(run, '{"verdict":"decided"}',);
        expect(run.stderr,).not.toContain(CLAIM_WRITTEN_MARKER,);
      },
    },),
  ],
},);
