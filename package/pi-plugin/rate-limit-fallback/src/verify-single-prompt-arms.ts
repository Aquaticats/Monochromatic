/**
 The single-prompt arms of the command-line check: one turn per member behaviour, each proving that
 the pool consumed a refusal and the turn still ended in an answer.
 @module
 */

import assert from 'node:assert/strict';
import {
  assistantMessages,
  recordTypes,
  runPiSession,
} from './verify-pi-command-line-session.ts';
import {
  ENFORCED_CHARS,
  FAILING_AFTER_OUTPUT,
  SIZE_ARM_ENFORCED_CHARS,
} from './verify-stand-in-member-extension.ts';
import { paddingOf, } from './member-limits-fixture.ts';
import { WRITER_TARGETS, } from './member-order-fixture.ts';

/**
 Model the session selects: the package's public writer virtual model.
 */
const WRITER_SELECTION = 'rate-limit-fallback/writer';

/**
 The writer members the pool asks first and second, as the fixture names them.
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
 Provider Pi must report for the selection, whose name is the package's.
 */
const PACKAGE_PROVIDER = 'rate-limit-fallback';

/**
 Behaviour whose head member refuses the recorded size refusal and whose later members answer.
 */
const REFUSING_SIZE_AT_THE_HEAD = 'refuse-size-at-the-head';

/**
 Characters the single-prompt size arm sends, as a share of what that arm's head enforces.

 Above the bound, so the member refuses, and still one spawned argument.
 */
const SIZE_PROMPT_SHARE_ABOVE_ENFORCED = 1.1;

/**
 The recorded backend failure the head member reports after part of an answer, in the quoted form.

 Capture: 85 characters, `doc/captures.md` under "A member's own backend failure, quoted form".
 */
const BACKEND_FAILURE_QUOTED = '"Error from inference backend: engine-core error: engine core reported fatal failure"';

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
    name: 'moves on from a member’s 500 and still answers',
    behaviour: 'refuse-500',
    answers: SECOND_MEMBER,
    answersProvider: SECOND_PROVIDER,
  },
  {
    // The recorded answer of 2026-12-01: a member that says its balance is spent is passed over, and
    // the turn still ends in an answer from the member after it.
    name: 'moves on from a member’s spent balance and still answers',
    behaviour: 'refuse-402',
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


/**
 Run every single-prompt arm against one disposable home.

 Each arm is one `pi` process whose members play one behaviour; a turn that ends in an answer from the
 member after the refusing one, with no `auto_retry` and no compaction record, is the pool consuming
 the refusal rather than Pi.

 @param home - disposable home the sessions run in

 @param baseArguments - the arguments every arm shares up to its prompt

 @throws AssertionError when an arm's turn ends anywhere but in the expected member's answer

 @example
 ```ts
 await runSinglePromptArms({ home, baseArguments: baseArguments() });
 ```
 */
export async function runSinglePromptArms({
  home,
  baseArguments,
}: {
  readonly home: string;
  readonly baseArguments: readonly string[];
},): Promise<void> {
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
        ...baseArguments,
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
}

/**
 Run the one arm whose failure arrives after output, so Pi's own retry answers it.

 The head member writes part of an answer and then reports its own backend failing. That part of an
 answer is already Pi's, so the pool cannot hand the request to another member: it ends the turn at
 that member in a wording Pi's retry classifier reads, and the hold it sets makes the retried request
 start at the member after it, which answers. This is the arm no other one covers, because every other
 refusal arrives before any output and is consumed inside the pool.

 @param home - disposable home the session runs in

 @param baseArguments - arguments every arm shares up to its prompt

 @throws AssertionError when Pi's retry does not fire or the retried request is not answered

 @example
 ```ts
 await runAfterOutputRetryArm({ home, baseArguments: baseArguments() });
 ```
 */
export async function runAfterOutputRetryArm({
  home,
  baseArguments,
}: {
  readonly home: string;
  readonly baseArguments: readonly string[];
},): Promise<void> {
  /**
   Name the arm reports as it passes.
   */
  const name = 'retries a member’s backend failure after output and the next member answers';
  /**
   That arm's session.
   */
  const run = await runPiSession({
    home,
    behaviour: FAILING_AFTER_OUTPUT,
    args: [
      ...baseArguments,
      '--no-session',
      'Reply with the single word ready.',
    ],
  },);
  assert.equal(
    run.exitCode,
    0,
    `${name}: Pi exited ${run.exitCode}: ${run.stderr}`,
  );
  assert.ok(
    run.stderr
      .includes(`${SELECTION_MARKER} ${PACKAGE_PROVIDER}/writer`,),
    `${name}: the selection must stay the writer virtual model`,
  );
  /**
   Every record type the session wrote.
   */
  const types = recordTypes(run.records,);
  assert.ok(
    types.includes('auto_retry_start',),
    `${name}: Pi's own retry must fire on the pool's wording, and the records hold ${types.join(', ')}`,
  );
  /**
   Final assistant messages the arm produced, the failed attempt first.
   */
  const answered = assistantMessages(run.records,);
  /**
   Message the turn ended on.
   */
  const final = answered.at(-1,);
  assert.equal(
    final?.stopReason,
    'stop',
    `${name}: the turn must end in an answer`,
  );
  assert.equal(
    final?.provider,
    SECOND_PROVIDER,
  );
  assert.equal(
    final?.model,
    SECOND_MEMBER,
    `${name}: the member after the failing one answers the retried request`,
  );
  assert.ok(
    answered.some(message => message.errorMessage
      ?.includes(BACKEND_FAILURE_QUOTED,)),
    `${name}: the failed attempt is recorded with the member's own sentence kept in the pool's wording`,
  );
  assert.deepEqual(
    types.filter(function compacted(type,) {
      return type.startsWith('compaction',);
    },),
    [],
    `${name}: part of an answer was shown, so Pi retries the round and compacts nothing`,
  );
  process.stdout
    .write(`PASS hybrid session: ${name}\n`,);
}
