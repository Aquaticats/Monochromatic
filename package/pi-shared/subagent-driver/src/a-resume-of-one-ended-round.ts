/**
 A round resumed with a note from the session: the prompt the resumed run reads, the batch entry of one that resumes its own session,
 and the questions asked before either is written.

 A round that ended idle and whose merge owner holds it for one named thing is resumed once with a note. Its own conversation is
 kept: the entry names the finished run as `sessionOf`, and the driver masks that session into a copy before Pi resumes it.

 @module
 */

import type { BatchEntry, } from './batch-list.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';

/**
 The words every resume's prompt begins with, which name the branch the round's work is on and the thing that holds it, and the note
 the session wrote for it.

 @param branch - the branch the round's work is on

 @param body - the note's body

 @returns the prompt the resumed run reads

 @example
 ```ts
 const prompt = resumePromptOf({ branch: 'feat/a', body: 'Finish the second point.' },);
 ```

 The text is the session's own, taken from the helper it wrote on 2026-12-01
 (`~/temp/agent/briefs-script-of-2026-11-29/resume-one-ended-round-with-a-note-from-the-session.py`, read on 2026-12-02), with the
 branch and the note filled in.
 */
export function resumePromptOf({
  branch,
  body,
}: {
  readonly branch: string;
  readonly body: string;
}): string {
  return `You are resumed by the session that started you, with a note. Your branch \`${branch}\` is held unmerged by the round that merges it, for what the note names.

${body.trim()}

Look at where you stand first: \`git status --short\` and \`git log --oneline -n 5\` in your worktree; if the worktree is gone it is made again from your branch. Fetch and merge \`origin/main\` with plain \`git merge origin/main\` before you change anything and again before you end. Build and check what you touch with the package's own tasks, as your first brief said, and read the output for the names of the suites and tests that ran. Commit and push. Change nothing the note and your first brief did not ask for. End with a short report in your report file, under a heading that names this resume: what you did for each point of the note, with the checks' results by name, and what you did not verify.

The standing rules of your first brief hold, among them: "Never generate synthetic host load in any session or subagent: no \`stress-ng\`, busy loops, \`--stress-count\`, or repeated full test runs; cap the test's own container (\`--cpus\` sized to the test) instead." Run Git only as plain \`git\`, never print the environment, and write scratch under \`\${HOME}/temp/agent\` (rule \`ATH\`), as before. A machine of your prefix is destroyed by you before you end, and you read the listing until none stands.
`;
}

/**
 Reads the name of the batch that starts one resume: one round, resumed with a note, and the slug the caller gave.

 @param slug - the caller's slug for the names

 @returns the batch list's name, without its `batch-of-<day>-` prefix and its extension

 @example
 ```ts
 const batch = resumeBatchNameOf({ slug: 'the-guards-list' },);
 ```
 */
export function resumeBatchNameOf({ slug, }: { readonly slug: string },): string {
  return `one-round-resumed-with-a-note-${slug}`;
}

/**
 Reads the entry that resumes one round with the prompt the caller wrote.

 @param entry - the finished round's own entry, which names the name, the branch and the limits it ran with

 @param prompt - the resume prompt's file name, under the runs folder

 @param finishedRun - the finished run's folder name, which the driver masks before it resumes it

 @returns the entry the resume's batch list holds

 @example
 ```ts
 const resumed = resumeEntryOf({ entry: { name: 'a', branch: 'feat/a' }, prompt: 'a-resume-2-note-prompt.md', finishedRun: 'a-1' },);
 ```
 */
export function resumeEntryOf({
  entry,
  prompt,
  finishedRun,
}: {
  readonly entry: BatchEntry;
  readonly prompt: string;
  readonly finishedRun: string;
}): BatchEntry {
  return {
    ...entry,
    prompt,
    sessionOf: finishedRun,
  };
}

/**
 Reads the number of the newest run of one round.

 @param folders - the entries of the runs folder

 @param name - the round's name

 @returns the newest run's number, or nothing when the round has no run folder

 @example
 ```ts
 const newest = newestRunNumberOf({ folders: ['a-1', 'a-2'], name: 'a' },);
 ```
 */
export function newestRunNumberOf({
  folders,
  name,
}: {
  readonly folders: readonly string[];
  readonly name: string;
}): { readonly number?: number } {
  /**
   The numbers of that round's run folders.
   */
  const numbers = folders
    .filter(function isARunOfThisRound(entry,) {
      return entry.startsWith(`${name}-`,) && isDigitsOnly(entry.slice(name.length + 1,),);
    },)
    .map(function numberIn(entry,) {
      return Number(entry.slice(name.length + 1,),);
    },);
  if (numbers.length === 0) {
    return {};
  }
  /**
   The newest of them, which is the number the next run takes plus one.
   */
  const newest = numbers.reduce(function highestOfTwo(
    highest,
    one,
  ) {
    return (one > highest) ? one : highest;
  },);
  return { number: newest, };
}

/**
 What the service manager says one round is doing.
 */
export const ROUND_STANDINGS = [
  'running',
  'ended',
  'no such unit',
] as const;

/**
 What one round is doing, as the manager answers for its unit.
 */
export type RoundStandingNow = (typeof ROUND_STANDINGS)[number];

/**
 A round the service manager could not be asked about, which is no reason to resume it.
 */
export class RoundStateUnreadableError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'RoundStateUnreadableError';
}

/**
 Reads what one round is doing, from the manager that holds its unit.

 `systemctl is-active` answers `active` for a unit that runs, `inactive` or `failed` for one that has ended, and `inactive` for a unit
 that does not exist. Any other answer is the manager not answering, which a resume must not read as "the round has ended": on
 2026-12-02 the session's own helper read a failed call as that, and a live round would have been resumed again into two writers on
 one branch.

 @param run - how a command is run, which a test replaces

 @param unitName - the round's unit, as systemd knows it

 @returns what the round is doing

 @throws RoundStateUnreadableError when the manager did not answer, or answered something this does not read

 @example
 ```ts
 const standing = await roundStandingNow({ run: runCommandWithChildProcess, unitName: 'pi-a.service' },);
 ```
 */
export async function roundStandingNow({
  run,
  unitName,
}: {
  readonly run: RunCommand;
  readonly unitName: string;
}): Promise<RoundStandingNow> {
  /**
   What the manager answered.
   */
  const answered: CommandOutput = await run({
    command: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'is-active',
      unitName,
    ],
  },);
  /**
   The state it printed, which `is-active` prints whatever it exits with.
   */
  const state = answered.stdout
    .trim();
  if ((state === 'active') || (state === 'activating')
    || (state === 'reloading')) {
    return 'running';
  }
  if ((state === 'inactive') || (state === 'failed')
    || (state === 'deactivating')) {
    return 'ended';
  }
  throw new RoundStateUnreadableError(
    `systemctl could not say what ${unitName} is doing: it answered "${state}"${
      (answered.stderr
        .trim()
        === '') ? '' : ` and complained "${answered.stderr
          .trim()}"`
    }, which is no state this reads. A round whose state cannot be read is not resumed.`,
  );
}
