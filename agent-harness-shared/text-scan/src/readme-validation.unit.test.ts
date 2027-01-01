/**
 Guards that the README validation block builds the package before it runs the
 unit tests, which import the built bundle.
 
 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Path of the package README holding the validation instructions.
 */
const README_PATH = join(
  import.meta.dirname,
  '..',
  'README.md',
);

/**
 Heading opening the validation instructions.
 */
const VALIDATION_HEADING = '## Validation';

await describe({
  name: 'README validation instructions',
  children: [
    it({
      name: 'build the package before running the unit tests that read its dist bundle',
      fn: async () => {
        /**
         Whole README text.
         */
        const readme = await readFile(README_PATH, 'utf8',);
        /**
         Offset where the validation section starts.
         */
        const validationStart = readme.indexOf(VALIDATION_HEADING,);
        expect(validationStart,).toBeGreaterThanOrEqual(0,);
        /**
         The validation section, which holds the package's Pants commands.
         */
        const validation = readme.slice(validationStart,);
        /**
         The validation section's Pants commands, in the order the README lists them.
         */
        const commands = validation.split('\n',)
          .filter(function isPantsCommand(line,): boolean {
            return line.startsWith('pants --no-pantsd export-codegen //package/agent-harness-shared/text-scan:',);
          },);
        /**
         Position of the command that builds the bundle.
         */
        const buildIndex = commands.findIndex(function isBuild(command,): boolean {
          return command.endsWith(':build',);
        },);
        /**
         Position of the command that runs the unit tests.
         */
        const testIndex = commands.findIndex(function isUnitTest(command,): boolean {
          return command.endsWith(':test.unit',);
        },);
        expect(buildIndex,).toBeGreaterThanOrEqual(0,);
        expect(testIndex,).toBeGreaterThanOrEqual(0,);
        expect(buildIndex,).toBeLessThan(testIndex,);
      },
    },),
  ],
},);
