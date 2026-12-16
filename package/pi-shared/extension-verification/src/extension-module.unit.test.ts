/**
 The module guard one fake per package restated, and the exports beside it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  isExtensionModule,
  missingRequiredExports,
} from '../dist/final/node/index.mjs';

/**
 A factory that registers nothing, standing in for a built extension's.
 */
function registersNothing(): void {}

await describe({
  name: isExtensionModule.name,
  children: [
    it({
      name: 'answers no for a namespace a failed import left null',
      fn: async function refusesNull(): Promise<void> {
        expect(isExtensionModule(null,),).toBe(false,);
      },
    },),

    it({
      name: 'answers no for a value that is not an object',
      fn: async function refusesAString(): Promise<void> {
        expect(isExtensionModule('extension',),).toBe(false,);
      },
    },),

    it({
      name: 'answers no for an object that exports no default',
      fn: async function refusesNoDefault(): Promise<void> {
        expect(isExtensionModule({ registerGoalLifecycle: registersNothing, },),).toBe(false,);
      },
    },),

    it({
      name: 'answers no for a default that is not a function',
      fn: async function refusesANonFunctionDefault(): Promise<void> {
        expect(isExtensionModule({ default: 'extension', },),).toBe(false,);
      },
    },),

    it({
      name: 'answers yes for an object whose default is a factory',
      fn: async function acceptsAFactory(): Promise<void> {
        expect(isExtensionModule({ default: registersNothing, },),).toBe(true,);
      },
    },),
  ],
},);

await describe({
  name: missingRequiredExports.name,
  children: [
    it({
      name: 'names every required export a namespace that was not imported at all lacks',
      fn: async function namesAllOfAbsentValue(): Promise<void> {
        expect(missingRequiredExports({
          value: undefined,
          requires: ['parseGoalCommand', 'registerGoalLifecycle',],
        },),).toEqual(['parseGoalCommand', 'registerGoalLifecycle',],);
      },
    },),

    it({
      name: 'names nothing when the module exports every required function',
      fn: async function namesNothingWhenPresent(): Promise<void> {
        expect(missingRequiredExports({
          value: {
            default: registersNothing,
            parseGoalCommand: registersNothing,
          },
          requires: ['parseGoalCommand',],
        },),).toEqual([],);
      },
    },),

    it({
      name: 'names a required export the module answers with a value that is not a function',
      fn: async function namesANonFunction(): Promise<void> {
        expect(missingRequiredExports({
          value: {
            default: registersNothing,
            parseGoalCommand: 'not a function',
          },
          requires: ['parseGoalCommand',],
        },),).toEqual(['parseGoalCommand',],);
      },
    },),
  ],
},);
