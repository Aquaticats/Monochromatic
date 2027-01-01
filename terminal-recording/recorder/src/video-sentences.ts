/**
 Checking a Windows desktop video scenario's sentences against its tool source.
 */

import {
  glob,
  readFile,
  stat,
} from 'node:fs/promises';
import {
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { ScenarioError, } from './errors.ts';
import type { RecordingReplayResult, } from './replay-result.ts';

/**
 Folder names left out of a tool's source text.
 */
const SKIPPED_PARTS = '.git coverage dist fixtures node_modules target test tests'.split(' ',);
/**
 Test file name markers.
 */
const TEST_MARKERS = '.test. .spec. _test. _tests. test_'.split(' ',);

/**
 Checks one video scenario's sentences against its source folder.

 @param repositoryRoot - absolute repository root

 @param scenarioPath - scenario path relative to the root or absolute

 @returns match, changed or unreplayable result

 @internal
 */
export async function checkVideoScenarioSentences({
  repositoryRoot,
  scenarioPath,
}: {
  readonly repositoryRoot: string;
  readonly scenarioPath: string;
},): Promise<RecordingReplayResult> {
  /**
   Absolute scenario file path.
   */
  const absolute = resolve(
    repositoryRoot,
    scenarioPath,
  );
  /**
   Video path the scenario drives.
   */
  const castPath = scenarioPath.replace(
    '.scenario.ts',
    '.mp4',
  );
  /**
   Package folder owning the scenario.
   */
  const packagePath = scenarioPath.includes('/asset/readme/',)
    ? scenarioPath.slice(
      0,
      scenarioPath.indexOf('/asset/readme/',),
    )
    : '.';
  try {
    /**
     Loaded scenario module namespace.
     */
    const loaded: unknown = await import(`file://${absolute}`,);
    if (((typeof loaded) !== 'object') || (loaded === null)
      || (!('default' in loaded))) {
      throw new ScenarioError(`${absolute}: scenario module has no default export`,);
    }
    /**
     Default export value of the scenario module.
     */
    const scenario: unknown = loaded.default;
    if (((typeof scenario) !== 'object')
      || (scenario === null)
      || (!('sentences' in scenario))
      || (!Array.isArray(scenario.sentences,))
      || (scenario.sentences
        .length
        === 0)
      || scenario.sentences
        .some(function notText(sentence,): boolean {
          return ((typeof sentence) !== 'string') || (sentence.length === 0);
        },)
      || (!('sourceFolder' in scenario))
      || ((typeof scenario.sourceFolder) !== 'string')
      || (scenario.sourceFolder === '')) {
      throw new ScenarioError(`${absolute}: scenario must list at least one sentence and a sourceFolder`,);
    }
    /**
     Source folder resolved from the scenario.
     */
    const folder = resolve(
      repositoryRoot,
      scenario.sourceFolder,
    );
    /**
     Source files under the tool folder.
     */
    const files = await Array.fromAsync(glob(
      '**/*',
      {
        cwd: folder,
        exclude: function excluded(name,): boolean {
          return name.split('/')
            .some(function segment(part,): boolean {
              return SKIPPED_PARTS.includes(part,);
            },)
            || TEST_MARKERS.some(function marker(part,): boolean {
              return name.includes(part,);
            },);
        },
      },
    ));
    /**
     Concatenated non-test tool source.
     */
    const sourceText = (await Promise.all(files.map(async function readSource(name,): Promise<string> {
      return (await stat(`${folder}/${name}`,)).isFile() ? String(await readFile(`${folder}/${name}`,),) : '';
    },))).join('',);
    /**
     Sentences missing from the source.
     */
    const missing = (scenario.sentences as readonly string[]).filter(function absent(sentence,): boolean {
      return !sourceText.includes(sentence,);
    },);
    return missing.length === 0
      ? {
        kind: 'match',
        packagePath,
        scenarioPath,
        castPath,
      }
      : {
        kind: 'changed',
        packagePath,
        scenarioPath,
        castPath,
        difference: {
          region: 'session',
          line: 1,
          left: missing.join('\n',),
          right: '',
        },
      };
  }
  catch (error) {
    return {
      kind: 'unreplayable',
      packagePath,
      scenarioPath,
      castPath,
      reason: caughtValueText(error,),
    };
  }
}
