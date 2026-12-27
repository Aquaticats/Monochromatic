/**
 The manager commands and questions a unit install asks without a reload: the question that does not load a unit, the wait bounded
 until the manager lets go, the clearing and stopping steps, the report a failed step writes, and the sentence about an older copy.

 No control asks this machine's service manager: a runner answers for it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  heldUnits,
  resetTheLastRun,
  runOrExplain,
  stopTheUnit,
  theManagerStillHoldsThese,
  waitForTheManagerToLetGo,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 One line the manager lists for a held unit, copied from the container probe of 2026-11-30: the unit name, the load, active and sub
 states, and the description.
 */
const HELD_PATH_LINE = 'pi-plugins-refresh.path loaded active waiting Start the rebuild of Pi\'s built plugin files when main moves';

/**
 The record of what a reload of this workstation's user manager did, which the removal sentence cites.
 */
const RELOAD_RECORD_PATH
  = 'doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md';

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: heldUnits.name,
      children: [
        it({
          name: 'asks list-units with both manager words and names the lines it answered',
          fn: async () => {
            /**
             The command the runner was asked for.
             */
            let asked = '';
            const held = await heldUnits({
              unitNames: [ 'a.timer', 'a.service', ],
              run: async function answerOne(request,) {
                asked = `${request.command} ${request.words.join(' ',)}`;
                return {
                  status: 0,
                  stdout: `\n  ${HELD_PATH_LINE}  \n`,
                  stderr: '',
                };
              },
            },);
            expect(asked,).toBe(
              'systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain a.timer a.service',
            );
            expect(held.lines,).toEqual([ HELD_PATH_LINE, ],);
            expect(held.answered.status,).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: waitForTheManagerToLetGo.name,
      children: [
        it({
          name: 'returns once the manager lists none of the units',
          fn: async () => {
            /**
             How many times the manager was asked.
             */
            let asked = 0;
            const held = await waitForTheManagerToLetGo({
              unitNames: [ 'a.timer', ],
              letGoMilliseconds: 1_000,
              lookAgainMilliseconds: 1,
              run: async function answerOne() {
                asked += 1;
                return asked === 1
                  ? { status: 0, stdout: `${HELD_PATH_LINE}\n`, stderr: '', }
                  : { status: 0, stdout: '', stderr: '', };
              },
            },);
            expect(held.lines,).toEqual([],);
            expect(asked,).toBe(2,);
          },
        },),
        it({
          name: 'returns the last lines when the bound ends with the unit still held',
          fn: async () => {
            const held = await waitForTheManagerToLetGo({
              unitNames: [ 'a.timer', ],
              letGoMilliseconds: 5,
              lookAgainMilliseconds: 1,
              run: async function answerOne() {
                return { status: 0, stdout: `${HELD_PATH_LINE}\n`, stderr: '', };
              },
            },);
            expect(held.lines,).toEqual([ HELD_PATH_LINE, ],);
          },
        },),
        it({
          name: 'returns a refused answer with its lines empty',
          fn: async () => {
            const held = await waitForTheManagerToLetGo({
              unitNames: [ 'a.timer', ],
              run: async function refuse() {
                return { status: 1, stdout: '', stderr: 'Failed to connect to bus', };
              },
            },);
            expect(held.answered.status,).toBe(1,);
            expect(held.lines,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: resetTheLastRun.name,
      children: [
        it({
          name: 'clears the service last run with the manager words',
          fn: async () => {
            /**
             The command the runner was asked for.
             */
            let asked = '';
            const answered = await resetTheLastRun({
              unitName: 'a.service',
              run: async function answerOne(request,) {
                asked = `${request.command} ${request.words.join(' ',)}`;
                return { status: 0, stdout: '', stderr: '', };
              },
            },);
            expect(asked,).toBe('systemctl --user --no-ask-password reset-failed a.service',);
            expect(answered.status,).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: stopTheUnit.name,
      children: [
        it({
          name: 'stops the unit named with the manager words',
          fn: async () => {
            /**
             The command the runner was asked for.
             */
            let asked = '';
            await stopTheUnit({
              unitName: 'a.timer',
              run: async function answerOne(request,) {
                asked = `${request.command} ${request.words.join(' ',)}`;
                return { status: 0, stdout: '', stderr: '', };
              },
            },);
            expect(asked,).toBe('systemctl --user --no-ask-password stop a.timer',);
          },
        },),
      ],
    },),
    describe({
      name: runOrExplain.name,
      children: [
        it({
          name: 'reports the state a failed command leaves and returns its answer',
          fn: async () => {
            /**
             The report lines the failed command wrote.
             */
            const lines: string[] = [];
            const answered = await runOrExplain({
              program: 'systemd-analyze',
              words: [ '--user', 'verify', '/u/a.service', ],
              step: 'the unit verification',
              state: 'the units are written in /u and no unit was started or stopped',
              report: function collect(line,) {
                lines.push(line,);
              },
              run: async function fail() {
                return { status: 1, stdout: '', stderr: 'bad unit', };
              },
            },);
            expect(answered.status,).toBe(1,);
            expect(lines,).toHaveLength(1,);
            expect(lines[0],).toContain('the unit verification failed',);
            expect(lines[0],).toContain('the units are written in /u',);
            expect(lines[0],).toContain('bad unit',);
          },
        },),
        it({
          name: 'reports nothing when the command succeeds',
          fn: async () => {
            /**
             The report lines the successful command wrote.
             */
            const lines: string[] = [];
            const answered = await runOrExplain({
              program: 'systemctl',
              words: [ '--user', 'enable', '--no-reload', '--now', 'a.timer', ],
              step: 'the enable of a.timer',
              state: 'the units are written',
              report: function collect(line,) {
                lines.push(line,);
              },
              run: async function succeed() {
                return { status: 0, stdout: '', stderr: '', };
              },
            },);
            expect(answered.status,).toBe(0,);
            expect(lines,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: theManagerStillHoldsThese.name,
      children: [
        it({
          name: 'names each held line, the two steps and the reload record',
          fn: async () => {
            const one = theManagerStillHoldsThese({ heldLines: [ HELD_PATH_LINE, ], },);
            expect(one,).toContain('the manager still holds one unit as it read it',);
            expect(one,).toContain(HELD_PATH_LINE,);
            expect(one,).toContain('systemctl --user daemon-reload',);
            expect(one,).toContain(RELOAD_RECORD_PATH,);
            const two = theManagerStillHoldsThese({ heldLines: [ HELD_PATH_LINE, 'a.service loaded active running', ], },);
            expect(two,).toContain('the manager still holds 2 units as it read them',);
          },
        },),
      ],
    },),
  ],
},);
