/**
 Real Pi sessions against stand-in writer members, with the built package installed from a `packages`
 list: the shape the owner's `~/.pi/agent/settings.json` gives it.
 @module
 */

import assert from 'node:assert/strict';
import { mkdtemp, } from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  assistantMessages,
  installPackageList,
  recordTypes,
  runPiSession,
  WRITER_POOL_MODEL,
} from './verify-pi-command-line-session.ts';
import { overflowSession, } from './verify-overflow-session.ts';
import { WRITER_TARGETS, } from './member-order-fixture.ts';
import { paddingOf, } from './member-limits-fixture.ts';
import {
  ENFORCED_CHARS,
  SIZE_ARM_ENFORCED_CHARS,
} from './verify-stand-in-member-extension.ts';
import { UNRECOGNIZED_REFUSAL, } from './size-refusal-fixture.ts';

//region What the sessions select and who answers

/**
 Model the session selects: the package's public writer virtual model.
 */
const WRITER_SELECTION = 'rate-limit-fallback/writer';

/**
 Behaviour whose head member refuses the recorded size refusal and whose later members answer.
 */
const REFUSING_SIZE_AT_THE_HEAD = 'refuse-size-at-the-head';

/**
 Behaviour whose every member refuses the recorded size refusal: nothing can hold the request.
 */
const REFUSING_SIZE_EVERYWHERE = 'refuse-size-everywhere';

/**
 Behaviour whose every member refuses a 400 whose text names no size.
 */
const REFUSING_UNRECOGNIZED = 'refuse-unrecognized';

/**
 Characters the single-prompt size arm sends, as a share of what that arm's head enforces.

 Above the bound, so the member refuses, and still one spawned argument.
 */
const SIZE_PROMPT_SHARE_ABOVE_ENFORCED = 1.1;

/**
 Provider Pi must report for the selection, whose name is the package's.
 */
const PACKAGE_PROVIDER = 'rate-limit-fallback';

/**
 The writer members the pool asks first and second, as the fixture names them: the head under its own
 provider, and the member after it under another, since the writer's list spans several providers.
 */
const [HEAD_TARGET, SECOND_TARGET,] = WRITER_TARGETS;

/**
 Member id the writer pool asks first.
 */
const HEAD_MEMBER = HEAD_TARGET.id;

/**
 Member id the writer pool asks second, which answers whatever the head does.
 */
const SECOND_MEMBER = SECOND_TARGET.id;

/**
 The provider that answers a turn the head refused.
 */
const SECOND_PROVIDER = SECOND_TARGET.provider;

/**
 Selection line the stand-in extension writes on stderr, whose model half this harness checks.
 */
const SELECTION_MARKER = '[stand-in-selection]';

/**
 Arguments every arm shares: JSON events, no tools and no project resources.

 @returns Pi arguments up to the prompt

 @example
 ```ts
 baseArguments();
 ```
 */
function baseArguments(): string[] {
  return [
    '--mode',
    'json',
    '--model',
    WRITER_SELECTION,
    '--no-tools',
    '--no-context-files',
    '--no-skills',
    '--no-prompt-templates',
    '--no-mcp',
  ];
}

//endregion What the sessions select and who answers

//region Single-prompt arms

/**
 One prompt against one member behaviour.
 */
type SinglePromptArm = Readonly<{
  name: string;
  behaviour: string;
  answers: string;
  answersProvider: string
  /**
   Prompt this arm sends, or absent for the short prompt every other arm sends.
   */
  prompt?: string
}>;

/**
 Prompts whose member behaviour answers, refuses, or overflows.
 */
const SINGLE_PROMPT_ARMS: readonly SinglePromptArm[] = [
  {
    name: 'answers a turn through the writer pool',
    behaviour: 'answer',
    answers: HEAD_MEMBER,
    answersProvider: HEAD_TARGET.provider,
  },
  {
    name: 'moves on from a member’s 429 and still answers',
    behaviour: 'refuse-429',
    answers: SECOND_MEMBER,
    answersProvider: SECOND_PROVIDER,
  },
  {
    name: 'moves on from a member’s 503 and still answers',
    behaviour: 'refuse-503',
    answers: SECOND_MEMBER,
    answersProvider: SECOND_PROVIDER,
  },
  {
    name: 'moves on from Cloudflare 523 and still answers',
    behaviour: 'refuse-523',
    answers: SECOND_MEMBER,
    answersProvider: SECOND_PROVIDER,
  },
  {
    // The recorded failure at the real Pi boundary: a member refuses a request for its size, below the
    // window it publishes, and the turn still ends in an answer from the member that can hold it.
    name: 'moves on from a member’s refusal for the size of the request and still answers',
    behaviour: REFUSING_SIZE_AT_THE_HEAD,
    answers: SECOND_MEMBER,
    answersProvider: SECOND_PROVIDER,
    prompt: paddingOf(SIZE_ARM_ENFORCED_CHARS * SIZE_PROMPT_SHARE_ABOVE_ENFORCED,),
  },
];

//endregion Single-prompt arms


/**
 Disposable home this run writes under the test scratch root.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'rate-limit-fallback-hybrid-',
),);
await installPackageList(join(
  home,
  'agent',
),);

for (const arm of SINGLE_PROMPT_ARMS) {
  // One Pi process per arm, so the next arm starts only after this one's settings and logs settle.
  /**
   That arm's session.
   */
  // oxlint-disable-next-line no-await-in-loop -- arms share one disposable home, one process at a time
  const run = await runPiSession({
    home,
    behaviour: arm.behaviour,
    args: [
      ...baseArguments(),
      '--no-session',
      arm.prompt ?? 'Reply with the single word ready.',
    ],
  },);
  assert.equal(
    run.exitCode,
    0,
    `${arm.name}: Pi exited ${run.exitCode}: ${run.stderr}`,
  );
  assert.ok(
    run.stderr
      .includes(`${SELECTION_MARKER} ${PACKAGE_PROVIDER}/writer`,),
    `${arm.name}: the selection must stay the writer virtual model`,
  );
  /**
   Final assistant messages the arm produced.
   */
  const answered = assistantMessages(run.records,);
  assert.equal(
    answered.length,
    1,
    `${arm.name}: one assistant record, found ${answered.length}`,
  );
  assert.equal(
    answered[0]
      ?.stopReason,
    'stop',
  );
  assert.equal(
    answered[0]
      ?.provider,
    arm.answersProvider,
  );
  assert.equal(
    answered[0]
      ?.model,
    arm.answers,
    `${arm.name}: the recorded member answers`,
  );
  assert.deepEqual(
    recordTypes(run.records,)
      .filter(function retriedOrCompacted(type,) {
        return type.startsWith('auto_retry',) || type.startsWith('compaction',);
      },),
    [],
    `${arm.name}: the pool must consume the refusal, so Pi never retries or compacts`,
  );
  process.stdout
    .write(`PASS hybrid session: ${arm.name}\n`,);
}

{
  /**
   The hybrid session's third turn and every turn's messages.
   */
  const {
    run,
    turns,
  } = await overflowSession({
    home,
    sessionId: 'hybrid-overflow',
    model: WRITER_SELECTION,
    behaviour: REFUSING_SIZE_EVERYWHERE,
  },);
  assert.equal(
    run.exitCode,
    0,
    `the overflow turn must finish: Pi exited ${run.exitCode}: ${run.stderr}`,
  );
  assert.ok(
    run.stderr
      .includes(`${SELECTION_MARKER} ${PACKAGE_PROVIDER}/writer`,),
    'the selection must stay the writer virtual model through the recovery',
  );
  assert.equal(
    turns[1]
      ?.at(-1,)
      ?.stopReason,
    'stop',
    'the second turn must answer before the padded third turn',
  );
  /**
   Compaction runs Pi reported in the recovered turn.
   */
  const compactions = run.records
    .filter(function compactionEnd(record,) {
      return record.type === 'compaction_end';
    },);
  assert.equal(
    compactions.length,
    1,
    'the overflow must be recovered by exactly one compaction',
  );
  assert.equal(
    compactions[0]
      ?.reason,
    'overflow',
  );
  assert.equal(
    compactions[0]
      ?.willRetry,
    true,
    'Pi must retry the turn after compacting it',
  );
  assert.deepEqual(
    run.records
      .filter(function autoRetry(record,) {
        return record.type
          .startsWith('auto_retry',);
      },),
    [],
    'the recovery is Pi’s compaction retry, never a provider retry',
  );
  assert.equal(
    turns.at(-1,)
      ?.length,
    2,
    'the recovered turn holds the failed attempt and the answer that replaced it',
  );
  assert.equal(
    turns.at(-1,)
      ?.[0]
      ?.stopReason,
    'error',
    'the first record is the failure the pool raised',
  );
  assert.ok(
    (turns.at(-1,)
      ?.[0]
      ?.errorMessage
      ?? '').includes('exceeds the context window',),
    'the failed record states the overflow in a wording Pi reads as one',
  );
  assert.equal(
    turns.at(-1,)
      ?.at(-1,)
      ?.stopReason,
    'stop',
    'the retried turn must end in an answer',
  );
  assert.equal(
    turns.at(-1,)
      ?.at(-1,)
      ?.model,
    HEAD_MEMBER,
  );
  process.stdout
    .write('PASS hybrid session: compacts and retries a request no member can hold\n',);
}

{
  // What the pool's own failure adds: it names the pool model, so Pi resolves its limits and recovers
  // under a directly selected pool model as well. That is a change from what this package's README
  // said while a member's own wording was passed up, and it is measured here rather than inferred.
  /**
   The direct-selection session's third turn and every turn's messages.
   */
  const direct = await overflowSession({
    home,
    sessionId: 'direct-pool-overflow',
    model: `${PACKAGE_PROVIDER}/${WRITER_POOL_MODEL}`,
    behaviour: REFUSING_SIZE_EVERYWHERE,
  },);
  assert.ok(
    direct.run
      .stderr
      .includes(`${SELECTION_MARKER} ${PACKAGE_PROVIDER}/${WRITER_POOL_MODEL}`,),
    'the direct-selection session must select the pool model itself',
  );
  /**
   Compaction runs the direct-selection session reported.
   */
  const directCompactions = direct.run
    .records
    .filter(function compactionEnd(record,) {
      return record.type === 'compaction_end';
    },);
  assert.equal(
    directCompactions.length,
    1,
    'the pool’s own failure must be compacted once under a direct selection too',
  );
  assert.equal(
    directCompactions[0]
      ?.reason,
    'overflow',
    'the pool’s own failure is the failure Pi reads as an overflow',
  );
  assert.equal(
    directCompactions[0]
      ?.willRetry,
    true,
    'Pi must ask the turn again under a direct selection as well',
  );
  assert.equal(
    direct.turns
      .at(-1,)
      ?.at(-1,)
      ?.stopReason,
    'stop',
    'the retried turn must be answered under a direct selection',
  );
  process.stdout
    .write('PASS hybrid session: the pool’s own failure recovers under a directly selected pool model too, because it names the pool\n',);
}

{
  // The control: a 400 whose text names no size. Neither Pi's overflow list nor this pool reads it, so
  // the turn must end on that member's own error with nothing compacted and nothing retried. Without
  // this arm the handoff above could pass for a reason no wording decides.
  /**
   The control session's single turn.
   */
  const control = await runPiSession({
    home,
    behaviour: REFUSING_UNRECOGNIZED,
    args: [
      ...baseArguments(),
      '--no-session',
      'Reply with the single word ready.',
    ],
  },);
  assert.ok(
    control.stderr
      .includes(`${SELECTION_MARKER} ${PACKAGE_PROVIDER}/writer`,),
    'the control must keep the writer virtual model selected',
  );
  /**
   Final assistant messages the control produced.
   */
  const controlAnswers = assistantMessages(control.records,);
  assert.equal(
    controlAnswers.length,
    1,
    'the control turn ends on one assistant record',
  );
  assert.equal(
    controlAnswers[0]
      ?.stopReason,
    'error',
    'a wording neither list reads ends the turn on the member’s own error',
  );
  assert.equal(
    controlAnswers[0]
      ?.errorMessage,
    UNRECOGNIZED_REFUSAL,
    'the control keeps the member’s own refusal text',
  );
  assert.deepEqual(
    recordTypes(control.records,)
      .filter(function retriedOrCompacted(type,) {
        return type.startsWith('auto_retry',) || type.startsWith('compaction',);
      },),
    [],
    'an unread wording compacts nothing and retries nothing',
  );
  process.stdout
    .write('PASS hybrid session: a 400 whose text names no size ends the turn unchanged, so the handoff above rests on the wording\n',);
}

process.stdout
  .write('PASS hybrid sessions: installed from a packages list, selection stays the virtual model, refusals and a member’s size refusal are consumed inside the package route, and a request no member can hold is compacted and asked again\n',);
