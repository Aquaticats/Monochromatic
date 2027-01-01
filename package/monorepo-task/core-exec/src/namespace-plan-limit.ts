#!/usr/bin/env node

/**
 Stops the machines of Namespace shortly before the plan is used up: asks Namespace what the billing period has used and
 sets the repository variable that sends the jobs to GitHub's machines. When the next period starts, it takes that back.

 The timer `namespace-plan-limit.timer` runs it every ten minutes on the owner's computer, where `nsc` and `gh` are
 signed in. It prints one line a run. The rules are in `namespace-plan-limit-rules.ts`; why it exists is in
 `doc/decision/ci-provider.md`.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/namespace-plan-limit.ts --look-only
 ```

 @module
 */

import { postNotification, } from '@monochromatic-dev/desktop-notification-core/ts';

import { runProgram, } from './ci-push-checks-program-run.ts';
import {
  ALLOWED_BEYOND,
  billingPeriodOf,
  decisionOf,
  INCLUDED,
  type NamespaceUse,
  type PeriodPart,
} from './namespace-plan-limit-rules.ts';
import {
  usedInPart,
  valueOfVariable,
} from './namespace-plan-limit-answers.ts';

/**
 The variable the workflows read: while it is `true`, no job asks for a Namespace machine.
 */
const MACHINES_VARIABLE = 'PUSH_CHECKS_ON_GITHUB_MACHINES';

/**
 The variable that keeps the day this program's own stop ends, so it never takes back what somebody set by hand.
 */
const STOPPED_UNTIL_VARIABLE = 'NAMESPACE_STOPPED_UNTIL';

/**
 The usage service of Namespace (https://namespace.so/docs/reference/typescript-sdk/compute/usage.md).
 */
const USAGE_SERVICE = 'https://us.compute.namespaceapis.com/namespace.cloud.compute.v1beta.UsageService';

/**
 How long one question to Namespace may take, in milliseconds.
 */
const QUESTION_MILLISECONDS = 30_000;

/**
 Runs a program and hands out what it printed.

 @param program - the program

 @param args - its arguments

 @returns its standard output

 @throws Error when it ends with another status than zero, with its own words

 @example
 ```ts
 await answerOf({ program: 'gh', args: ['--version'] });
 ```
 */
async function answerOf({
  program,
  args,
}: {
  readonly program: string;
  readonly args: readonly string[];
},): Promise<string> {
  /**
   How the program ended.
   */
  const run = await runProgram({
    program,
    args,
  },);
  if (run.code !== 0) throw new Error(`${program} ended with status ${String(run.code,)}: ${run.stderr}`,);
  return run.stdout;
}

/**
 A day as the service takes it.

 @param text - the day as `YYYY-MM-DD`

 @returns its three numbers

 @example
 ```ts
 asked('2026-12-26'); // { year: 2026, month: 12, day: 26 }
 ```
 */
function asked(text: string,): {
  readonly year: number;
  readonly month: number;
  readonly day: number;
} {
  /**
   The day's three numbers.
   */
  const [year = 0, month = 0, day = 0,] = text.split('-',)
    .map(Number,);
  return {
    year,
    month,
    day,
  };
}

/**
 Asks the usage service one question.

 @param method - the method

 @param part - the days asked about

 @param token - the short-lived token of `nsc`

 @returns the parsed answer

 @throws Error when Namespace refuses the question

 @example
 ```ts
 await usageAnswer({ method: 'GetUsage', part, token });
 ```
 */
async function usageAnswer({
  method,
  part,
  token,
}: {
  readonly method: 'GetUsage' | 'GetVolumeUsage';
  readonly part: PeriodPart;
  readonly token: string;
},): Promise<unknown> {
  /**
   The service's answer.
   */
  const response = await fetch(
    `${USAGE_SERVICE}/${method}`,
    {
      method: 'POST',
      headers: {
        authorization: `Bearer ${token}`,
        'content-type': 'application/json',
      },
      body: JSON.stringify({
        periodStart: asked(part.from,),
        periodEnd: asked(part.to,),
      },),
      signal: AbortSignal.timeout(QUESTION_MILLISECONDS,),
    },
  );
  if (!response.ok) {
    throw new Error(`Namespace answered ${method} with status ${String(response.status,)}: ${await response.text()}`,);
  }
  return await response.json();
}

/**
 The last line of what a program printed.

 @param printed - the text

 @returns the line without the line break after it

 @example
 ```ts
 lastLineOf('a\nb\n'); // 'b'
 ```
 */
function lastLineOf(printed: string,): string {
  /**
   The text without the line break it ends with.
   */
  const text = printed.trimEnd();
  return text.slice(text.lastIndexOf('\n',) + 1,);
}

/**
 Sets one variable of the repository.

 @param name - the variable

 @param value - its new value

 @example
 ```ts
 await setVariable({ name: 'NAMESPACE_STOPPED_UNTIL', value: '2027-01-26' });
 ```
 */
async function setVariable({
  name,
  value,
}: {
  readonly name: string;
  readonly value: string;
},): Promise<void> {
  await answerOf({
    program: 'gh',
    args: [
      'variable',
      'set',
      name,
      '--body',
      value,
    ],
  },);
}

/**
 Tells the owner on the desktop. A desktop that shows nothing leaves the stop as it is.

 @param title - the headline

 @param body - the sentence below it

 @example
 ```ts
 await tell({ title: 'Namespace is paused', body: 'The plan is used up.' });
 ```
 */
async function tell({
  title,
  body,
}: {
  readonly title: string;
  readonly body: string;
},): Promise<void> {
  try {
    await postNotification({
      channel: {
        name: 'monochromatic-namespace-plan-limit',
        title: 'Namespace reached its plan limit',
        description: 'The machines of Namespace were paused, or may be used again',
        icon: 'dialog-information',
        startsWithoutPopUp: false,
      },
      appName: 'Namespace plan limit',
      title,
      body,
    },);
  }
  catch (error) {
    process.stderr
      .write(`the desktop notification was not shown: ${String(error,)}\n`,);
  }
}

/**
 The moment every question of this run is about.
 */
const now = new Date();
/**
 The billing period.
 */
const period = billingPeriodOf({ now, },);
/**
 What `nsc` prints when it hands out a token.
 */
const printedByNsc = await answerOf({
  program: 'nsc',
  args: [
    'auth',
    'generate-dev-token',
  ],
},);
/**
 The short-lived token, which is the last line of that and is shown nowhere.
 */
const token = lastLineOf(printedByNsc,);
/**
 What each part of the period used.
 */
const parts = await Promise.all(period.parts
  .map(async function usedIn(part,): Promise<NamespaceUse> {
    /**
     Both answers about these days.
     */
    const [compute, volumes,] = await Promise.all([
      usageAnswer({
        method: 'GetUsage',
        part,
        token,
      },),
      usageAnswer({
        method: 'GetVolumeUsage',
        part,
        token,
      },),
    ],);
    return usedInPart({
      compute,
      volumes,
    },);
  },),);
/**
 What the whole period used so far.
 */
const used: NamespaceUse = {
  unitMinutes: parts.reduce(
    function addMinutes(
      sum,
      part,
    ): number {
      return sum + part.unitMinutes;
    },
    0,
  ),
  cacheGigabyteHours: parts.reduce(
    function addHours(
      sum,
      part,
    ): number {
      return sum + part.cacheGigabyteHours;
    },
    0,
  ),
};
/**
 The repository's variables.
 */
const variables: unknown = JSON.parse(await answerOf({
  program: 'gh',
  args: [
    'variable',
    'list',
    '--json',
    'name,value',
  ],
},),);
/**
 What is to happen.
 */
const decision = decisionOf({
  used,
  onGitHub: valueOfVariable({
    variables,
    name: MACHINES_VARIABLE,
  },) === 'true',
  stoppedUntil: valueOfVariable({
    variables,
    name: STOPPED_UNTIL_VARIABLE,
  },),
  now,
},);
process.stdout
  .write(`${decision}: ${String(Math.round(used.unitMinutes,),)} of ${String(INCLUDED.unitMinutes,)} unit minutes and ${
    String(Math.round(used.cacheGigabyteHours,),)
  } of ${String(INCLUDED.cacheGigabyteHours,)} cache GB-hours used, ${
    String(ALLOWED_BEYOND.cacheGigabyteHours,)
  } more allowed, next period ${period.nextStart}\n`,);
if (!process.argv
  .includes('--look-only',)) {
  if (decision === 'stop') {
    // The day goes first: a run that ends between the two leaves a day without a stop, which changes nothing, and not a
    // stop that nothing takes back.
    await setVariable({
      name: STOPPED_UNTIL_VARIABLE,
      value: period.nextStart,
    },);
    await setVariable({
      name: MACHINES_VARIABLE,
      value: 'true',
    },);
    await tell({
      title: 'Namespace is paused',
      body: `The plan is used up. Until ${period.nextStart} every check runs on GitHub's machines, which is slower.`,
    },);
  }
  if (decision === 'start-again') {
    await setVariable({
      name: MACHINES_VARIABLE,
      value: 'false',
    },);
    await tell({
      title: 'Namespace is back',
      body: 'A new billing period has started, so the checks may use its machines again.',
    },);
  }
}
