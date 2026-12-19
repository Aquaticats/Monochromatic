/**
 Unit tests for the words a create, a run and a screenshot take: `--screen`
 on `create` and `run`, `--image` on `run`, and the `screenshot` command, read
 by the command-line parser; and the refusal of the ReactOS image and of a
 screen setting on a rented machine. No machine is started.

 @module
 */

import { parseSync, } from '@optique/core/parser';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  isScreenMode,
  parser,
  refuseOnARentedMachine,
  refuseReactosWithoutScreen,
} from '../dist/final/node/index.mjs';

/**
 What the parser read from some words, or `'refused'`.
 */
function parsed(words: readonly string[],): unknown {
  const result = parseSync(parser, words,);
  return result.success ? result.value : 'refused';
}

/**
 The message a refusal threw, or `'none'` when nothing was thrown.
 */
function refusal(run: () => void,): string {
  try {
    run();
    return 'none';
  }
  catch (error) {
    return String(error,);
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the command line',
      children: [
        it({
          name: 'reads --screen on a create and on a run',
          fn: async () => {
            expect(parsed(['create', '--screen', 'off', 'win-box',],),).toMatchObject({ cmd: 'create', name: 'win-box', screen: 'off', },);
            expect(parsed(['run', '--screen', 'on', '--', 'true',],),).toMatchObject({ cmd: 'run', screen: 'on', words: ['true',], },);
          },
        },),
        it({
          name: 'leaves the screen unset when a create names none, so the family decides',
          fn: async () => {
            expect(parsed(['create', 'dev-01',],),).not.toHaveProperty('screen',);
          },
        },),
        it({
          name: 'refuses a screen setting that is neither on nor off',
          fn: async () => {
            expect(parsed(['create', '--screen', 'maybe', 'dev-01',],),).toBe('refused',);
            expect([isScreenMode('on',), isScreenMode('off',), isScreenMode('maybe',), isScreenMode(1,),],).toEqual([true, true, false, false,],);
          },
        },),
        it({
          name: 'reads --image on a run',
          fn: async () => {
            expect(parsed(['run', '--image', 'reactos', '--', 'ver',],),).toMatchObject({ cmd: 'run', image: 'reactos', words: ['ver',], },);
          },
        },),
        it({
          name: 'reads screenshot with a machine and a file, and refuses it without the file',
          fn: async () => {
            expect(parsed(['screenshot', 'ros-box', 'ros-box.png',],),).toEqual({ cmd: 'screenshot', file: 'ros-box.png', name: 'ros-box', },);
            expect(parsed(['screenshot', 'ros-box',],),).toBe('refused',);
          },
        },),
      ],
    },),
    describe({
      name: refuseReactosWithoutScreen.name,
      children: [
        it({
          name: 'refuses a ReactOS guest without a screen, and nothing else',
          fn: async () => {
            expect(refusal(() => refuseReactosWithoutScreen({ osFamily: 'reactos', screen: 'off', },),),).toContain('a ReactOS guest needs its screen',);
            expect(refusal(() => refuseReactosWithoutScreen({ osFamily: 'reactos', screen: 'on', },),),).toBe('none',);
            expect(refusal(() => refuseReactosWithoutScreen({ osFamily: 'reactos', },),),).toBe('none',);
            expect(refusal(() => refuseReactosWithoutScreen({ osFamily: 'linux', screen: 'off', },),),).toBe('none',);
            expect(refusal(() => refuseReactosWithoutScreen({ osFamily: 'windows', screen: 'off', },),),).toBe('none',);
          },
        },),
      ],
    },),
    describe({
      name: refuseOnARentedMachine.name,
      children: [
        ...(['beam', 'hetzner', 'ovh',] as const).map(function refusesReactos(kind,) {
          return it({
            name: `refuses the ReactOS image on ${kind}, naming the backend that makes it`,
            fn: async () => {
              expect(refusal(() => refuseOnARentedMachine({ image: 'reactos', kind, },),),).toContain('use --backend libvirt',);
            },
          },);
        },),
        it({
          name: 'refuses a screen on a rented machine, and lets --screen off through, since it has none',
          fn: async () => {
            expect(refusal(() => refuseOnARentedMachine({ kind: 'ovh', screen: 'on', },),),).toContain('drop --screen on',);
            expect(refusal(() => refuseOnARentedMachine({ kind: 'hetzner', screen: 'off', },),),).toBe('none',);
          },
        },),
        it({
          name: 'lets a fixed image through with no screen setting',
          fn: async () => {
            expect(refusal(() => refuseOnARentedMachine({ image: 'ubuntu', kind: 'ovh', },),),).toBe('none',);
            expect(refusal(() => refuseOnARentedMachine({ kind: 'hetzner', },),),).toBe('none',);
          },
        },),
      ],
    },),
  ],
},);
