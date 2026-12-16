/**
 The steps of the reload proof's scenario: one commit through one release's wrapper, in one worktree, with the state of the
 desktop stand-in read after each of them, and the four callers the incident's manager had at once.

 They are a module of their own because the arm that runs them is one thing and the steps it runs are another: the arm owns
 the machine and the fixture's own reload, and these read only what an arm keeps of its report.
 */
import {
  askedOrNothing,
  inside,
  type Machine,
  releasePaths,
  worktreePaths,
} from './service-manager-machine.ts';
import {
  describe,
  desktop,
  isAlive,
} from './service-manager-desktop.ts';
import {
  starter,
} from './service-manager-worktrees.ts';

/**
 How many lines of a command's answer a refused step reports, which is enough to say what the wrapper answered.
 */
const reportedTailLines = 6;

/**
 What the steps read and write of an arm's report.
 */
export type ArmSteps = {
  /**
   The machine this arm owns, which its steps name.
   */
  readonly machine: Machine;
  /**
   One line per step, in the order they ran.
   */
  readonly steps: string[];
  /**
   The commits that did not land.
   */
  readonly failures: string[];
  /**
   The steps after which the unrelated desktop service and its target were gone.
   */
  readonly deaths: string[];
};

/**
 One step of the scenario: a commit through one release in one worktree.
 */
export type Step = {
  /**
   The step's name, which its line in the report leads with.
   */
  readonly label: string;
  /**
   The release's directory.
   */
  readonly release: string;
  /**
   The worktree the commit is made in.
   */
  readonly worktree: string;
  /**
   The text the commit adds.
   */
  readonly change: string;
};

/**
 One commit through one release's wrapper, in one worktree.

 @param machine - the machine the commit runs on

 @param release - the directory holding the release's `git`

 @param worktree - the worktree the commit is made in

 @param change - the text the commit adds to `a.txt`

 @returns whether the commit landed, and its last lines of output

 @example
 ```ts
 await commit({ machine, release: '/opt/release-a', worktree: '/work/one', change: 'one' });
 ```
 */
export async function commit({
  machine,
  release,
  worktree,
  change,
}: {
  readonly machine: Machine;
  readonly release: string;
  readonly worktree: string;
  readonly change: string;
}): Promise<{
  readonly landed: boolean;
  readonly output: string;
}> {
  /**
   What the commit answered; its own status is written as the last line so a refused commit is read and not thrown.
   */
  const answer = await askedOrNothing({
    machine,
    script: [
      `printf 'base\\n${change}\\n' > ${worktree}/a.txt`,
      `cd ${worktree}`,
      'set +e',
      `${release}/git add a.txt`,
      `${release}/git commit --message '${change}' -- a.txt`,
      'echo "status=$?"',
    ].join('\n',),
  });
  /**
   The last lines of the answer, which say what a refused commit was refused for.
   */
  const tail = answer.split('\n',)
    .slice(-reportedTailLines,)
    .join(' | ',);
  return {
    // The status the script wrote after `status=`, as a number, where an unreadable one counts as a commit that did not land.
    landed: Math.trunc(
      Number(answer.slice(answer.lastIndexOf('status=',) + 'status='.length,),),
    ) === 0,
    output: tail,
  };
}

/**
 Reads the desktop's state and records it, which is the measurement every step is judged on.

 @param state - the arm's machine and report

 @param label - the step this reading belongs to

 @example
 ```ts
 await recordStep({ state, label: 'the stand-in the fixture started again' });
 ```
 */
export async function recordStep({
  state,
  label,
}: {
  readonly state: ArmSteps;
  readonly label: string
}): Promise<void> {
  /**
   The desktop's state now.
   */
  const read = await desktop({ machine: state.machine, });
  state.steps
    .push(`${label}: ${describe({ state: read, })}`);
  if (!isAlive(read,)) state.deaths
    .push(`${label}: ${describe({ state: read, })}`);
}

/**
 Runs one commit and records what it did to the desktop.

 @param state - the arm's machine and report

 @param step - the commit's name, release, worktree and change

 @example
 ```ts
 await attemptCommit({ state, step: { label: 'an upgrade', release: '/opt/release-b', worktree: '/work/one', change: 'b1' } });
 ```
 */
async function attemptCommit({
  state,
  step,
}: {
  readonly state: ArmSteps;
  readonly step: Step
}): Promise<void> {
  /**
   What the commit answered.
   */
  const result = await commit({
    machine: state.machine,
    release: step.release,
    worktree: step.worktree,
    change: step.change,
  });
  if (!result.landed) state.failures
    .push(`${step.label}: the commit did not land: ${result.output}`);
  await recordStep({
    state,
    label: step.label,
  });
}

/**
 Runs four callers at once, in both worktrees and through both releases, as the incident's manager had.

 @param state - the arm's machine and report

 @example
 ```ts
 await callersStep({ state });
 ```
 */
export async function callersStep({ state, }: { readonly state: ArmSteps; }): Promise<void> {
  /**
   One line of shell per caller, each backgrounded.
   */
  const lines = [
    starter({
      release: releasePaths.first,
      worktree: worktreePaths.first,
      change: 'p1',
    }),
    starter({
      release: releasePaths.second,
      worktree: worktreePaths.first,
      change: 'p2',
    }),
    starter({
      release: releasePaths.first,
      worktree: worktreePaths.second,
      change: 'p3',
    }),
    starter({
      release: releasePaths.second,
      worktree: worktreePaths.second,
      change: 'p4',
    }),
  ];
  /**
   What the four callers printed, one line per caller as it ends.
   */
  const parallel = await inside({
    machine: state.machine,
    script: `${lines.join('\n',)}\nwait`,
  });
  /**
   The callers' lines, one per caller as it ended.
   */
  const reported = parallel.split('\n',);
  for (const line of reported) {
    if (line === '') continue;
    if (!line.endsWith(' 0',)) state.failures
      .push(`a caller at once: ${line}`);
  }
  await recordStep({
    state,
    label: 'several callers at once',
  });
}

/**
 What:
  Runs the scenario's commits one after another, because each one reads the state the one before it left.

 Why:
  A loop that awaited inside itself would read as steps that could run at once, and these cannot: the second commit of a
  worktree lands on the branch the first one moved.

 @param state - the arm's machine and report

 @param steps - the commits left to run

 @param index - which of them runs next

 @example
 ```ts
 await commitSteps({ state, steps, index: 0 });
 ```
 */
export async function commitSteps({
  state,
  steps,
  index,
}: {
  readonly state: ArmSteps;
  readonly steps: readonly Step[];
  readonly index: number;
}): Promise<void> {
  /**
   The step to run now, absent once every step has run.
   */
  const step = steps[index];
  if (step === undefined) return;
  await attemptCommit({
    state,
    step,
  });
  await commitSteps({
    state,
    steps,
    index: index + 1,
  });
}
