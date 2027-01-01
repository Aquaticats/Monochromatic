/**
 What one command of the machine is given and what it answered, and how a refusal is read as text.

 A program run by these helpers never reads or writes a service manager itself: each caller hands in how it runs a program within a
 bound, so each keeps its own way of bounding a child.

 @module
 */

//region Constants

/**
 How long one manager command of a step may take, which is the bound `run-command.ts` ships for a question of the machine.
 */
export const COMMAND_MILLISECONDS = 60_000;

/**
 How long a wait for the manager to let go of a unit it holds may take.

 Measured in a container whose user manager was its own on 2026-11-30: after the path unit was stopped and the service's last run was
 cleared, the manager listed neither unit at the first question, 68 to 152 ms after the stop
 (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
 Five seconds is that delay many times over, so a manager busy with other work fits, and a copy that is still held after it is one no
 wait of a few seconds will free: a service run that is going takes as long as its own bound.

 The wait reports rather than waiting longer, because a person is watching the terminal.
 */
export const MANAGER_LET_GO_MILLISECONDS = 5_000;

/**
 Milliseconds between two askings of the manager during that wait, which is the poll `cargo-shadow` uses for a group it asks about.
 */
export const MANAGER_LOOK_AGAIN_MILLISECONDS = 100;

/**
 The record of what a reload of this workstation's user manager did on 2026-11-12, which every sentence that offers a person the
 reload cites.
 */
export const RELOAD_RECORD_PATH
  = 'doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md';

/**
 How many characters of a refused command's complaint a line keeps, which is enough for the first thing it said.
 */
const COMPLAINT_CHARACTERS = 240;

//endregion

//region What a command is given and answers

/**
 What one command printed and how it ended.
 */
export type CommandOutput = {
  /**
   The status the command exited with, or minus one when it never ran to an exit.
   */
  readonly status: number;

  /**
   What it printed.
   */
  readonly stdout: string;

  /**
   What it complained about.
   */
  readonly stderr: string;
};

/**
 Asks the machine one question.

 The caller's runner decides how a child is bounded and how its streams are read; this shape names only the program, its words and the
 bound the caller asks for.
 */
export type RunCommand = (request: {
  readonly command: string;
  readonly words: readonly string[];

  /**
   The folder the command runs in, which is this process's own when it names none.
   */
  readonly folder?: string;

  /**
   How long the command may take, when the caller wants a bound other than one it ships.
   */
  readonly timeoutMilliseconds?: number;
}) => Promise<CommandOutput>;

//endregion

//region Reading a refusal

/**
 The first thing a refused command said, cut to the characters a line keeps.

 @param answered - what the command answered

 @returns what a reader needs of why it refused

 @example
 ```ts
 const reason = complaintOf({ answered, },);
 ```
 */
export function complaintOf({ answered, }: {
  readonly answered: {
    readonly status: number;
    readonly stdout: string;
    readonly stderr: string;
  };
},): string {
  /**
   The first line of either stream that holds anything, which is where the manager puts the reason.
   */
  const first = `${answered.stderr}\n${answered.stdout}`
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .find(function holdsSomething(line: string,): boolean {
      return line.length > 0;
    },);
  return (first ?? `the command exited with status ${String(answered.status,)}`).slice(
    0,
    COMPLAINT_CHARACTERS,
  );
}

/**
 Says whether `systemctl` refused because it does not know the unit.

 @param reason - what the command printed on its standard error or standard output

 @returns whether the refusal means the unit is already gone

 @example
 ```ts
 absentUnit('Unit pi-plugins-refresh.path not loaded.',); // true
 ```
 */
export function absentUnit(reason: string,): boolean {
  return [
    'does not exist',
    'not loaded',
    'not found',
    'No such file',
  ].some(function namesAMissingUnit(phrase: string,): boolean {
    return reason.includes(phrase,);
  },);
}

//endregion
