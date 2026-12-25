/** Checks that the `test:unit` runner and the package test kinds check read one shared list. @module */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  EXCUSE_LIST,
  excuseListOf,
  SPEED_TEST_ENTRIES,
  speedTestEntryListOf,
} from '../dist/final/node/package-test-kinds-testing.mjs';

/**
 The unit-test discovery source the root `test:unit` target runs, which reads the list.
 */
const discoveryText = await readFile(
  new URL('root-unit-test-discovery.ts', import.meta.url,),
  'utf8',
);

/**
 The repository's list as the check reads it.
 */
const list = excuseListOf({
  text: await readFile(
    new URL(`../../../../${EXCUSE_LIST}`, import.meta.url,),
    'utf8',
  ),
},);

/**
 The repository's speed-test entries as the check reads them.
 */
const speedList = speedTestEntryListOf({
  text: await readFile(
    new URL(`../../../../${SPEED_TEST_ENTRIES}`, import.meta.url,),
    'utf8',
  ),
},);

await describe({
  name: 'shared unit-test exemptions',
  children: [
    it({
      name: 'the speed-test entry list is understood, and every entry names a package folder',
      fn: async (): Promise<void> => {
        expect(speedList.problems,).toEqual([],);
        expect(speedList.entries
          .length,).toBeGreaterThan(0,);
        for (const entry of speedList.entries) {
          expect(entry.folder
            .startsWith('package/',),).toBe(true,);
          expect(entry.reason.length,).toBeGreaterThan(0,);
          if (entry.kind === 'covered-by') {
            expect(entry.by
              .startsWith('package/',),).toBe(true,);
          }
        }
      },
    },),
    it({
      name: 'the test:unit discovery reads the single repository-root list, and every entry of it is understood',
      fn: async (): Promise<void> => {
        /** A runner that stopped reading the shared file would leave its exemptions unread and silent. */
        expect(discoveryText,).toContain('ownTestsExcuseOf',);
        expect(list.problems,).toEqual([],);
        expect(list.excuses
          .length,).toBeGreaterThan(0,);
        for (const excuse of list.excuses) {
          expect(excuse.folder
            .startsWith('package/',),).toBe(true,);
          /** The list belongs in the shared file alone, never copied into the runner source. */
          expect(discoveryText,).not.toContain(`'${excuse.folder}'`,);
          expect(discoveryText,).not.toContain(`"${excuse.folder}"`,);
        }
      },
    },),
    it({
      name: 'the placeholder auto-mode package declares test:unit and stands in the list',
      fn: async (): Promise<void> => {
        /** The placeholder exports nothing to test, so its target must reach the shared exemption. */
        const autoModeBuild = await readFile(
          new URL('../../../../package/pi-plugin/auto-mode/BUILD', import.meta.url,),
          'utf8',
        );
        expect(autoModeBuild,).toContain('    name="test.unit",\n',);
        expect(list.excuses
          .find((excuse,) => excuse.folder === 'package/pi-plugin/auto-mode')
          ?.why,).toContain('placeholder',);
      },
    },),
  ],
},);
