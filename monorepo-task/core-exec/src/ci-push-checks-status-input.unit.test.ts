/**
 Holds the last job of the push checks to the file the Kotlin linter's outcome reaches it in.

 The leg that runs the linter writes the file, and the last job downloads it. Until 2026-12-25 the last job read another
 name than the one written, got nothing, and no test said so: the names in the workflow are read here as well.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  composeFromSlintOutcomeIn,
  linterKotlinOutcomeIn,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/** The workflow whose jobs hand the outcome over. */
const WORKFLOW = fileURLToPath(new URL('../../../../.github/workflows/push-checks.yml', import.meta.url,),);

await describe({
  name: linterKotlinOutcomeIn.name,
  children: [
    it({
      name: 'reads the outcome without the line break after it, and nothing where no file is',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'linter-kotlin-outcome-', },);
        const path = join(directory.path, 'linter-kotlin-outcome.txt',);
        expect(await linterKotlinOutcomeIn({ path, },),).toBe('',);
        await writeFile(path, 'success\n',);
        expect(await linterKotlinOutcomeIn({ path, },),).toBe('success',);
        expect(await linterKotlinOutcomeIn({ path: '', },),).toBe('',);
      },
    },),
    it({
      name: 'reads the compose-from-slint Kotlin tests outcome from the file the workflow names',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'compose-from-slint-outcome-', },);
        const path = join(directory.path, 'compose-from-slint-kotlin-tests-outcome.txt',);
        expect(await composeFromSlintOutcomeIn({ path, },),).toBe('',);
        await writeFile(path, 'success\n',);
        expect(await composeFromSlintOutcomeIn({ path, },),).toBe('success',);
        const text = await readFile(WORKFLOW, 'utf8',);
        const file = 'compose-from-slint-kotlin-tests-outcome.txt';
        const folder = 'compose-from-slint-kotlin-tests-outcome';
        expect(text,).toContain(`"$OUTCOME" > ${file}\n`,);
        expect(text,).toContain(`          name: ${folder}\n          path: ${file}\n`,);
        expect(text,).toContain(`          name: ${folder}\n          path: ${folder}\n`,);
        expect(text,).toContain(`          COMPOSE_FROM_SLINT_OUTCOME_FILE: ${folder}/${file}\n`,);
      },
    },),
    it({
      name: 'is given the file the leg writes, in the folder the download puts it',
      fn: async () => {
        const text = await readFile(WORKFLOW, 'utf8',);
        const file = 'linter-kotlin-outcome.txt';
        const folder = 'linter-kotlin-outcome';
        expect(text,).toContain(`"$OUTCOME" > ${file}\n`,);
        expect(text,).toContain(`          name: ${folder}\n          path: ${file}\n`,);
        expect(text,).toContain(`          name: ${folder}\n          path: ${folder}\n`,);
        expect(text,).toContain(`          LINTER_KOTLIN_OUTCOME_FILE: ${folder}/${file}\n`,);
      },
    },),
  ],
},);
