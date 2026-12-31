/**
 Tests for recording one scenario in every shell.
 */

import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  applyMasks,
  castOfShownText,
  castStemInShell,
  driveScenario,
  FS_ID_MASK,
  parseCast,
  parseCliArguments,
  RECORDED_SHELL_NAMES,
  rowsFromTheFirstColumn,
  scenarioInShell,
  scenarioRows,
  shellNameOfExecutable,
  shellsOfScenario,
  validateScenario,
  withoutRunTimes,
  type PtyExit,
  type Scenario,
} from '../dist/final/node/index.mjs';

/**
 Scenario that names no shell and whose first command reads differently in fish.
 */
const EVERY_SHELL: Scenario = {
  name: 'status',
  title: 'Status',
  steps: [
    { kind: 'waitForPrompt', },
    { kind: 'type', text: 'echo $?', inShell: { fish: 'echo $status', }, },
    { kind: 'waitForPrompt', },
    { kind: 'type', text: 'exit', },
    { kind: 'waitForExit', },
  ],
};

/**
 Texts a scenario types.
 */
function typedTexts({ steps, }: Scenario,): readonly string[] {
  return steps.flatMap((step,) => step.kind === 'type' ? [step.text,] : []);
}

await describe({
  name: scenarioInShell.name,
  children: [
    it({
      name: 'types the text for the shell and the common text elsewhere',
      fn: async () => {
        expect(
          typedTexts(scenarioInShell({ scenario: EVERY_SHELL, shell: 'fish', },),),
        )
          .toStrictEqual(['echo $status', 'exit',],);
        expect(
          typedTexts(scenarioInShell({ scenario: EVERY_SHELL, shell: 'zsh', },),),
        )
          .toStrictEqual(['echo $?', 'exit',],);
      },
    },),
    it({
      name: 'waits for the text of the shell and keeps the rest of the step',
      fn: async () => {
        const continued: Scenario = {
          ...EVERY_SHELL,
          steps: [
            { kind: 'waitFor', text: '> ', inShell: { fish: '\n', }, readingPauseMs: 7, },
            { kind: 'waitForExit', },
          ],
        };
        expect(validateScenario(continued,),).toEqual(continued,);
        expect(scenarioInShell({ scenario: continued, shell: 'fish', },).steps[0],)
          .toStrictEqual({ kind: 'waitFor', text: '\n', readingPauseMs: 7, },);
        expect(scenarioInShell({ scenario: continued, shell: 'zsh', },).steps[0],)
          .toStrictEqual({ kind: 'waitFor', text: '> ', readingPauseMs: 7, },);
      },
    },),
    it({
      name: 'gives a scenario a shell of its own only when it names none',
      fn: async () => {
        const inBash: Scenario = { ...EVERY_SHELL, shell: 'bash', };
        expect(shellsOfScenario(EVERY_SHELL,),).toStrictEqual(RECORDED_SHELL_NAMES,);
        expect(shellsOfScenario(inBash,),).toStrictEqual(['bash',],);
        expect(castStemInShell({ stem: 'status', scenario: EVERY_SHELL, shell: 'zsh', },),).toBe('status-in-zsh',);
        expect(castStemInShell({ stem: 'status', scenario: inBash, shell: 'bash', },),).toBe('status',);
      },
    },),
    it({
      name: 'gives each awaited prompt a row, because it takes two',
      fn: async () => {
        expect(scenarioRows({ ...EVERY_SHELL, rows: 10, },),).toBe(
          10 + EVERY_SHELL.steps.filter(({ kind, },) => kind === 'waitForPrompt').length,
        );
      },
    },),
  ],
},);

await describe({
  name: validateScenario.name,
  children: [
    it({
      name: 'keeps prompt waits and texts for single shells',
      fn: async () => {
        expect(validateScenario(EVERY_SHELL,),).toEqual(EVERY_SHELL,);
      },
    },),
    it({
      name: 'refuses a text for an unknown shell and an empty text',
      fn: async () => {
        for (const inShell of [{ nu: 'ls', }, { fish: '', }, 'fish',]) {
          expect(() => validateScenario({
            ...EVERY_SHELL,
            steps: [{ kind: 'type', text: 'ls', inShell, }, { kind: 'waitForExit', },],
          },)).toThrow('inShell',);
        }
      },
    },),
  ],
},);

await describe({
  name: shellNameOfExecutable.name,
  children: [
    it({
      name: 'finds each shell by its executable and refuses another program',
      fn: async () => {
        expect(shellNameOfExecutable('/usr/bin/zsh',),).toBe('zsh',);
        expect(shellNameOfExecutable('/bin/bash',),).toBe('bash',);
        expect(() => shellNameOfExecutable('/bin/dash',)).toThrow('/bin/dash',);
      },
    },),
  ],
},);

await describe({
  name: driveScenario.name,
  children: [
    it({
      name: 'does not take the earlier prompt, drawn again before Enter, for the next one',
      fn: async () => {
        const dataListeners = new Set<(data: string) => void>();
        const exitListeners = new Set<(event: PtyExit) => void>();
        const writes: string[] = [];
        const prompt = '\u001B[1;37mz\u001B[0m \u001B[1;32m❯\u001B[0m ';
        const emit = (data: string,): void => {
          for (const listener of dataListeners)
            listener(data,);
        };
        const written: string[] = [];
        const running = driveScenario({
          scenario: scenarioInShell({ scenario: EVERY_SHELL, shell: 'zsh', },),
          sleep: async () => {
            // The viewing pace is not under test.
          },
          pty: {
            write(data,): void {
              writes.push(data,);
              // A late part arrives while the first command is typed, and the prompt is drawn again.
              if (writes.join('',) === 'e')
                emit(`\u001B[1A${prompt}`,);
              if (data === '\r') {
                written.push(writes.splice(0,).join('',),);
                if (written.length === 1)
                  setTimeout(() => emit(`0\r\n${prompt}`,), 5,);
                else
                  for (const listener of exitListeners)
                    listener({ exitCode: 0, },);
              }
            },
            kill(): void {
              // Nothing runs.
            },
            resize(): void {
              // The size does not change.
            },
            onData(listener,) {
              dataListeners.add(listener,);
              return {
                dispose(): void {
                  dataListeners.delete(listener,);
                },
              };
            },
            onExit(listener,) {
              exitListeners.add(listener,);
              return {
                dispose(): void {
                  exitListeners.delete(listener,);
                },
              };
            },
          },
        },);
        emit(prompt,);
        // Before the answer arrived, only the first command may have been entered.
        await Promise.resolve();
        await delay(2,);
        expect(written,).toStrictEqual(['echo $?\r',],);
        await running;
        expect(written,).toStrictEqual(['echo $?\r', 'exit\r',],);
      },
    },),
  ],
},);

await describe({
  name: castOfShownText.name,
  children: [
    it({
      name: 'keeps the header and the exit status and shows the text at once',
      fn: async () => {
        const castText = [
          '{"version":3,"term":{"cols":80,"rows":24}}',
          '[0.1, "o", "a"]',
          '[0.2, "o", "b"]',
          '[0.3, "x", "1"]',
          '',
        ].join('\n',);
        const shown = parseCast(castOfShownText({ castText, shownText: 'shown', },),);
        expect(shown.header,).toEqual(parseCast(castText,).header,);
        expect(shown.events.map(({ code, data, },) => `${code}:${data}`),).toStrictEqual(['o:shown', 'x:1',],);
      },
    },),
  ],
},);

await describe({
  name: withoutRunTimes.name,
  children: [
    it({
      name: 'reads a prompt row with and without a run time alike and keeps every other row',
      fn: async () => {
        const plain = '~/a on main  12:00:00';
        for (const row of ['~/a on main      12:00:00', '~/a on main 2s   12:00:00', '~/a on main 1h2m3s  12:00:00',])
          expect(withoutRunTimes(row,),).toBe(plain,);
        const others = ['took 2s', 'started at 12:00:00', 'a  12:00:00 b', '',].join('\n',);
        expect(withoutRunTimes(others,),).toBe(others,);
      },
    },),
  ],
},);

await describe({
  name: rowsFromTheFirstColumn.name,
  children: [
    it({
      name: 'moves back only a row that starts where the row before ended, also after a wrap',
      fn: async () => {
        const columns = 8;
        const wrapped = 'x'.repeat(columns + 3,);
        const shownText = ['ab', '  next', '    kept', wrapped, '   next', '', '  kept',].join('\n',);
        expect(rowsFromTheFirstColumn({ shownText, columns, },),).toBe(
          ['ab', 'next', '    kept', wrapped, 'next', '', '  kept',].join('\n',),
        );
      },
    },),
  ],
},);

await describe({
  name: FS_ID_MASK.name,
  children: [
    it({
      name: 'reads a short and a long value with their padding alike',
      fn: async () => {
        const [short, long,] = ['f-fsid_83       runtime', 'f-fsid_10000a00 runtime',]
          .map((text,) => applyMasks({ text, masks: [FS_ID_MASK,], },));
        expect(short,).toBe('f-fsid_<fs-id> runtime',);
        expect(long,).toBe(short,);
      },
    },),
  ],
},);

await describe({
  name: parseCliArguments.name,
  children: [
    it({
      name: 'reads the shell of record and remake and the packages to remake',
      fn: async () => {
        expect(parseCliArguments(['remake', 'package/a/cli', '--shell', 'fish', 'package/b/cli',],),).toEqual({
          command: 'remake',
          packagePaths: ['package/a/cli', 'package/b/cli',],
          shell: 'fish',
        },);
        expect(parseCliArguments([
          'record',
          'a.scenario.ts',
          '--cli',
          'cli',
          '--name',
          'a',
          '--out',
          'asset/readme/a.cast',
          '--shell',
          'pwsh',
        ],),).toMatchObject({ shell: 'pwsh', },);
      },
    },),
    it({
      name: 'refuses a remake without a package and an unknown shell',
      fn: async () => {
        expect(() => parseCliArguments(['remake',],)).toThrow('package folder',);
        expect(() => parseCliArguments(['remake', 'package/a/cli', '--shell', 'nu',],)).toThrow('--shell must be one of',);
      },
    },),
  ],
},);
