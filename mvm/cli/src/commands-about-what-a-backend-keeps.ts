/**
 The commands about things a backend keeps between machines: removing a kept template, network or image, and baking an
 image. Each names one method that only some backends have, so each says plainly when the chosen backend has none.

 @module
 */

import type { ReadonlyDeep, } from 'type-fest';

import type {
  Backend,
  BackendKind,
} from './backend/types.ts';
import type { MvmArgs, } from './index-parsers.ts';

/**
 The parsed words of these commands.
 */
export type ArgsAboutWhatABackendKeeps = Extract<
  MvmArgs,
  {
    readonly cmd:
      | 'removeTemplate'
        | 'removeNetwork'
        | 'removeImage'
        | 'bakeStoredImage'
        | 'bakeDevToolsTemplate'
        | 'bakeDevToolsImage';
  }
  >;

/**
 The names of these commands, which the type of their words lists as well.
 */
const COMMANDS_ABOUT_WHAT_A_BACKEND_KEEPS: ReadonlySet<string> = new Set<ArgsAboutWhatABackendKeeps['cmd']>([
  'removeTemplate',
  'removeNetwork',
  'removeImage',
  'bakeStoredImage',
  'bakeDevToolsTemplate',
  'bakeDevToolsImage',
],);

/**
 Says whether parsed words belong to one of these commands.

 @param args - parsed command line

 @returns true when {@link runACommandAboutWhatABackendKeeps} takes them

 @example
 ```ts
 isCommandAboutWhatABackendKeeps({ cmd: 'removeImage', name: 'mvm-dt-1' },); // true
 ```
 */
export function isCommandAboutWhatABackendKeeps(args: ReadonlyDeep<MvmArgs>,): args is ArgsAboutWhatABackendKeeps {
  return COMMANDS_ABOUT_WHAT_A_BACKEND_KEEPS.has(args.cmd,);
}

/**
 Runs one of these commands.

 @param args - parsed words of the command

 @param backend - backend the caller named

 @param kind - name of that backend, for the sentence a missing method gets

 @throws Error when the backend keeps no such thing, or when removing or baking it fails

 @example
 ```ts
 await runACommandAboutWhatABackendKeeps({ args: { cmd: 'removeImage', name: 'mvm-dt-1' }, backend, kind: 'beam' },);
 ```
 */
export async function runACommandAboutWhatABackendKeeps({
  args,
  backend,
  kind,
}: {
  readonly args: ArgsAboutWhatABackendKeeps;
  readonly backend: Backend;
  readonly kind: BackendKind;
},): Promise<void> {
  if (args.cmd === 'removeTemplate') {
    if (backend.removeTemplate === undefined) {
      throw new Error(
        `the ${kind} backend keeps no run-commit template of its own, so there is nothing to remove; a kept template lives on gcloud, libvirt or beam, which each leftovers line names`,
      );
    }
    await backend.removeTemplate({ name: args.name, },);
  }
  else if (args.cmd === 'removeNetwork') {
    if (backend.removeNetwork === undefined) {
      throw new Error(
        `the ${kind} backend keeps no Cloud Router and Cloud NAT pair of its own, so there is nothing to remove; a kept pair lives on gcloud, which each leftovers line names`,
      );
    }
    await backend.removeNetwork({ name: args.name, },);
  }
  else if (args.cmd === 'removeImage') {
    if (backend.removeImage === undefined) {
      throw new Error(
        `the ${kind} backend stores no image of its own, so there is nothing to remove; a stored dev-tools image lives on a cloud backend whose leftovers line names it`,
      );
    }
    await backend.removeImage({ name: args.name, },);
  }
  else if (args.cmd === 'bakeStoredImage') {
    if (backend.bakeStoredImage === undefined) {
      throw new Error(`the ${kind} backend stores no dev-tools image of its own, so there is nothing to bake`,);
    }
    await backend.bakeStoredImage();
  }
  else if (args.cmd === 'bakeDevToolsTemplate') {
    if (backend.bakeDevToolsTemplate === undefined) {
      throw new Error(`the ${kind} backend bakes no local dev-tools template, so there is nothing to bake`,);
    }
    await backend.bakeDevToolsTemplate();
  }
  else if (args.cmd === 'bakeDevToolsImage') {
    if (backend.bakeDevToolsImage === undefined) {
      throw new Error(`the ${kind} backend builds no local Podman dev-tools image, so there is nothing to bake`,);
    }
    await backend.bakeDevToolsImage({ system: args.system, },);
  }
}
