/**
 Failures of the `task-*` wrappers that run one external tool.

 Each wrapper forwards the tool's own output and keeps its own exit status.
 Two classes cover the cases where the tool never produces a status of its own,
 so a throw, not an assignment, decides what the wrapper exits with. The third
 covers a tool that does report a status which its own children made untrue: a
 crashed analysis process leaves the tool counting the diagnostics that survived,
 so the run reports a clean or failing lint while an analyzer's findings are
 missing.

 @module
 */

/**
 What a wrapper knows about a tool it could not start or could not let finish.
 */
export type ToolFailureFacts = {
  /**
   Task that owns the wrapper, such as `task-oxlint`; it prefixes the message
   the person reads in the task output.
   */
  readonly task: string;
  /**
   Command the wrapper runs, such as `oxlint`.
   */
  readonly tool: string;
  /**
   What happened: the spawn failure text, or the name of the signal that
   ended the tool.
   */
  readonly detail: string;
};

/**
 Captured result of a command that ran and failed, as `nano-spawn` reports it.
 */
export type CapturedSubprocessFailure = {
  /**
   Captured standard output, empty when the command printed nothing.
   */
  readonly stdout?: string;
  /**
   Captured standard error, empty when the command printed nothing.
   */
  readonly stderr?: string;
  /**
   Status the command exited with; absent when a signal ended it.
   */
  readonly exitCode?: number;
  /**
   Signal that ended the command; absent when it exited on its own.
   */
  readonly signalName?: string;
};

/**
 Tell a command that ran and failed from one that never started.

 `nano-spawn` gives a command that ran either an `exitCode` number or a
 `signalName` string. A command that never started carries `exitCode:
 undefined` and no signal, so the presence of the key alone proves nothing;
 the value does.

 @param error - value caught from a spawn call

 @returns whether the caught value is a failed command's captured result
 
 @example
 ```ts
 if (isCapturedSubprocessFailure(error,)) forward(error.stdout, error.stderr);
 ```
 */
export function isCapturedSubprocessFailure(error: unknown,): error is CapturedSubprocessFailure {
  if ((error === null) || ((typeof error) !== 'object')) return false;
  if (('signalName' in error) && ((typeof error.signalName) === 'string')) return true;
  return ('exitCode' in error) && ((typeof error.exitCode) === 'number');
}

/**
 Thrown when the wrapped command never started, as when its executable is
 absent from `PATH`.

 @example
 ```ts
 throw new ToolNotStartedError({ task: 'task-tsrs', tool: 'tsrs', detail: 'spawn tsrs ENOENT', });
 ```
 */
export class ToolNotStartedError extends Error {
  /**
   @param task - task that owns the wrapper, which prefixes the message
   
   @param tool - command the wrapper could not start
   
   @param detail - what the spawn call reported
   */
  constructor({
    task,
    tool,
    detail,
  }: ToolFailureFacts,) {
    super(`[${task}] failed to execute ${tool}: ${detail}`,);
    this.name = 'ToolNotStartedError';
  }
}

/**
 Thrown when the wrapped command was killed by a signal, so it reported no
 exit status and its diagnostics are incomplete.

 @example
 ```ts
 throw new ToolKilledBySignalError({ task: 'task-oxlint', tool: 'oxlint', detail: 'SIGKILL', });
 ```
 */
export class ToolKilledBySignalError extends Error {
  /**
   @param task - task that owns the wrapper, which prefixes the message
   
   @param tool - command the signal ended
   
   @param detail - name of the signal that ended it
   */
  constructor({
    task,
    tool,
    detail,
  }: ToolFailureFacts,) {
    super(`[${task}] ${tool} terminated by signal: ${detail}`,);
    this.name = 'ToolKilledBySignalError';
  }
}

/**
 Thrown when a wrapped analyzer could not judge one or more files, because one
 of the wrapped command's child processes crashed or a file lost its semantic
 evidence.

 The wrapped tool has an exit status of its own in this case, and that status is
 the reason this class exists: a crashed analyzer or a skipped file contributes
 no diagnostics, so the tool counts what is left and reports a clean run
 whenever the rest of the tree is clean. Treating that status as evidence reads
 lost coverage as a clean tree.
 */
export type UnjudgedAnalysisFacts = {
  /**
   Task that owns the wrapper, such as `task-oxlint`; it prefixes the message
   the person reads in the task output.
   */
  readonly task: string;
  /**
   Command whose analyzer could not judge every file, such as `oxlint`.
   */
  readonly tool: string;
  /**
   First line of the crash report the child printed, absent when no child crashed.
   */
  readonly crashHeader?: string;
  /**
   Files whose semantic evidence was unavailable, in the order they were met.
   */
  readonly unjudgedFiles?: readonly string[];
};

/**
 Thrown when a wrapped analyzer could not judge every file of the run.

 @example
 ```ts
 throw new UnjudgedAnalysisError({
   task: 'task-oxlint',
   tool: 'oxlint',
   crashHeader: 'panic: runtime error: invalid memory address or nil pointer dereference',
 },);
 ```
 */
export class UnjudgedAnalysisError extends Error {
  /**
   @param task - task that owns the wrapper, which prefixes the message
   
   @param tool - command whose analyzer could not judge every file
   
   @param crashHeader - first line of the crash report, when a child crashed
   
   @param unjudgedFiles - files whose semantic evidence was unavailable
   */
  constructor({
    task,
    tool,
    crashHeader,
    unjudgedFiles,
  }: UnjudgedAnalysisFacts,) {
    /**
     Files whose evidence was lost, empty when the only failure is a crash.
     */
    const files = unjudgedFiles ?? [];
    /**
     Clauses naming each way the analyzer failed to judge the run.
     */
    const clauses: string[] = [];
    if (crashHeader !== undefined)
      clauses.push(`${tool} reported a crash in one of its analysis processes: ${crashHeader}`);
    if (files.length > 0)
      clauses.push(`${tool} could not judge these files because their TypeScript semantic evidence was unavailable: ${files.join(', ',)}`);
    /**
     Remedy tailored to the failure named.
     */
    const remedy = (crashHeader === undefined)
      ? 'Restore that evidence or fix the analyzer that failed, then run the lint again'
      : 'Find or report that crash';
    /**
     Consequence for the reader deciding whether the tree is clean.
     */
    const consequence = (crashHeader === undefined)
      ? 'a run whose analyzer skipped files cannot say the code is clean'
      : 'a run whose analyzer died cannot say the code is clean';
    super(`[${task}] ${clauses.join('; ',)}, so this run's findings are incomplete. ${remedy}; ${consequence}.`,);
    this.name = 'UnjudgedAnalysisError';
  }
}
