/**
 Tests for driving a scenario over a pseudo-terminal, using an in-memory
 pseudo-terminal double whose exit arrives on the microtask queue and an
 injected clock, so no test waits on real time.
 */

import {
  mkdtempDisposable,
  mkdir,
  readFile,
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
  DEFAULT_END_PAUSE_MS,
  DEFAULT_READING_PAUSE_MS,
  DEFAULT_TYPE_CHARACTER_INTERVAL_MS,
  DEFAULT_TYPE_ENTER_PAUSE_MS,
  driveScenario,
  type PtyDisposable,
  type PtyExit,
  type PtyLike,
  type Scenario,
} from '../dist/final/node/index.mjs';

/**
 In-memory pseudo-terminal double and controls for one test.
 */
type FakeTerminal = {
  readonly pty: PtyLike;
  readonly writes: string[];
  readonly emitData: (data: string) => void;
  readonly emitExit: (event: PtyExit) => void;
  readonly killed: string[];
  readonly onWrite?: (data: string, terminal: FakeTerminal) => void;
};

/**
 Injected clock that records requested delays without waiting.
 */
type FakeClock = {
  readonly sleeps: number[];
  readonly sleep: (ms: number) => Promise<void>;
};

/**
 Builds a clock double whose delays are recorded synchronously.

 @returns the recorded sleeps and the sleep function
 */
function createFakeClock(): FakeClock {
  const sleeps: number[] = [];
  return {
    sleeps,
    async sleep(ms,): Promise<void> {
      sleeps.push(ms,);
    },
  };
}

/**
 Builds an in-memory pseudo-terminal double.

 @param options - optional hook run on each write

 @returns the pseudo-terminal handle and its controls
 */
function createFakeTerminal({
  onWrite,
}: {
  readonly onWrite?: (data: string, terminal: FakeTerminal) => void;
} = {},): FakeTerminal {
  const dataListeners = new Set<(data: string) => void>();
  const exitListeners = new Set<(event: PtyExit) => void>();
  const writes: string[] = [];
  const killed: string[] = [];
  const terminal: FakeTerminal = {
    pty: {
      write(data,): void {
        writes.push(data,);
        terminal.onWrite?.(data, terminal,);
      },
      kill(signal,): void {
        killed.push(signal ?? '',);
      },
      resize: function resize(): void {
        // The driver does not resize during a scenario.
      },
      onData(listener,): PtyDisposable {
        dataListeners.add(listener,);
        return {
          dispose(): void {
            dataListeners.delete(listener,);
          },
        };
      },
      onExit(listener,): PtyDisposable {
        exitListeners.add(listener,);
        return {
          dispose(): void {
            exitListeners.delete(listener,);
          },
        };
      },
    },
    writes,
    killed,
    ...onWrite === undefined ? {} : { onWrite, },
    emitData(data,): void {
      for (const listener of dataListeners)
        listener(data,);
    },
    emitExit(event,): void {
      for (const listener of exitListeners)
        listener(event,);
    },
  };
  return terminal;
}

/**
 A scenario that waits for READY, types a line and exits cleanly.

 @returns the scenario
 */
function happyScenario(): Scenario {
  return {
    name: 'happy',
    title: 'Happy path',
    steps: [
      { kind: 'waitFor', text: 'READY', },
      { kind: 'type', text: 'echo hi', },
      { kind: 'waitForExit', code: 0, },
    ],
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: driveScenario.name,
      children: [
        it({
          name: 'waits for expected output before typing and returns the exit event',
          fn: async () => {
            const clock = createFakeClock();
            const fake = createFakeTerminal({
              onWrite(data, terminal,) {
                if (data === '\r') {
                  queueMicrotask(function exitAfterWrite(): void {
                    terminal.emitData('hi\r\n',);
                    terminal.emitExit({ exitCode: 0, },);
                  },);
                }
              },
            },);
            const running = driveScenario({
              scenario: happyScenario(),
              pty: fake.pty,
              sleep: clock.sleep,
            },);
            expect(fake.writes,).toEqual([],);
            fake.emitData('READY\r\n',);
            const exit = await running;
            expect(exit.exitCode,).toBe(0,);
            expect(fake.writes.join('',),).toBe('echo hi\r',);
          },
        },),
        it({
          name: 'answers a terminal cursor position query from the prompt cursor',
          fn: async () => {
            const clock = createFakeClock();
            const fake = createFakeTerminal({
              onWrite(data, terminal,) {
                if (data === '\r') {
                  queueMicrotask(function exitAfterWrite(): void {
                    terminal.emitExit({ exitCode: 0, },);
                  },);
                }
              },
            },);
            const running = driveScenario({
              scenario: {
                name: 'cursor query',
                title: 'Cursor query',
                columns: 80,
                rows: 24,
                steps: [
                  { kind: 'waitFor', text: 'READY', },
                  { kind: 'type', text: 'exit', },
                  { kind: 'waitForExit', },
                ],
              },
              pty: fake.pty,
              sleep: clock.sleep,
            },);
            fake.emitData('\u001B[?1h\u001B=READY\u001B[6n',);
            fake.emitData('\u001B[1;1H',);
            const exit = await running;
            expect(exit.exitCode,).toBe(0,);
            expect(fake.writes[0],).toBe('\u001B[1;6R',);
            expect(fake.writes.slice(1,).join('',),).toBe('exit\r',);
          },
        },),
        it({
          name: 'answers a cursor position query split across two output chunks',
          fn: async () => {
            const clock = createFakeClock();
            const fake = createFakeTerminal();
            const running = driveScenario({
              scenario: {
                name: 'split query',
                title: 'Split query',
                columns: 80,
                rows: 24,
                steps: [
                  { kind: 'waitForExit', },
                ],
              },
              pty: fake.pty,
              sleep: clock.sleep,
            },);
            fake.emitData('ab\u001B[',);
            expect(fake.writes,).toEqual([],);
            fake.emitData('6n',);
            expect(fake.writes,).toEqual(['\u001B[1;3R',],);
            fake.emitExit({ exitCode: 0, },);
            await running;
          },
        },),
        it({
          name: 'writes a sample file from outside the terminal and emits its caption',
          fn: async () => {
            await using home = await mkdtempDisposable(join(scratchRoot(), 'pty-driver-home-',),);
            await mkdir(join(home.path, 'src',), { recursive: true, },);
            await writeFile(join(home.path, 'src', 'note.txt',), 'before\n', 'utf8',);
            const clock = createFakeClock();
            const captions: string[] = [];
            const fake = createFakeTerminal();
            const running = driveScenario({
              scenario: {
                name: 'outside write',
                title: 'Outside write',
                steps: [
                  {
                    kind: 'writeFile',
                    path: 'src/note.txt',
                    content: 'after\n',
                    caption: 'edit src/note.txt',
                  },
                  { kind: 'waitForExit', },
                ],
              },
              pty: fake.pty,
              sleep: clock.sleep,
              homeDirectory: home.path,
              async writeCaption(text,) {
                captions.push(text,);
              },
            },);
            fake.emitExit({ exitCode: 0, },);
            await running;
            expect(await readFile(join(home.path, 'src', 'note.txt',), 'utf8',),).toBe('after\n',);
            expect(captions,).toEqual([
              '[outside the terminal] edit src/note.txt',
            ],);
          },
        },),
        it({
          name: 'types one character per write with the default viewing pace',
          fn: async () => {
            const clock = createFakeClock();
            const fake = createFakeTerminal({
              onWrite(data, terminal,) {
                if (data === '\r') {
                  queueMicrotask(function exitAfterWrite(): void {
                    terminal.emitExit({ exitCode: 0, },);
                  },);
                }
              },
            },);
            const running = driveScenario({
              scenario: {
                name: 'pace',
                title: 'Viewing pace',
                steps: [
                  { kind: 'waitFor', text: 'READY', },
                  { kind: 'type', text: 'hi', },
                  { kind: 'waitForExit', },
                ],
              },
              pty: fake.pty,
              sleep: clock.sleep,
            },);
            fake.emitData('READY',);
            await running;
            expect(fake.writes,).toEqual(['h', 'i', '\r',],);
            expect(clock.sleeps,).toEqual([
              DEFAULT_READING_PAUSE_MS,
              DEFAULT_END_PAUSE_MS,
              DEFAULT_TYPE_CHARACTER_INTERVAL_MS,
              DEFAULT_TYPE_ENTER_PAUSE_MS,
            ],);
          },
        },),
        it({
          name: 'lets a scenario and a step override the viewing pace',
          fn: async () => {
            const clock = createFakeClock();
            const scenarioCharacterIntervalMs = 11;
            const scenarioEnterPauseMs = 12;
            const scenarioReadingPauseMs = 13;
            const scenarioEndPauseMs = 14;
            const stepCharacterIntervalMs = 7;
            const stepEnterPauseMs = 9;
            const stepReadingPauseMs = 5;
            const stepEndPauseMs = 19;
            const fake = createFakeTerminal({
              onWrite(data, terminal,) {
                if (data === '\r') {
                  queueMicrotask(function exitAfterWrite(): void {
                    terminal.emitExit({ exitCode: 0, },);
                  },);
                }
              },
            },);
            const running = driveScenario({
              scenario: {
                name: 'override',
                title: 'Overrides',
                characterIntervalMs: scenarioCharacterIntervalMs,
                enterPauseMs: scenarioEnterPauseMs,
                readingPauseMs: scenarioReadingPauseMs,
                endPauseMs: scenarioEndPauseMs,
                steps: [
                  {
                    kind: 'waitFor',
                    text: 'READY',
                    readingPauseMs: stepReadingPauseMs,
                  },
                  {
                    kind: 'type',
                    text: 'hi',
                    characterIntervalMs: stepCharacterIntervalMs,
                    enterPauseMs: stepEnterPauseMs,
                  },
                  { kind: 'waitForExit', endPauseMs: stepEndPauseMs, },
                ],
              },
              pty: fake.pty,
              sleep: clock.sleep,
            },);
            fake.emitData('READY',);
            await running;
            expect(clock.sleeps,).toEqual([
              stepReadingPauseMs,
              stepEndPauseMs,
              stepCharacterIntervalMs,
              stepEnterPauseMs,
            ],);
          },
        },),
        it({
          name: 'uses scenario pace defaults when a step overrides nothing',
          fn: async () => {
            const clock = createFakeClock();
            const scenarioCharacterIntervalMs = 2;
            const scenarioEnterPauseMs = 3;
            const scenarioReadingPauseMs = 4;
            const scenarioEndPauseMs = 6;
            const fake = createFakeTerminal({
              onWrite(data, terminal,) {
                if (data === '\r') {
                  queueMicrotask(function exitAfterWrite(): void {
                    terminal.emitExit({ exitCode: 0, },);
                  },);
                }
              },
            },);
            const running = driveScenario({
              scenario: {
                name: 'scenario pace',
                title: 'Scenario pace',
                characterIntervalMs: scenarioCharacterIntervalMs,
                enterPauseMs: scenarioEnterPauseMs,
                readingPauseMs: scenarioReadingPauseMs,
                endPauseMs: scenarioEndPauseMs,
                steps: [
                  { kind: 'waitFor', text: 'READY', },
                  { kind: 'type', text: 'hi', },
                  { kind: 'waitForExit', },
                ],
              },
              pty: fake.pty,
              sleep: clock.sleep,
            },);
            fake.emitData('READY',);
            await running;
            expect(clock.sleeps,).toEqual([
              scenarioReadingPauseMs,
              scenarioEndPauseMs,
              scenarioCharacterIntervalMs,
              scenarioEnterPauseMs,
            ],);
          },
        },),
        it({
          name: 'does not type before the expected output arrives and sends key bytes',
          fn: async () => {
            const clock = createFakeClock();
            const fake = createFakeTerminal({
              onWrite(data, terminal,) {
                if (data === '\u0003') {
                  queueMicrotask(function exitOnInterrupt(): void {
                    terminal.emitExit({ exitCode: 130, },);
                  },);
                }
              },
            },);
            const scenario: Scenario = {
              name: 'keys',
              title: 'Key presses',
              steps: [
                { kind: 'waitFor', text: 'PROMPT', },
                { kind: 'type', text: 'sleep 5', enter: false, },
                { kind: 'key', key: 'Control-C', },
                { kind: 'waitForExit', code: 130, },
              ],
            };
            const running = driveScenario({
              scenario,
              pty: fake.pty,
              sleep: clock.sleep,
            },);
            expect(fake.writes,).toEqual([],);
            fake.emitData('PROMPT> ',);
            const exit = await running;
            expect(exit.exitCode,).toBe(130,);
            expect(fake.writes.join('',),).toBe('sleep 5\u0003',);
            expect(clock.sleeps,).not.toContain(DEFAULT_TYPE_ENTER_PAUSE_MS,);
          },
        },),
        it({
          name: 'times out on a prompt that never appears and names the step',
          fn: async () => {
            const clock = createFakeClock();
            const fake = createFakeTerminal();
            const scenario: Scenario = {
              name: 'missing',
              title: 'Missing prompt',
              steps: [
                {
                  kind: 'waitFor',
                  text: 'THIS-NEVER-APPEARS',
                  label: 'absent output',
                  timeoutMs: 10,
                },
                { kind: 'waitForExit', },
              ],
            };
            let caught: unknown;
            try {
              const running = driveScenario({
                scenario,
                pty: fake.pty,
                sleep: clock.sleep,
              },);
              fake.emitData('only other output',);
              await running;
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            const {message} = (caught as Error);
            expect(message,).toContain('scenario "missing"',);
            expect(message,).toContain('step 1 (waitFor "THIS-NEVER-APPEARS": absent output)',);
            expect(message,).toContain('timed out after 10 ms',);
            expect(fake.killed,).toEqual(['SIGKILL',],);
          },
        },),
        it({
          name: 'fails promptly when the program exits before expected output, naming the step',
          fn: async () => {
            const clock = createFakeClock();
            const fake = createFakeTerminal({
              onWrite(data, terminal,) {
                if (data === '\r') {
                  queueMicrotask(function exitEarly(): void {
                    terminal.emitExit({ exitCode: 7, },);
                  },);
                }
              },
            },);
            const scenario: Scenario = {
              name: 'early',
              title: 'Early exit',
              steps: [
                { kind: 'waitFor', text: 'PROMPT', },
                { kind: 'type', text: 'exit', },
                { kind: 'waitFor', text: 'AFTER-EXIT', },
                { kind: 'waitForExit', code: 0, },
              ],
            };
            const running = driveScenario({
              scenario,
              pty: fake.pty,
              sleep: clock.sleep,
            },);
            fake.emitData('PROMPT> ',);
            let caught: unknown;
            try {
              await running;
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            const {message} = (caught as Error);
            expect(message,).toContain('step 3 (waitFor "AFTER-EXIT")',);
            expect(message,).toContain('exited with code 7',);
            expect(message,).toContain('before the expected output appeared',);
            expect(fake.writes.join('',),).toBe('exit\r',);
          },
        },),
        it({
          name: 'reports an unexpected exit code, naming the waitForExit step',
          fn: async () => {
            const clock = createFakeClock();
            const fake = createFakeTerminal();
            const scenario: Scenario = {
              name: 'code',
              title: 'Exit code',
              steps: [
                { kind: 'waitForExit', code: 0, },
              ],
            };
            const running = driveScenario({
              scenario,
              pty: fake.pty,
              sleep: clock.sleep,
            },);
            fake.emitExit({ exitCode: 3, },);
            let caught: unknown;
            try {
              await running;
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('step 1 (waitForExit code 0)',);
            expect((caught as Error).message,).toContain('exited with code 3',);
            expect((caught as Error).message,).toContain('expected code 0',);
          },
        },),
        it({
          name: 'writes no keys when the program exits before the expected output',
          fn: async () => {
            const clock = createFakeClock();
            const fake = createFakeTerminal();
            const scenario: Scenario = {
              name: 'late',
              title: 'Late write',
              steps: [
                { kind: 'waitFor', text: 'READY', },
                { kind: 'type', text: 'echo hi', },
                { kind: 'waitForExit', },
              ],
            };
            const running = driveScenario({
              scenario,
              pty: fake.pty,
              sleep: clock.sleep,
            },);
            fake.emitExit({ exitCode: 0, },);
            let caught: unknown;
            try {
              await running;
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('exited with code 0',);
            expect((caught as Error).message,).toContain('before the expected output appeared',);
            expect(fake.writes,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
