/**
 The words of a Google Cloud transfer that failed in both ways: project
 masking and the final error text.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { resolveGcloudProject, } from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Resolves the project id a failure's words must mask, when the caller named
 none. It is asked only on a failure path, so a transfer that succeeds makes no
 extra call.

 @param project - project id the caller named, or empty text

 @returns project id to mask, or empty text when none could be read

 @example
 ```ts
 await maskingProject('');
 ```
 */
export async function maskingProject(project: string,): Promise<string> {
  if (project !== '')
    return project;
  try {
    return (await resolveGcloudProject()).id;
  }
  catch (error: unknown) {
    tagged({
      tag: maskingProject.name,
      l,
    },)
      .debug(`could not read the project to mask failure words: ${caughtValueText(error,)}`,);
    return '';
  }
}

/**
 Words of a pull that failed in both ways.

 @param guestPath - absolute path on the machine

 @param name - VM name without the mvm- prefix

 @param firstWhy - why the copy-and-scp way failed, masked

 @param secondWhy - why the base64-over-SSH way failed, masked

 @param stands - what stands at the path on the machine

 @returns the error message

 @example
 ```ts
 pullFailureWords({ firstWhy: 'a', guestPath: '/root/a', name: 'dev', secondWhy: 'b', stands: 'c' });
 ```
 */
export function pullFailureWords({
  firstWhy,
  guestPath,
  name,
  secondWhy,
  stands,
}: {
  readonly firstWhy: string;
  readonly guestPath: string;
  readonly name: string;
  readonly secondWhy: string;
  readonly stands: string;
},): string {
  return [
    `pulling ${guestPath} from ${name} failed in both ways.`,
    `Copied by root and fetched with scp: ${firstWhy}`,
    `Read by root over SSH (this way holds the whole file as one text and ends at about 400 MB): ${secondWhy}`,
    'What stands at that path on the machine:',
    stands,
    'Check that the command writes a file at this path (a relative --pull path starts at the checkout root), then run it again.',
  ].join('\n',);
}

/**
 Words of a push that failed in both ways.

 @param firstWhy - why the stage-and-install way failed, masked

 @param guestPath - absolute destination path on the machine

 @param hostPath - local source path

 @param name - VM name without the mvm- prefix

 @param secondWhy - why the base64-over-SSH way failed, masked

 @param stands - what stands at the path on the machine

 @returns the error message

 @example
 ```ts
 pushFailureWords({ firstWhy: 'a', guestPath: '/root/a', hostPath: '/tmp/a', name: 'dev', secondWhy: 'b', stands: 'c' });
 ```
 */
export function pushFailureWords({
  firstWhy,
  guestPath,
  hostPath,
  name,
  secondWhy,
  stands,
}: {
  readonly firstWhy: string;
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
  readonly secondWhy: string;
  readonly stands: string;
},): string {
  return [
    `pushing ${hostPath} into ${name} at ${guestPath} failed in both ways.`,
    `Copied through the login account and installed by root: ${firstWhy}`,
    `Written by root over SSH (this way holds the whole file as one text and ends at about 400 MB): ${secondWhy}`,
    'What stands at that path on the machine:',
    stands,
  ].join('\n',);
}
