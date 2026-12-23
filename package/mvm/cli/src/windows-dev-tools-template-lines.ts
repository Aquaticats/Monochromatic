/**
 The one-line messages a Windows dev-tools create prints when it falls back to
 the plain template or takes a cached layer template.

 @module
 */

import type { DevToolsTemplateBakeStartOutcome, } from './dev-tools-template-bake-start.ts';

//region Lines

/**
 The one line a plain-template fallback logs when no lock file is found.

 @param root - folder the search started from

 @param plainTemplatePath - plain template the layer falls back to

 @returns the message

 @example
 ```ts
 windowsDevToolsPlainFallbackLine({ plainTemplatePath: '/images/template-windows.qcow2', root: '/tmp' });
 ```
 */
export function windowsDevToolsPlainFallbackLine({
  plainTemplatePath,
  root,
}: {
  readonly plainTemplatePath: string;
  readonly root: string;
},): string {
  return `no chromapm.lock.json was found at or above ${root}, so the plain Windows template ${plainTemplatePath} is used without the dev tools layer`;
}

/**
 The one line a create logs when no dev-tools layer template stands: the plain
 template it uses and the background bake it started beside it, or why no bake
 started.

 @param plainTemplatePath - plain template the create boots from

 @param start - what the unit start answered

 @param unitName - fixed unit name one bake of this image runs in

 @returns the message

 @example
 ```ts
 windowsDevToolsPlainWhileBakeLine({ plainTemplatePath: '/images/template-windows.qcow2', start: { started: true }, unitName: 'mvm-windows-dev-tools-bake-windows' });
 ```
 */
export function windowsDevToolsPlainWhileBakeLine({
  plainTemplatePath,
  start,
  unitName,
}: {
  readonly plainTemplatePath: string;
  readonly start: DevToolsTemplateBakeStartOutcome;
  readonly unitName: string;
},): string {
  if (start.started) {
    return `no Windows dev tools layer template stands, so the plain Windows template ${plainTemplatePath} is used; started a dev-tools layer bake in background unit ${unitName}.service`;
  }
  return `no Windows dev tools layer template stands, so the plain Windows template ${plainTemplatePath} is used; the dev-tools layer bake did not start because ${start.reason}`;
}

//endregion Lines
