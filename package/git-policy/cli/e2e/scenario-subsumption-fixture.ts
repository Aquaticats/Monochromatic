/**
 Subsumption replay:
 a second agent edits the shared file right next to a first agent's edit while the first is still in flight,
 so its captured bytes already hold the first edit;
 when the first lands,
 the second replays with its captured bytes as they are
 (`doc/decision/cli-git-concurrent-commits.md` "Serial landing").

 Each agent is held at the preparation phase before the service receives its request:
 the first agent lands first when released,
 and then the second agent, whose captured bytes hold both edits,
 is released to replay onto the first landing.

 @module
 */

import {
  joinLines,
  splitLines,
} from './content-fixture.ts';
import {
  releasePreparedAttempt,
  startPreparedAttempt,
} from './prepared-commit-barrier-fixture.ts';
import { realGit, } from './repository-fixture.ts';
import { repositoryOptions, } from './scenario-helper-fixture.ts';
import type { ScenarioDefinition, } from './scenario-model-fixture.ts';
import {
  FIRST_AGENT_LABEL,
  FIRST_LINE,
  LINE_SUFFIX_MAX,
  PLACEMENTS,
  SECOND_AGENT_LABEL,
  SHARED_LINES,
  SHARED_PATH,
  adjacentEditContent,
} from './subsumption-adjacent-edits-fixture.ts';
import { adjacentExpectations, } from './subsumption-adjacent-edits-expectations-fixture.ts';
import {
  readWorktree,
  writeWorktree,
} from './worker-fixture.ts';

//region Scenario

/**
 Adjacent edits in one shared file.
 */
const sharedAdjacent: ScenarioDefinition = {
  name: 'shared-file-adjacent-edits',
  group: 'concurrency',
  summary: 'a second agent edits right next to a first agent\'s prepared edit; both land, the second with its captured bytes',
  repository(random,) {
    return repositoryOptions({ seedFiles: [{
      path: SHARED_PATH,
      bytes: joinLines(Array.from(
        { length: SHARED_LINES, },
        function line(
          _unused,
          index,
        ) {
          return `shared base line ${String(index,)} ${String(random.integer({
          min: 0,
          max: LINE_SUFFIX_MAX,
        },),)}`;
        },
      ),),
    },], },);
  },
  async run(context,) {
    /**
     First agent's line.
     */
    const at = context.random
      .integer(FIRST_LINE,);
    /**
     Second agent's placement.
     */
    const placement = PLACEMENTS[context.random
      .integer({
        min: 0,
        max: PLACEMENTS.length - 1,
      },)] ?? 'after';
    /**
     Base bytes before either agent edits.
     */
    const base = (await readWorktree({
      repository: context.repository,
      path: SHARED_PATH,
    },)).bytes ?? Buffer.from('\n',);
    /**
     Intended content of both agents.
     */
    const content = adjacentEditContent({
      baseLines: splitLines(base,),
      at,
      placement,
    },);
    await writeWorktree({
      ...context,
      path: SHARED_PATH,
      bytes: Buffer.from(content.first,),
    },);
    /**
     First agent, prepared against the base and held before the service.
     */
    const first = await startPreparedAttempt({
      context,
      label: FIRST_AGENT_LABEL,
      paths: [SHARED_PATH,],
    },);
    await writeWorktree({
      ...context,
      path: SHARED_PATH,
      bytes: Buffer.from(content.second,),
    },);
    /**
     Second agent, prepared with both edits and held behind the first.
     */
    const second = await startPreparedAttempt({
      context,
      label: SECOND_AGENT_LABEL,
      paths: [SHARED_PATH,],
    },);
    await releasePreparedAttempt(first.directory,);
    /**
     First agent, landed.
     */
    const firstRecord = await first.attempt
      .finished;
    await releasePreparedAttempt(second.directory,);
    /**
     Second agent, replayed onto the first landing with its captured bytes.
     */
    const secondRecord = await second.attempt
      .finished;
    /**
     `shared.txt` at the branch tip.
     */
    const tip = await realGit({
      repository: context.repository,
      args: [
        'cat-file',
        'blob',
        `HEAD:${SHARED_PATH}`,
      ],
    },);
    return adjacentExpectations({
      attempts: [
        firstRecord,
        secondRecord,
      ],
      arrivals: [
        {
          label: FIRST_AGENT_LABEL,
          arrival: first.arrival,
        },
        {
          label: SECOND_AGENT_LABEL,
          arrival: second.arrival,
        },
      ],
      tip,
      content,
      at,
      placement,
    },);
  },
};

/**
 Subsumption scenarios in report order.
 */
export const SUBSUMPTION_SCENARIOS: readonly ScenarioDefinition[] = [sharedAdjacent,];

//endregion Scenario
