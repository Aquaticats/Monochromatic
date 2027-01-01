/**
 The recordings a committed scenario file has: one for each shell it is
 recorded in.
 */

import {
  dirname,
  resolve,
} from 'node:path';

import { loadScenarioFile, } from './record.ts';
import type { RecordedShellName, } from './recorded-shell.ts';
import { README_SCENARIO_SUFFIX, } from './replay-discovery.ts';
import {
  castStemInShell,
  shellsOfScenario,
} from './scenario-in-shell.ts';

/**
 One recording of a scenario.
 */
export type ScenarioRecording = {
  readonly castPath: string;
  readonly shell: RecordedShellName;
};

/**
 Lists the recordings of a scenario.

 @param repositoryRoot - absolute repository root

 @param scenarioPath - repository-relative scenario path

 @returns repository-relative cast path and shell of each recording

 @throws ScenarioError when the scenario cannot be loaded

 @example
 ```ts
 const recordings = await recordingsOfScenario({ repositoryRoot, scenarioPath });
 ```
 */
export async function recordingsOfScenario({
  repositoryRoot,
  scenarioPath,
}: {
  readonly repositoryRoot: string;
  readonly scenarioPath: string;
},): Promise<readonly ScenarioRecording[]> {
  /**
   Scenario whose shells are listed.
   */
  const scenario = await loadScenarioFile(resolve(
    repositoryRoot,
    scenarioPath,
  ),);
  /**
   Scenario file name without its ending.
   */
  const stem = scenarioPath.slice(
    scenarioPath.lastIndexOf('/',) + 1,
    -README_SCENARIO_SUFFIX.length,
  );
  return shellsOfScenario(scenario,)
    .map(function recordingInShell(shell,): ScenarioRecording {
      return {
        castPath: `${dirname(scenarioPath,)}/${castStemInShell({
          stem,
          scenario,
          shell,
        },)}.cast`,
        shell,
      };
    },);
}
