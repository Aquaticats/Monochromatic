/**
 Tests for scenario validation and step descriptions.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  DEFAULT_END_PAUSE_MS,
  DEFAULT_READING_PAUSE_MS,
  DEFAULT_TYPE_CHARACTER_INTERVAL_MS,
  DEFAULT_TYPE_ENTER_PAUSE_MS,
  describeScenarioStep,
  keyBytesOf,
  type Scenario,
  validateScenario,
} from '../dist/final/node/index.mjs';

/**
 A valid minimal scenario whose last step is waitForExit.

 @returns a fresh valid scenario
 */
function validScenario(): Scenario {
  return {
    name: 'demo',
    title: 'Demo recording',
    steps: [
      { kind: 'waitFor', text: 'READY', },
      { kind: 'type', text: 'exit', },
      { kind: 'waitForExit', code: 0, },
    ],
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: validateScenario.name,
      children: [
        it({
          name: 'returns a normalized copy with defaults left to the reader',
          fn: async () => {
            const scenario = validateScenario(validScenario(),);
            expect(scenario.name,).toBe('demo',);
            expect(scenario.title,).toBe('Demo recording',);
            expect(scenario.steps,).toHaveLength(3,);
            expect(scenario.columns,).toBeUndefined();
          },
        },),
        it({
          name: 'accepts optional size, labels, timeouts, keys and enter flags',
          fn: async () => {
            const scenario = validateScenario({
              name: 'full',
              title: 'Full scenario',
              columns: 100,
              rows: 30,
              steps: [
                {
                  kind: 'waitFor',
                  text: 'READY',
                  label: 'startup',
                  timeoutMs: 500,
                },
                { kind: 'type', text: 'true', enter: false, },
                { kind: 'key', key: 'Control-C', repeat: 2, },
                { kind: 'waitForExit', code: 3, timeoutMs: 100, },
              ],
            },);
            expect(scenario.columns,).toBe(100,);
            expect(scenario.rows,).toBe(30,);
            expect(scenario.steps[0],).toMatchObject({
              kind: 'waitFor',
              timeoutMs: 500,
              label: 'startup',
            },);
            expect(scenario.steps[1],).toMatchObject({ enter: false, },);
            expect(scenario.steps[2],).toMatchObject({
              kind: 'key',
              key: 'Control-C',
              repeat: 2,
            },);
            expect(scenario.steps[3],).toMatchObject({ code: 3, },);
          },
        },),
        it({
          name: 'refuses a scenario whose final step is not waitForExit',
          fn: async () => {
            let caught: unknown;
            try {
              validateScenario({
                name: 'bad',
                title: 'Bad',
                steps: [{ kind: 'waitFor', text: 'READY', },],
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('waitForExit',);
          },
        },),
        it({
          name: 'refuses an unknown step kind and a missing step array',
          fn: async () => {
            let kindError: unknown;
            try {
              validateScenario({
                name: 'bad',
                title: 'Bad',
                steps: [
                  { kind: 'sleep', },
                  { kind: 'waitForExit', },
                ],
              },);
            }
            catch (error) {
              kindError = error;
            }
            expect((kindError as Error).message,).toContain('unknown kind "sleep"',);
            let stepsError: unknown;
            try {
              validateScenario({ name: 'bad', title: 'Bad', },);
            }
            catch (error) {
              stepsError = error;
            }
            expect((stepsError as Error).message,).toContain('"steps" must be an array',);
          },
        },),
        it({
          name: 'refuses a malformed timeout, key and label',
          fn: async () => {
            const failures: string[] = [];
            const cases: unknown[] = [
              {
                name: 't',
                title: 'T',
                steps: [
                  { kind: 'waitFor', text: 'x', timeoutMs: 0, },
                  { kind: 'waitForExit', },
                ],
              },
              {
                name: 'k',
                title: 'K',
                steps: [
                  { kind: 'key', key: 'Hyper-F13', },
                  { kind: 'waitForExit', },
                ],
              },
              {
                name: 'l',
                title: 'L',
                steps: [
                  { kind: 'waitFor', text: 'x', label: 7, },
                  { kind: 'waitForExit', },
                ],
              },
            ];
            for (const value of cases) {
              try {
                validateScenario(value,);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(3,);
            expect(failures[0],).toContain('positive integer',);
            expect(failures[1],).toContain('"key" must be one of',);
            expect(failures[2],).toContain('"label" must be a string',);
          },
        },),
        it({
          name: 'accepts sample files from text and beside the scenario plus an outside write step',
          fn: async () => {
            const scenario = validateScenario({
              name: 'files',
              title: 'Sample files',
              sampleFiles: [
                { path: 'src/server.js', content: 'console.log(1);', },
                {
                  path: 'src/data/note.txt',
                  from: 'files/note.txt',
                  modifiedAt: '2026-01-01T00:00:00Z',
                },
              ],
              steps: [
                {
                  kind: 'writeFile',
                  path: 'src/server.js',
                  content: 'console.log(2);',
                  caption: 'edit src/server.js',
                },
                { kind: 'waitForExit', },
              ],
            },);
            expect(scenario.sampleFiles,).toEqual([
              { path: 'src/server.js', content: 'console.log(1);', },
              {
                path: 'src/data/note.txt',
                from: 'files/note.txt',
                modifiedAt: '2026-01-01T00:00:00Z',
              },
            ],);
            expect(scenario.steps[0],).toMatchObject({
              kind: 'writeFile',
              path: 'src/server.js',
              content: 'console.log(2);',
              caption: 'edit src/server.js',
            },);
          },
        },),
        it({
          name: 'refuses malformed sample file modification timestamps',
          fn: async () => {
            const failures: string[] = [];
            for (const modifiedAt of [7, 'not a date',]) {
              try {
                validateScenario({
                  name: 'timestamp',
                  title: 'Timestamp',
                  sampleFiles: [
                    { path: 'a.txt', content: 'x', modifiedAt, },
                  ],
                  steps: [{ kind: 'waitForExit', },],
                },);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(2,);
            expect(failures[0],).toContain('"modifiedAt" must be a string',);
            expect(failures[1],).toContain('"modifiedAt" must be an ISO 8601 date time',);
          },
        },),
        it({
          name: 'refuses a sample file path that leaves the invented home folder',
          fn: async () => {
            const failures: string[] = [];
            const unsafePaths = [
              '../outside.txt',
              '/etc/passwd',
              'src/../../outside.txt',
              '.',
            ];
            for (const path of unsafePaths) {
              try {
                validateScenario({
                  name: 'escape',
                  title: 'Escape',
                  sampleFiles: [{ path, content: 'x', },],
                  steps: [{ kind: 'waitForExit', },],
                },);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(unsafePaths.length,);
            for (const failure of failures) {
              expect(failure,).toContain('home folder',);
            }
            let stepFailure: unknown;
            try {
              validateScenario({
                name: 'escape step',
                title: 'Escape step',
                steps: [
                  {
                    kind: 'writeFile',
                    path: '../outside.txt',
                    content: 'x',
                  },
                  { kind: 'waitForExit', },
                ],
              },);
            }
            catch (error) {
              stepFailure = error;
            }
            expect((stepFailure as Error).message,).toContain('home folder',);
          },
        },),
        it({
          name: 'refuses malformed sample files and duplicate sample paths',
          fn: async () => {
            const failures: string[] = [];
            const cases: unknown[] = [
              {
                name: 'both',
                title: 'Both',
                sampleFiles: [
                  {
                    path: 'a.txt',
                    content: 'text',
                    from: 'file.txt',
                  },
                ],
                steps: [{ kind: 'waitForExit', },],
              },
              {
                name: 'neither',
                title: 'Neither',
                sampleFiles: [{ path: 'a.txt', },],
                steps: [{ kind: 'waitForExit', },],
              },
              {
                name: 'duplicate',
                title: 'Duplicate',
                sampleFiles: [
                  { path: 'a.txt', content: 'one', },
                  { path: './a.txt', content: 'two', },
                ],
                steps: [{ kind: 'waitForExit', },],
              },
              {
                name: 'not array',
                title: 'Not array',
                sampleFiles: 'a.txt',
                steps: [{ kind: 'waitForExit', },],
              },
            ];
            for (const value of cases) {
              try {
                validateScenario(value,);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(cases.length,);
            expect(failures[0],).toContain('exactly one',);
            expect(failures[1],).toContain('exactly one',);
            expect(failures[2],).toContain('duplicate',);
            expect(failures[3],).toContain('"sampleFiles" must be an array',);
          },
        },),
        it({
          name: 'accepts non-negative viewing pace fields at scenario and step level',
          fn: async () => {
            const scenario = validateScenario({
              name: 'pace',
              title: 'Pace',
              characterIntervalMs: 0,
              enterPauseMs: 0,
              readingPauseMs: 0,
              endPauseMs: 0,
              steps: [
                {
                  kind: 'waitFor',
                  text: 'READY',
                  readingPauseMs: 0,
                },
                {
                  kind: 'type',
                  text: 'exit',
                  characterIntervalMs: 0,
                  enterPauseMs: 0,
                },
                { kind: 'waitForExit', endPauseMs: 0, },
              ],
            },);
            expect(scenario.characterIntervalMs,).toBe(0,);
            expect(scenario.enterPauseMs,).toBe(0,);
            expect(scenario.readingPauseMs,).toBe(0,);
            expect(scenario.endPauseMs,).toBe(0,);
            expect(scenario.steps[0],).toMatchObject({ readingPauseMs: 0, },);
            expect(scenario.steps[1],).toMatchObject({
              characterIntervalMs: 0,
              enterPauseMs: 0,
            },);
            expect(scenario.steps[2],).toMatchObject({ endPauseMs: 0, },);
          },
        },),
        it({
          name: 'refuses a negative or fractional viewing pace field',
          fn: async () => {
            const failures: string[] = [];
            const cases: unknown[] = [
              {
                name: 'negative',
                title: 'Negative',
                characterIntervalMs: -1,
                steps: [{ kind: 'waitForExit', },],
              },
              {
                name: 'fraction',
                title: 'Fraction',
                steps: [
                  { kind: 'waitFor', text: 'x', readingPauseMs: 1.5, },
                  { kind: 'waitForExit', },
                ],
              },
              {
                name: 'step',
                title: 'Step',
                steps: [
                  { kind: 'type', text: 'x', enterPauseMs: -2, },
                  { kind: 'waitForExit', },
                ],
              },
              {
                name: 'exit',
                title: 'Exit',
                steps: [
                  { kind: 'waitForExit', endPauseMs: 0.5, },
                ],
              },
            ];
            for (const value of cases) {
              try {
                validateScenario(value,);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(4,);
            for (const failure of failures) {
              expect(failure,).toContain('non-negative integer',);
            }
          },
        },),
        it({
          name: 'accepts a shell choice and leaves it out when absent',
          fn: async () => {
            const bash = validateScenario({
              ...validScenario(),
              shell: 'bash',
            },);
            expect(bash.shell,).toBe('bash',);
            const fish = validateScenario({
              ...validScenario(),
              shell: 'fish',
            },);
            expect(fish.shell,).toBe('fish',);
            const zsh = validateScenario({
              ...validScenario(),
              shell: 'zsh',
            },);
            expect(zsh.shell,).toBe('zsh',);
            const pwsh = validateScenario({
              ...validScenario(),
              shell: 'pwsh',
            },);
            expect(pwsh.shell,).toBe('pwsh',);
            const absent = validateScenario(validScenario(),);
            expect(absent.shell,).toBeUndefined();
          },
        },),
        it({
          name: 'refuses an unknown or malformed shell choice',
          fn: async () => {
            const failures: string[] = [];
            const cases: unknown[] = ['nu', '', 7,];
            for (const shell of cases) {
              try {
                validateScenario({
                  ...validScenario(),
                  shell,
                },);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(cases.length,);
            expect(failures[0],).toContain('"shell" must be one of',);
            expect(failures[0],).toContain('bash',);
            expect(failures[0],).toContain('fish',);
            expect(failures[0],).toContain('zsh',);
            expect(failures[0],).toContain('pwsh',);
            expect(failures[1],).toContain('"shell" must be one of',);
            expect(failures[2],).toContain('"shell" must be a string',);
          },
        },),
        it({
          name: 'keeps named container rights and packages a scenario asks for',
          fn: async () => {
            const scenario = validateScenario({
              name: 'rights',
              title: 'Rights',
              container: {
                capabilities: ['NET_ADMIN',],
                sysctls: ['net.ipv4.conf.all.src_valid_mark=1',],
                packages: [
                  'wireguard-tools',
                  'sops',
                  'age',
                  'ripgrep',
                  'mesa',
                  'wayland',
                  'libxkbcommon',
                  'wayland-protocols',
                  'openbsd-netcat',
                  'rust-nightly',
                ],
                kernelModules: ['wireguard',],
                writableFolders: ['/usr/lib/modules',],
              },
              steps: [{ kind: 'waitForExit', },],
            },);
            expect(scenario.container,).toEqual({
              capabilities: ['NET_ADMIN',],
              sysctls: ['net.ipv4.conf.all.src_valid_mark=1',],
              packages: [
                'wireguard-tools',
                'sops',
                'age',
                'ripgrep',
                'mesa',
                'wayland',
                'libxkbcommon',
                'wayland-protocols',
                'openbsd-netcat',
                'rust-nightly',
              ],
              kernelModules: ['wireguard',],
              writableFolders: ['/usr/lib/modules',],
            },);
          },
        },),
        it({
          name: 'refuses unknown, malformed and repeated container requirements',
          fn: async () => {
            const failures: string[] = [];
            const cases: unknown[] = [
              { capabilities: ['SYS_ADMIN',], },
              { sysctls: ['net.ipv4.ip_forward=1',], },
              { packages: ['nftables',], },
              { kernelModules: ['tun',], },
              { capabilities: 'NET_ADMIN', },
              { packages: ['wireguard-tools', 'wireguard-tools',], },
              { capabilities: [7,], },
              { writableFolders: 'relative', },
              { writableFolders: [7,], },
              { writableFolders: ['relative',], },
              { writableFolders: ['/usr/lib/../run',], },
              { writableFolders: ['/home/recorder/sample',], },
              { writableFolders: ['/run', '/run',], },
            ];
            for (const container of cases) {
              try {
                validateScenario({
                  name: 'bad',
                  title: 'Bad',
                  container,
                  steps: [{ kind: 'waitForExit', },],
                },);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(cases.length,);
            expect(failures[0],).toContain('does not know "SYS_ADMIN"',);
            expect(failures[0],).toContain('NET_ADMIN',);
            expect(failures[1],).toContain('does not know "net.ipv4.ip_forward=1"',);
            expect(failures[2],).toContain('does not know "nftables"',);
            expect(failures[3],).toContain('does not know "tun"',);
            expect(failures[4],).toContain('must be an array',);
            expect(failures[5],).toContain('repeats "wireguard-tools"',);
            expect(failures[6],).toContain('entries must be strings',);
            expect(failures[7],).toContain('must be an array',);
            expect(failures[8],).toContain('entries must be strings',);
            expect(failures[9],).toContain('not a safe absolute path',);
            expect(failures[10],).toContain('not a safe absolute path',);
            expect(failures[11],).toContain('covers a recorder folder',);
            expect(failures[12],).toContain('repeats "/run"',);
          },
        },),
        it({
          name: 'keeps a requested service manager and its pre-recording commands',
          fn: async () => {
            const scenario = validateScenario({
              name: 'service',
              title: 'Service',
              container: {
                serviceManager: 'systemd',
                beforeRecording: [
                  {
                    program: '/usr/bin/tee',
                    arguments: ['/home/recorder/rules.jsonc',],
                    asRoot: true,
                  },
                  { program: '/recording/input/bin/secret', arguments: ['status',], },
                ],
              },
              steps: [{ kind: 'waitForExit', },],
            },);
            expect(scenario.container,).toEqual({
              serviceManager: 'systemd',
              beforeRecording: [
                {
                  program: '/usr/bin/tee',
                  arguments: ['/home/recorder/rules.jsonc',],
                  asRoot: true,
                },
                { program: '/recording/input/bin/secret', arguments: ['status',], },
              ],
            },);
          },
        },),
        it({
          name: 'refuses unknown service managers and malformed pre-recording commands',
          fn: async () => {
            const failures: string[] = [];
            const cases: unknown[] = [
              { serviceManager: 'runit', },
              { serviceManager: 7, },
              { beforeRecording: [{ program: '/usr/bin/true', arguments: [], },], },
              { serviceManager: 'systemd', beforeRecording: 'not-array', },
              {
                serviceManager: 'systemd',
                beforeRecording: [{ program: 'true', arguments: [], },],
              },
              {
                serviceManager: 'systemd',
                beforeRecording: [{ program: '/usr/bin/true', arguments: [7,], },],
              },
              {
                serviceManager: 'systemd',
                beforeRecording: [{ program: '/usr/bin/true', arguments: [], asRoot: 'yes', },],
              },
            ];
            for (const container of cases) {
              try {
                validateScenario({
                  name: 'bad',
                  title: 'Bad',
                  container,
                  steps: [{ kind: 'waitForExit', },],
                },);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(cases.length,);
            expect(failures[0],).toContain('does not know "runit"',);
            expect(failures[0],).toContain('systemd',);
            expect(failures[1],).toContain('does not know 7',);
            expect(failures[2],).toContain('needs "serviceManager": "systemd"',);
            expect(failures[3],).toContain('"beforeRecording" must be an array',);
            expect(failures[4],).toContain('"program" must be an absolute path',);
            expect(failures[5],).toContain('without zero bytes',);
            expect(failures[6],).toContain('"asRoot" must be a boolean',);
          },
        },),
        it({
          name: 'keeps declared unordered session lines and refuses malformed or repeated ones',
          fn: async () => {
            const scenario = validateScenario({
              name: 'ordered',
              title: 'Order',
              unorderedLines: [
                'logger file sink: fallback',
                'logger internal error: failed',
              ],
              steps: [{ kind: 'waitForExit', },],
            },);
            expect(scenario.unorderedLines,).toEqual([
              'logger file sink: fallback',
              'logger internal error: failed',
            ],);
            const failures: string[] = [];
            const cases: unknown[] = [
              'not-array',
              [7,],
              ['',],
              ['line one\nline two',],
              ['same line', 'same line',],
            ];
            for (const unorderedLines of cases) {
              try {
                validateScenario({
                  name: 'bad',
                  title: 'Bad',
                  unorderedLines,
                  steps: [{ kind: 'waitForExit', },],
                },);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(cases.length,);
            expect(failures[0],).toContain('must be an array',);
            expect(failures[1],).toContain('non-empty strings',);
            expect(failures[2],).toContain('non-empty strings',);
            expect(failures[3],).toContain('single lines without line breaks',);
            expect(failures[4],).toContain('repeats "same line"',);
          },
        },),
        it({
          name: 'keeps known-defect session lines and refuses malformed, repeated or overlapping declarations',
          fn: async () => {
            /**
             Scenario declaring one known-defect line with its issue and count.
             */
            const scenario = validateScenario({
              name: 'defect',
              title: 'Defect',
              knownDefectLines: [
                {
                  issue: 7_184,
                  text: 'logger internal error: failed',
                  maxOccurrences: 2,
                },
              ],
              steps: [{ kind: 'waitForExit', },],
            },);
            expect(scenario.knownDefectLines,).toEqual([
              {
                issue: 7_184,
                text: 'logger internal error: failed',
                maxOccurrences: 2,
              },
            ],);
            /**
             Failure messages from malformed known-defect declarations.
             */
            const failures: string[] = [];
            /**
             Malformed known-defect field values.
             */
            const cases: unknown[] = [
              'not-array',
              [7,],
              [{ text: 'line', maxOccurrences: 1, },],
              [{ issue: 0, text: 'line', maxOccurrences: 1, },],
              [{ issue: 7_184, text: '', maxOccurrences: 1, },],
              [{ issue: 7_184, text: 'one\ntwo', maxOccurrences: 1, },],
              [{ issue: 7_184, text: 'line', maxOccurrences: 0, },],
              [
                { issue: 7_184, text: 'line', maxOccurrences: 1, },
                { issue: 7_184, text: 'line', maxOccurrences: 1, },
              ],
            ];
            for (const knownDefectLines of cases) {
              try {
                validateScenario({
                  name: 'bad',
                  title: 'Bad',
                  knownDefectLines,
                  steps: [{ kind: 'waitForExit', },],
                },);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(cases.length,);
            expect(failures[0],).toContain('must be an array',);
            expect(failures[1],).toContain('must be an object',);
            expect(failures[2],).toContain('"issue" must be a positive integer',);
            expect(failures[3],).toContain('"issue" must be a positive integer',);
            expect(failures[4],).toContain('"text" must be a non-empty string',);
            expect(failures[5],).toContain('single line without line breaks',);
            expect(failures[6],).toContain('"maxOccurrences" must be a positive integer',);
            expect(failures[7],).toContain('repeats "line"',);
            /**
             Failure when one line is declared in both line fields.
             */
            let overlap = '';
            try {
              validateScenario({
                name: 'overlap',
                title: 'Overlap',
                unorderedLines: ['same line',],
                knownDefectLines: [
                  { issue: 7_184, text: 'same line', maxOccurrences: 1, },
                ],
                steps: [{ kind: 'waitForExit', },],
              },);
            }
            catch (error) {
              overlap = caughtValueText(error,);
            }
            expect(overlap,).toContain('declared in both',);
          },
        },),
        it({
          name: 'names the viewing pace defaults in milliseconds',
          fn: async () => {
            expect(DEFAULT_TYPE_CHARACTER_INTERVAL_MS,).toBeLessThan(
              DEFAULT_TYPE_ENTER_PAUSE_MS,
            );
            expect(DEFAULT_TYPE_ENTER_PAUSE_MS,).toBeLessThan(
              DEFAULT_READING_PAUSE_MS,
            );
            expect(DEFAULT_READING_PAUSE_MS,).toBeLessThan(
              DEFAULT_END_PAUSE_MS,
            );
          },
        },),
      ],
    },),
    describe({
      name: describeScenarioStep.name,
      children: [
        it({
          name: 'names the step number, kind, text and optional label',
          fn: async () => {
            expect(
              describeScenarioStep({
                step: {
                  kind: 'waitFor',
                  text: 'READY',
                  label: 'startup',
                },
                index: 1,
              }),
            ).toBe('step 2 (waitFor "READY": startup)',);
            expect(
              describeScenarioStep({
                step: {
                  kind: 'type',
                  text: 'exit',
                },
                index: 0,
              }),
            ).toBe('step 1 (type "exit")',);
            expect(
              describeScenarioStep({
                step: {
                  kind: 'key',
                  key: 'Control-C',
                },
                index: 2,
              }),
            ).toBe('step 3 (key Control-C)',);
            expect(
              describeScenarioStep({
                step: {
                  kind: 'waitForExit',
                  code: 0,
                },
                index: 3,
              }),
            ).toBe('step 4 (waitForExit code 0)',);
          },
        },),
      ],
    },),
    describe({
      name: keyBytesOf.name,
      children: [
        it({
          name: 'maps Enter and Control-C to their terminal byte sequences',
          fn: async () => {
            expect(keyBytesOf('Enter',),).toBe('\r',);
            expect(keyBytesOf('Control-C',),).toBe('\u0003',);
            expect(keyBytesOf('Control-D',),).toBe('\u0004',);
          },
        },),
      ],
    },),
  ],
},);
