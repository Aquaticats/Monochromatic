/**
 The release webhook's two guards against the build ids the publish makes.

 The hooks file (`server-files-for-sysupdate/aquati.cat-sysupdate-webhook.json`) refuses a release whose tag is not a
 build id, and the polkit rule (`server-files-for-sysupdate/50-aquati.cat-sysupdate-webhook.rules`) lets the receiver
 start `aquati.cat-sysupdate-release@<tag>.service` only for a build id. Both copy the shape the release job checks
 (`BUILD_PATTERN` in `package/monorepo-task/core-exec/src/site-publish-build-id.ts`), because the tag the webhook carries is the build id that job
 releases. A change to that shape on one side alone would make the origin refuse every release webhook, or let the
 receiver start a unit for a tag the release job never makes, so this suite reads the three files and asserts that they
 spell one pattern.

 The readers scan strings rather than use regular expressions, as `no-restricted-syntax/no-regex` asks.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path/posix';
import { fileURLToPath, } from 'node:url';

//region Where the three files live

/**
 The folder of the package this suite belongs to.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url,),);

/**
 The repository root, four folders above this suite.
 */
const REPOSITORY_FOLDER = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The module whose pattern the workflow's release job checks every build id it releases with.
 */
const BUILD_ID_MODULE_PATH = join(
  REPOSITORY_FOLDER,
  'package',
  'monorepo-task',
  'core-exec',
  'src',
  'site-publish-build-id.ts',
);

/**
 The hooks file of the release webhook's receiver.
 */
const HOOKS_PATH = join(
  PACKAGE_FOLDER,
  'server-files-for-sysupdate',
  'aquati.cat-sysupdate-webhook.json',
);

/**
 The polkit rule that lets the receiver start one unit per build.
 */
const POLKIT_PATH = join(
  PACKAGE_FOLDER,
  'server-files-for-sysupdate',
  '50-aquati.cat-sysupdate-webhook.rules',
);

//endregion Where the three files live

//region Readers

/**
 Read the text between a start marker and the next end marker after it.

 @param text - file contents to scan

 @param start - text just before the wanted part

 @param end - text just after the wanted part

 @param fileName - file the text came from, named when a marker is missing

 @returns the text between the two markers

 @throws Error naming the file and the missing marker when either is absent
 */
function between(
  {
    text,
    start,
    end,
    fileName,
  }: {
    readonly text: string;
    readonly start: string;
    readonly end: string;
    readonly fileName: string;
  },
): string {
  /**
   Where the start marker begins, or -1.
   */
  const startAt = text.indexOf(start,);
  if (startAt === (-1))
    throw new Error(`${fileName} holds no ${start}, so this suite cannot read its build id pattern`,);
  /**
   Where the wanted part begins.
   */
  const from = startAt + start.length;
  /**
   Where the end marker begins, or -1.
   */
  const endAt = text.indexOf(
    end,
    from,
  );
  if (endAt === (-1))
    throw new Error(`${fileName} holds no ${end} after ${start}, so this suite cannot read its build id pattern`,);
  return text.slice(
    from,
    endAt,
  );
}

//endregion Readers

await describe({
  name: 'the release webhook\'s build id guards',
  children: [
    it({
      name: 'spell the same pattern as the release job\'s BUILD_PATTERN, in the hooks file and in the polkit rule',
      fn: async () => {
        /**
         The three files, read at once.
         */
        const [buildIdModule, hooks, polkit,] = await Promise.all([
          readFile(
            BUILD_ID_MODULE_PATH,
            'utf8',
          ),
          readFile(
            HOOKS_PATH,
            'utf8',
          ),
          readFile(
            POLKIT_PATH,
            'utf8',
          ),
        ],);
        /**
         The pattern between the anchors of the release job's check.
         */
        const releasePattern = between({
          text: buildIdModule,
          start: 'const BUILD_PATTERN: RegExp = /^',
          end: '$/u;',
          fileName: BUILD_ID_MODULE_PATH,
        },);
        /**
         The pattern the hooks file matches the release's tag against.
         */
        const hooksPattern = between({
          text: hooks,
          start: '"regex": "^',
          end: '$"',
          fileName: HOOKS_PATH,
        },);
        /**
         The pattern the polkit rule matches the instance against.
         */
        const polkitPattern = between({
          text: polkit,
          start: 'var RELEASE_UNIT = /^aquati[.]cat-sysupdate-release@',
          end: '[.]service$/;',
          fileName: POLKIT_PATH,
        },);
        expect(releasePattern.length > 0,).toBe(true,);
        expect(hooksPattern,).toBe(releasePattern,);
        expect(polkitPattern,).toBe(releasePattern,);
      },
    },),
  ],
},);
