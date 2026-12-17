import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  UnjudgedAnalysisError,
  isCapturedSubprocessFailure,
  ToolKilledBySignalError,
  ToolNotStartedError,
} from '../dist/final/node/testing.mjs';

/** Status a wrapped command reports when it ran and failed. */
const failingExitCode = 2;
/** Signal name a wrapped command reports when a signal ended it. */
const endingSignal = 'SIGTERM';

await describe({
  name: '',
  children: [
    describe({
      name: isCapturedSubprocessFailure.name,
      children: [
        it({
          name: 'refuses a value that is not an object',
          fn: async () => {
            expect(isCapturedSubprocessFailure(null,),).toBe(false,);
            expect(isCapturedSubprocessFailure('Command failed',),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a plain error carrying neither a status nor a signal',
          fn: async () => {
            const plainError = new Error('boom',);
            expect(isCapturedSubprocessFailure(plainError,),).toBe(false,);
          },
        },),
        it({
          name: 'refuses the spawn-failure shape, whose exitCode key holds undefined',
          fn: async () => {
            expect(isCapturedSubprocessFailure({ exitCode: undefined, },),).toBe(false,);
            expect(isCapturedSubprocessFailure({ exitCode: undefined, stdout: '', stderr: '', },),)
              .toBe(false,);
          },
        },),
        it({
          name: 'accepts a command that ran and reported an exit status',
          fn: async () => {
            expect(isCapturedSubprocessFailure({ exitCode: failingExitCode, },),).toBe(true,);
          },
        },),
        it({
          name: 'accepts a command ended by a signal, which reports no exit status',
          fn: async () => {
            expect(isCapturedSubprocessFailure({ signalName: endingSignal, },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: ToolNotStartedError.name,
      children: [
        it({
          name: 'names the task, the tool, and what happened',
          fn: async () => {
            const error = new ToolNotStartedError({
              task: 'task-tsrs',
              tool: 'tsrs',
              detail: 'Command failed: tsrs --build',
            },);
            expect(error.name,).toBe(ToolNotStartedError.name,);
            expect(error.message,).toBe('[task-tsrs] failed to execute tsrs: Command failed: tsrs --build',);
          },
        },),
      ],
    },),
    describe({
      name: ToolKilledBySignalError.name,
      children: [
        it({
          name: 'names the task, the tool, and the signal that ended it',
          fn: async () => {
            const error = new ToolKilledBySignalError({
              task: 'task-oxlint',
              tool: 'oxlint',
              detail: endingSignal,
            },);
            expect(error.name,).toBe(ToolKilledBySignalError.name,);
            expect(error.message,).toBe(`[task-oxlint] oxlint terminated by signal: ${endingSignal}`,);
          },
        },),
      ],
    },),
    describe({
      name: UnjudgedAnalysisError.name,
      children: [
        it({
          name: 'names the crash and says the run cannot say the code is clean',
          fn: async () => {
            const crashHeader = 'panic: runtime error: invalid memory address or nil pointer dereference';
            const error = new UnjudgedAnalysisError({
              task: 'task-oxlint',
              tool: 'oxlint',
              crashHeader,
            },);
            expect(error.name,).toBe(UnjudgedAnalysisError.name,);
            expect(error.message,).toContain('[task-oxlint] oxlint',);
            expect(error.message,).toContain('findings are incomplete',);
            expect(error.message,).toContain(crashHeader,);
            expect(error.message,).toContain('cannot say the code is clean',);
          },
        },),
        it({
          name: 'names every file whose semantic evidence was lost and says the run is incomplete',
          fn: async () => {
            const lostFiles = ['/repo/a.ts', '/repo/b.ts'];
            const error = new UnjudgedAnalysisError({
              task: 'task-oxlint',
              tool: 'oxlint',
              unjudgedFiles: lostFiles,
            },);
            expect(error.message,).toContain('[task-oxlint] oxlint',);
            expect(error.message,).toContain('findings are incomplete',);
            for (const file of lostFiles) expect(error.message,).toContain(file,);
            expect(error.message,).toContain('a run whose analyzer skipped files cannot say the code is clean',);
          },
        },),
        it({
          name: 'names both the crash and the files it left unjudged in one failure',
          fn: async () => {
            const crashHeader = 'panic: runtime error: invalid memory address or nil pointer dereference';
            const error = new UnjudgedAnalysisError({
              task: 'task-oxlint',
              tool: 'oxlint',
              crashHeader,
              unjudgedFiles: ['/repo/a.ts'],
            },);
            expect(error.message,).toContain(crashHeader,);
            expect(error.message,).toContain('/repo/a.ts',);
            expect(error.message,).toContain('findings are incomplete',);
          },
        },),
      ],
    },),
  ],
},);
