/**
 Whether a module a built file exports is a Pi extension.

 Every plugin's verification restated this test in its own spelling, nine
 packages with two different names, counted on 2026-12-01. One guard answers it
 for all of them.

 @module
 */

import type { ExtensionFactory, } from '@earendil-works/pi-coding-agent';

//region The shape

/**
 What a built Pi extension module must export to be loadable.

 @example
 ```ts
 const module: ExtensionModule = { default: (api) => { void api; } };
 ```
 */
export type ExtensionModule = {
  /**
   The factory Pi calls with its extension interface.
   */
  readonly default: ExtensionFactory;
};

/**
 The exports a plugin's own package promises beside the factory.

 A plugin whose package exports helpers its verification drives states them,
 and a plugin that exports only the factory states none.

 @example
 ```ts
 const requires: RequiredExports = ['registerAgentSettledNotification'];
 ```
 */
export type RequiredExports = readonly string[];

//endregion The shape

//region The guard

/**
 Detects a built extension module.

 @param value - namespace a dynamic import answered with

 @returns whether the module exports an extension factory

 @example
 ```ts
 if (!isExtensionModule(await import('../dist/final/node/index.mjs')))
   throw new Error('the built module exports no extension factory');
 ```
 */
export function isExtensionModule(value: unknown,): value is ExtensionModule {
  if ((value === null) || ((typeof value) !== 'object'))
    return false;
  return ('default' in value) && ((typeof value.default) === 'function');
}

/**
 Names the functions a plugin's package promises its verification, that a built
 module does not export.

 @param value - namespace a dynamic import answered with

 @param requires - named exports the built module must carry

 @returns the names the module does not export as functions, in the order asked
 for

 @example
 ```ts
 missingRequiredExports({ value: await import('../dist/final/node/index.mjs'), requires: ['parseGoalCommand'] });
 ```
 */
export function missingRequiredExports(
  {
    value,
    requires,
  }: {
    readonly value: unknown;
    readonly requires: RequiredExports;
  },
): readonly string[] {
  return requires.filter(function isMissing(name,) {
    /**
     What the built module exports under this name.
     */
    const exported: unknown = (value === null) || ((typeof value) !== 'object')
      ? undefined
      : Reflect.get(
        value,
        name,
      );
    return (typeof exported) !== 'function';
  },);
}

//endregion The guard
