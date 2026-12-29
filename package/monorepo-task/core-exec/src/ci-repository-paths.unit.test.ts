/**
 The push plan reads commits even after a sparse checkout. Keep games out at each Git input
 and exercise a neighbouring category and a move out of games in the same listings.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  changedPathsOf,
  treePathsOf,
} from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';
import { packagesInputOf, } from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  listedPathsOf,
  pathsOfListing,
  type ProgramRun,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import { isReadByPantsList, } from '../dist/final/node/package-test-kinds-testing.mjs';

//region The paths a mixed commit and a game-only commit return

/** The same files under both names model a move across the category boundary. */
const FILES = ['BUILD', 'Cargo.toml', 'Cargo.lock', 'src/lib.rs', 'src/play.ts', 'README.md',] as const;
/** Every game, including its build inputs and local tests, stays out. */
const GAMES = FILES.map(function game(file,) {
  return `package/game/flight/${file}`;
},);
/** A similarly named category and a nested game folder in another package stay in. */
const CONTROLS = [
  ...FILES.map(function sibling(file,) {
    return `package/gamepad/input/${file}`;
  },),
  'package/demo/app/src/game/mod.rs',
  'package/games/demo/Cargo.toml',
  'BUILD',
];

//endregion The paths a mixed commit and a game-only commit return

await describe({
  name: 'games stay out of CI',
  children: [
    ...[CONTROLS, [],].map(function listing(kept,) {
      return it({
        name: kept.length === 0 ? 'a game alone selects nothing' : 'a mixed change retains every other path',
        fn: async () => {
          const text = [...GAMES, ...kept, '',].join('\0',);
          async function runner(): Promise<ProgramRun> {
            return { code: 0, stdout: text, stderr: '', };
          }
          expect(await changedPathsOf({ runner, from: 'base', to: 'head', },),).toStrictEqual(kept,);
          expect(await treePathsOf({ runner, commit: 'head', },),).toStrictEqual(kept,);
          expect(listedPathsOf({ text, },),).toStrictEqual(kept,);
          expect(pathsOfListing({ text, },),).toStrictEqual(kept,);
        },
      },);
    },),
    it({
      name: 'a game BUILD does not trigger a workspace check',
      fn: async () => {
        expect(isReadByPantsList('package/game/flight/BUILD',),).toBe(false,);
        expect(isReadByPantsList('package/gamepad/input/BUILD',),).toBe(true,);
      },
    },),
    it({
      name: 'an explicit game cannot turn a manual dispatch into a whole-tree run',
      fn: async () => {
        for (const text of ['package/game/flight', '//package/game/flight:test.container',]) {
          expect(() => packagesInputOf({ text, },),).toThrow('Run its Pants targets locally',);
        }
        const other = 'package/gamepad/input';
        expect(packagesInputOf({ text: other, },).packages,).toStrictEqual([other,],);
      },
    },),
  ],
},);
