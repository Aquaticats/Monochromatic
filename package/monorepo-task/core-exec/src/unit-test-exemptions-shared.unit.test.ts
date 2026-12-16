/** Checks that both `test:unit` runners read one shared exemption list. @module */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 The repository-root JSON file that holds every unit-test exemption with its reason.
 */
const EXEMPTION_LIST_NAME = 'unit_test_exempt_packages.json';

/**
 The root mise configuration whose `test:unit` template reads the exemption list.
 */
const miseText = await readFile(
  new URL('../../../../mise.toml', import.meta.url,),
  'utf8',
);

/**
 The root task-run configuration whose `test:unit` template reads the same exemption list.
 */
const taskText = await readFile(
  new URL('../../../../task.ts', import.meta.url,),
  'utf8',
);

/**
 The parsed repository exemption map.
 */
const exemptions = JSON.parse(
  await readFile(
    new URL(`../../../../${EXEMPTION_LIST_NAME}`, import.meta.url,),
    'utf8',
  ),
) as Record<string, string>;

await describe({
  name: 'shared unit-test exemptions',
  children: [
    it({
      name: 'both test:unit templates read the single repository-root exemption list',
      fn: async (): Promise<void> => {
        /** A runner that stopped reading the shared file would leave its exemptions unread and silent. */
        expect(miseText,).toContain(EXEMPTION_LIST_NAME,);
        expect(taskText,).toContain(EXEMPTION_LIST_NAME,);
        expect(Object.keys(exemptions,).length,).toBeGreaterThan(0,);
        for (const [packagePath, reason,] of Object.entries(exemptions,)) {
          expect(packagePath.startsWith('package/',),).toBe(true,);
          expect(reason,).not.toBe('',);
          /** The list belongs in the shared file alone, never copied into a template body. */
          expect(miseText,).not.toContain(`'${packagePath}'`,);
          expect(taskText,).not.toContain(`'${packagePath}'`,);
          expect(miseText,).not.toContain(`"${packagePath}"`,);
          expect(taskText,).not.toContain(`"${packagePath}"`,);
        }
      },
    },),
    it({
      name: 'the placeholder auto-mode package declares test:unit on both runners and stands in the list',
      fn: async (): Promise<void> => {
        /** The placeholder exports nothing to test, so its two tasks must reach the shared exemption. */
        const autoModeMise = await readFile(
          new URL('../../../../package/pi-plugin/auto-mode/mise.toml', import.meta.url,),
          'utf8',
        );
        const autoModeTask = await readFile(
          new URL('../../../../package/pi-plugin/auto-mode/task.ts', import.meta.url,),
          'utf8',
        );
        expect(autoModeMise,).toContain('[tasks."test:unit"]\nextends = "test:unit"',);
        expect(autoModeTask,).toContain('"test:unit"',);
        expect(autoModeTask,).toContain('"extends": "test:unit"',);
        expect(exemptions['package/pi-plugin/auto-mode'],).toContain('placeholder',);
      },
    },),
  ],
},);
