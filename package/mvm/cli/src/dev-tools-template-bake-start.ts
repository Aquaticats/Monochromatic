/**
 Starting one local libvirt dev-tools template bake in a transient user unit of
 its own, so it survives the create that started it and never holds that create
 up. One fixed unit name per system with `--collect` keeps one bake of that
 system at a time, and the bake stays in the background until the daily update
 or a later create uses the template it publishes.
 */

import { VM_PREFIX, } from './config.ts';
import {
  DEV_TOOLS_LOCK_ROOT_ENV,
  DEV_TOOLS_SYSTEM_ENV,
} from './dev-tools-image.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import {
  imageBakeUnitCouldNotStartLine,
  startImageBakeInItsOwnUnit,
} from './start-an-image-bake-in-its-own-unit.ts';

//region Constants

/**
 Name of the transient user unit one local dev-tools template bake runs in,
 without `.service`.
 */
export const DEV_TOOLS_TEMPLATE_BAKE_UNIT: string = `${VM_PREFIX}libvirt-dev-tools-template-bake`;

/**
 Name of the transient user unit one local dev-tools template bake of a system
 runs in, without `.service`. The Ubuntu name stays the one every earlier mvm
 started; another system adds its name so its bake never collides with it.

 @param system - system whose dev-tools template the unit bakes

 @returns the unit name without `.service`

 @example
 ```ts
 devToolsTemplateBakeUnitOf('cachyos'); // 'mvm-libvirt-dev-tools-template-bake-cachyos'
 ```
 */
export function devToolsTemplateBakeUnitOf(system: DevToolsSystem,): string {
  return (system === 'ubuntu')
    ? DEV_TOOLS_TEMPLATE_BAKE_UNIT
    : `${DEV_TOOLS_TEMPLATE_BAKE_UNIT}-${system}`;
}

/**
 Environment keys the create passes into the unit's process, because a user
 unit inherits the user manager's environment rather than this process's own.
 */
const PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'PATH',
  'XDG_CACHE_HOME',
  'XDG_RUNTIME_DIR',
  'DBUS_SESSION_BUS_ADDRESS',
  'MVM_VIRSH_COMMAND',
  'MVM_QEMU_IMG_COMMAND',
  'MVM_FAKE_VIRSH_DIR',
  'MVM_FAKE_VM_SESSION_ROOT',
];

/**
 What could not start, in the sentence a start failure logs.
 */
const SUBJECT = 'the dev-tools template bake';

/**
 What a create says when no image of this worktree's recipe stands and none is
 being made, with the command that bakes one by hand.
 */
const NO_BAKE_FOR_THIS_WORKTREE = 'no image is baked for this worktree\'s recipe; run `mvm --backend libvirt update --only-what-changed` by hand to bake one';

//endregion Constants

//region Lines

/**
 One line a create logs when no dev-tools template stands, naming the plain
 template it uses and whether the background bake started.

 @param failedBefore - whether an earlier bake of this recipe failed

 @param offMain - whether this worktree's lock differs from main's

 @param plainTemplatePath - plain template the create uses

 @param root - folder holding the caller's lock

 @param started - whether the background bake unit started

 @param system - system the background bake prepares; Ubuntu when omitted

 @returns one line with no newline

 @example
 ```ts
 devToolsPlainFallbackLine({ plainTemplatePath: '/images/template-ubuntu-2026-12-23T00-00-00.000Z.qcow2', root: '/work', started: true });
 ```
 */
export function devToolsPlainFallbackLine({
  failedBefore = false,
  offMain = false,
  plainTemplatePath,
  root,
  started,
  system = 'ubuntu',
}: {
  readonly failedBefore?: boolean;
  readonly offMain?: boolean;
  readonly plainTemplatePath: string;
  readonly root: string;
  readonly started: boolean;
  readonly system?: DevToolsSystem;
},): string {
  /**
   Unit name the background bake runs in.
   */
  const unitName = devToolsTemplateBakeUnitOf(system,);
  /**
   What the line says about the plain template.
   */
  const head = `no dev-tools template stands for ${root}, so this create uses the plain template ${plainTemplatePath}`;
  if (offMain)
    return `${head}; ${NO_BAKE_FOR_THIS_WORKTREE}`;
  if (failedBefore)
    return `${head}; an earlier bake of this recipe failed, so this create starts no new one`;
  return started
    ? `${head} and started a dev-tools template bake in the background unit ${unitName}.service`
    : `${head}; the dev-tools template bake could not start`;
}

/**
 One line a create logs when it boots a dev-tools template made from another
 recipe, saying how old it is and whether a new one is being made beside it.

 @param ageWords - how old the template is, when it is older than a day

 @param failedBefore - whether an earlier bake of this recipe failed

 @param offMain - whether this worktree's lock differs from main's

 @param root - folder holding the caller's lock

 @param started - whether the background bake unit started

 @param system - system the background bake prepares; Ubuntu when omitted

 @param templatePath - template the create boots

 @returns one line with no newline

 @example
 ```ts
 devToolsOtherRecipeLine({ root: '/work', started: true, templatePath: '/images/template-ubuntu-2026-12-23T00-00-00.000Z-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.qcow2' });
 ```
 */
export function devToolsOtherRecipeLine({
  ageWords,
  failedBefore = false,
  offMain = false,
  root,
  started,
  system = 'ubuntu',
  templatePath,
}: {
  readonly ageWords?: string;
  readonly failedBefore?: boolean;
  readonly offMain?: boolean;
  readonly root: string;
  readonly started: boolean;
  readonly system?: DevToolsSystem;
  readonly templatePath: string;
},): string {
  /**
   Unit name the background bake runs in.
   */
  const unitName = devToolsTemplateBakeUnitOf(system,);
  /**
   What the line says about the template.
   */
  const head = (ageWords === undefined)
    ? `the dev-tools template ${templatePath} was made from another recipe than ${root}/chromapm.lock.json`
    : `the dev-tools template ${templatePath} is ${ageWords} and was made from another recipe than ${root}/chromapm.lock.json`;
  if (offMain)
    return `${head}; ${NO_BAKE_FOR_THIS_WORKTREE}`;
  if (failedBefore)
    return `${head}, and an earlier bake of this recipe failed, so this create starts no new one`;
  return started
    ? `${head}, so a new dev-tools template is being made in the background unit ${unitName}.service`
    : `${head}; the dev-tools template bake could not start`;
}

/**
 One line a create logs when it boots a dev-tools template older than a day,
 saying how old it is and whether a fresh bake started beside it.

 @param ageWords - how old the template is, such as "1 day old"

 @param failedBefore - whether an earlier bake of this recipe failed

 @param offMain - whether this worktree's lock differs from main's

 @param started - whether the background bake unit started

 @param system - system the background bake prepares; Ubuntu when omitted

 @param templatePath - template the create boots

 @returns one line with no newline

 @example
 ```ts
 devToolsAgedTemplateLine({ ageWords: '1 day old', started: true, templatePath: '/images/template-ubuntu-2026-12-31T00-00-00.000Z-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.qcow2' });
 ```
 */
export function devToolsAgedTemplateLine({
  ageWords,
  failedBefore = false,
  offMain = false,
  started,
  system = 'ubuntu',
  templatePath,
}: {
  readonly ageWords: string;
  readonly failedBefore?: boolean;
  readonly offMain?: boolean;
  readonly started: boolean;
  readonly system?: DevToolsSystem;
  readonly templatePath: string;
},): string {
  /**
   Unit name the background bake runs in.
   */
  const unitName = devToolsTemplateBakeUnitOf(system,);
  /**
   What the line says about the template.
   */
  const head = `the dev-tools template ${templatePath} is ${ageWords}`;
  if (offMain)
    return `${head}; ${NO_BAKE_FOR_THIS_WORKTREE}`;
  if (failedBefore)
    return `${head}; an earlier bake of this recipe failed, so this create starts no new one`;
  return started
    ? `${head}, so a new dev-tools template is being made in the background unit ${unitName}.service`
    : `${head}; the dev-tools template bake could not start`;
}

//endregion Lines

//region Starting

/**
 Starts one dev-tools template bake as a transient user unit and answers at
 once, never waiting for the bake or for `systemd-run`.

 @param root - folder holding the caller's lock; the baked template is named for its recipe

 @param rl - logger the start reports failures through at debug level

 @param system - system whose dev-tools template the bake makes; Ubuntu when omitted

 @returns whether a unit start was spawned; false when `systemd-run` or the entry path is missing

 @example
 ```ts
 await startDevToolsTemplateBake({ rl, root: '/work/monochromatic' });
 await startDevToolsTemplateBake({ rl, root: '/work/monochromatic', system: 'cachyos' });
 ```
 */
export async function startDevToolsTemplateBake({
  rl,
  root,
  system = 'ubuntu',
}: {
  readonly rl: {
    readonly debug: (message: string,) => void;
  };
  readonly root: string;
  readonly system?: DevToolsSystem;
},): Promise<boolean> {
  /**
   Environment settings the unit receives.
   */
  const environment: Record<string, string> = {};
  for (const key of PASSED_ENVIRONMENT_KEYS) {
    /**
     Value this process holds for the key, when any.
     */
    const value = process.env[key];
    if ((value === undefined) || (value === ''))
      continue;
    environment[key] = value;
  }
  environment[DEV_TOOLS_LOCK_ROOT_ENV] = root;
  if (system !== 'ubuntu')
    environment[DEV_TOOLS_SYSTEM_ENV] = system;
  /**
   What starting the background bake answered.
   */
  const outcome = await startImageBakeInItsOwnUnit({
    entryArgs: [
      '--backend',
      'libvirt',
      'bake-dev-tools-template',
    ],
    environment,
    rl,
    subject: SUBJECT,
    unitName: devToolsTemplateBakeUnitOf(system,),
  },);
  if (!outcome.started) {
    rl.debug(imageBakeUnitCouldNotStartLine({
      refusal: outcome.refusal,
      subject: SUBJECT,
    },),);
    return false;
  }
  return true;
}

//endregion Starting
