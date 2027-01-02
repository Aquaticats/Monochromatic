/**
 Two `run-commit --keep-machine` calls' asks: what the ask holds, which writes
 of the same values count as the same, and the one line naming the first field
 that differs.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  keepMachineAskDifferenceOf,
  keepMachineAskOf,
} from '../../../dist/final/node/index.mjs';
import { it, } from '../../fixture.test-limits.ts';

//region Fixtures

/**
 What the command needs, with the reasons given for each kind and none for the
 rest.

 @param reasons - reasons per kind, defaulting to none

 @returns the needs a resolved call carries

 @example
 ```ts
 needsWith({ rust: ['cargo'] });
 ```
 */
function needsWith(reasons: {
  readonly android?: readonly string[];
  readonly androidNdk?: readonly string[];
  readonly desktop?: readonly string[];
  readonly java?: readonly string[];
  readonly npm?: readonly string[];
  readonly pinnedTools?: readonly string[];
  readonly qml?: readonly string[];
  readonly rust?: readonly string[];
  readonly windowsTarget?: readonly string[];
} = {},) {
  return {
    lockRoot: '/work',
    needsAndroidNdk: (reasons.androidNdk?.length ?? 0) > 0,
    needsAndroidSdk: (reasons.android?.length ?? 0) > 0,
    needsCCompiler: (reasons.rust?.length ?? 0) > 0,
    needsDesktop: (reasons.desktop?.length ?? 0) > 0,
    needsJava: (reasons.java?.length ?? 0) > 0,
    needsQmlRuntime: (reasons.qml?.length ?? 0) > 0,
    needsToolchain: true,
    needsWindowsTarget: (reasons.windowsTarget?.length ?? 0) > 0,
    needsWorkspace: (reasons.npm?.length ?? 0) > 0,
    reasons: {
      android: reasons.android ?? [],
      androidNdk: reasons.androidNdk ?? [],
      desktop: reasons.desktop ?? [],
      java: reasons.java ?? [],
      npm: reasons.npm ?? [],
      pinnedTools: reasons.pinnedTools ?? [],
      qml: reasons.qml ?? [],
      rust: reasons.rust ?? [],
      windowsTarget: reasons.windowsTarget ?? [],
    },
  };
}

/**
 The name of the task the kept machine serves.
 */
const KEPT_NAME = 'one-task';

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: keepMachineAskOf.name,
      children: [
        it({
          name: 'builds the default ask of a call that wrote no value',
          fn: async () => {
            expect(keepMachineAskOf({ needs: needsWith(), },),).toEqual({
              commandUser: 'root',
              image: 'ubuntu',
              memoryGiB: 8,
              needs: [],
              vcpus: 4,
            },);
          },
        },),
        it({
          name: 'builds the ask as ubuntu and two GiB per processor when the call asks for them',
          fn: async () => {
            expect(
              keepMachineAskOf({
                asNormalUser: true,
                image: 'windows',
                vcpus: 2,
                needs: needsWith({
                  android: ['gradlew'],
                  npm: ['node'],
                  pinnedTools: ['pants'],
                  rust: ['cargo'],
                },),
              },),
            ).toEqual({
              commandUser: 'ubuntu',
              image: 'windows',
              memoryGiB: 4,
              needs: ['android', 'npm', 'pinned-tools', 'rust'],
              vcpus: 2,
            },);
          },
        },),
        it({
          name: 'keeps the default four processors when only memory was written',
          fn: async () => {
            expect(
              keepMachineAskOf({
                memoryGiB: 8,
                needs: needsWith(),
              },).vcpus,
            ).toBe(4,);
          },
        },),
        it({
          name: 'sorts the need names and drops one named twice',
          fn: async () => {
            expect(
              keepMachineAskOf({
                needs: needsWith({
                  npm: ['node', 'npm', 'node'],
                  rust: ['cargo', 'cargo'],
                },),
              },).needs,
            ).toEqual(['npm', 'rust',],);
          },
        },),
      ],
    },),
    describe({
      name: keepMachineAskDifferenceOf.name,
      children: [
        it({
          name: 'answers that two asks are the same when every field matches',
          fn: async () => {
            /**
             An ask with all five fields set.
             */
            const ask = keepMachineAskOf({
              image: 'ubuntu',
              memoryGiB: 8,
              vcpus: 4,
              needs: needsWith({
                npm: ['node',],
                rust: ['cargo',],
              },),
            },);
            expect(
              keepMachineAskDifferenceOf({
                asked: keepMachineAskOf({
                  image: 'ubuntu',
                  memoryGiB: 8,
                  vcpus: 4,
                  needs: needsWith({
                    npm: ['node',],
                    rust: ['cargo',],
                  },),
                },),
                kept: ask,
                name: KEPT_NAME,
              },),
            ).toBe('the same',);
          },
        },),
        it({
          name: 'counts the default image and its name as the same',
          fn: async () => {
            expect(
              keepMachineAskDifferenceOf({
                asked: keepMachineAskOf({
                  image: 'ubuntu',
                  needs: needsWith(),
                },),
                kept: keepMachineAskOf({
                  needs: needsWith(),
                },),
                name: KEPT_NAME,
              },),
            ).toBe('the same',);
          },
        },),
        it({
          name: 'counts memory 8 and memory 8.0 as the same',
          fn: async () => {
            expect(
              keepMachineAskDifferenceOf({
                asked: keepMachineAskOf({
                  memoryGiB: JSON.parse('8.0',) as number,
                  needs: needsWith(),
                },),
                kept: keepMachineAskOf({
                  memoryGiB: 8,
                  needs: needsWith(),
                },),
                name: KEPT_NAME,
              },),
            ).toBe('the same',);
          },
        },),
        it({
          name: 'counts needs in another order or twice as the same',
          fn: async () => {
            expect(
              keepMachineAskDifferenceOf({
                asked: {
                  ...keepMachineAskOf({ needs: needsWith(), },),
                  needs: ['rust', 'npm', 'rust',],
                },
                kept: {
                  ...keepMachineAskOf({ needs: needsWith(), },),
                  needs: ['npm', 'rust',],
                },
                name: KEPT_NAME,
              },),
            ).toBe('the same',);
          },
        },),
        it({
          name: 'names the kept and asked processors when processors differ',
          fn: async () => {
            expect(
              keepMachineAskDifferenceOf({
                asked: keepMachineAskOf({
                  memoryGiB: 8,
                  vcpus: 2,
                  needs: needsWith(),
                },),
                kept: keepMachineAskOf({
                  memoryGiB: 8,
                  vcpus: 4,
                  needs: needsWith(),
                },),
                name: KEPT_NAME,
              },),
            ).toBe(
              `mvm: the machine kept for ${KEPT_NAME} has 4 processors and this call asks for 2, so this call rents a new one`,
            );
          },
        },),
        it({
          name: 'names the kept and asked memory when memory differs',
          fn: async () => {
            expect(
              keepMachineAskDifferenceOf({
                asked: keepMachineAskOf({
                  memoryGiB: 16,
                  vcpus: 4,
                  needs: needsWith(),
                },),
                kept: keepMachineAskOf({
                  memoryGiB: 8,
                  vcpus: 4,
                  needs: needsWith(),
                },),
                name: KEPT_NAME,
              },),
            ).toBe(
              `mvm: the machine kept for ${KEPT_NAME} has 8 GiB of memory and this call asks for 16 GiB, so this call rents a new one`,
            );
          },
        },),
        it({
          name: 'names the kept and asked image when images differ',
          fn: async () => {
            expect(
              keepMachineAskDifferenceOf({
                asked: keepMachineAskOf({
                  image: 'windows',
                  needs: needsWith(),
                },),
                kept: keepMachineAskOf({
                  needs: needsWith(),
                },),
                name: KEPT_NAME,
              },),
            ).toBe(
              `mvm: the machine kept for ${KEPT_NAME} has image ubuntu and this call asks for image windows, so this call rents a new one`,
            );
          },
        },),
        it({
          name: 'names the kept and asked account when the account differs',
          fn: async () => {
            expect(
              keepMachineAskDifferenceOf({
                asked: keepMachineAskOf({
                  asNormalUser: true,
                  needs: needsWith(),
                },),
                kept: keepMachineAskOf({
                  needs: needsWith(),
                },),
                name: KEPT_NAME,
              },),
            ).toBe(
              `mvm: the machine kept for ${KEPT_NAME} runs the command as root and this call asks for ubuntu, so this call rents a new one`,
            );
          },
        },),
        it({
          name: 'names the kept and asked needs when the needs differ',
          fn: async () => {
            expect(
              keepMachineAskDifferenceOf({
                asked: keepMachineAskOf({
                  needs: needsWith({
                    rust: ['cargo',],
                    npm: ['node',],
                  },),
                },),
                kept: keepMachineAskOf({
                  needs: needsWith({
                    rust: ['cargo',],
                  },),
                },),
                name: KEPT_NAME,
              },),
            ).toBe(
              `mvm: the machine kept for ${KEPT_NAME} has the needs rust and this call asks for npm, rust, so this call rents a new one`,
            );
          },
        },),
        it({
          name: 'says no needs when the kept machine carries none',
          fn: async () => {
            expect(
              keepMachineAskDifferenceOf({
                asked: keepMachineAskOf({
                  needs: needsWith({ rust: ['cargo',], },),
                },),
                kept: keepMachineAskOf({
                  needs: needsWith(),
                },),
                name: KEPT_NAME,
              },),
            ).toBe(
              `mvm: the machine kept for ${KEPT_NAME} has no needs and this call asks for rust, so this call rents a new one`,
            );
          },
        },),
        it({
          name: 'names only the first field that differs',
          fn: async () => {
            expect(
              keepMachineAskDifferenceOf({
                asked: keepMachineAskOf({
                  asNormalUser: true,
                  image: 'windows',
                  memoryGiB: 16,
                  vcpus: 2,
                  needs: needsWith(),
                },),
                kept: keepMachineAskOf({
                  memoryGiB: 8,
                  needs: needsWith(),
                },),
                name: KEPT_NAME,
              },),
            ).toBe(
              `mvm: the machine kept for ${KEPT_NAME} has 4 processors and this call asks for 2, so this call rents a new one`,
            );
          },
        },),
      ],
    },),
  ],
},);
