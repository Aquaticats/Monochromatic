// One pass: read the machine, decide one step, run it, and read again until the machine says there is
// nothing to do, or until the client has rebuilt its chains through every round the pass allows.
//
// The rounds are what makes an edit safe against a client that rewrites these chains at any moment: no
// round acts on an earlier read, a refused command ends the round instead of being forced, and the round
// after it decides again from what the chains hold then.

import {
  chainNamed,
  countOf,
  type Chain,
  type Rule,
} from './found.ts';
import {
  assess,
  type Assessment,
} from './assess.ts';
import {
  type Machine,
  readSnapshot,
  readTable,
  type Snapshot,
} from './machine.ts';
import {
  CHAIN_OUTPUT,
  EXIT_OK,
  FILTER_TABLE,
  IP6TABLES,
  LEVEL_DEBUG,
  LEVEL_INFO,
  LEVEL_WARN,
  MAX_ROUNDS,
  PROGRAM_NAME,
  PASS_DEADLINE_MILLISECONDS,
  MILLISECONDS_PER_SECOND,
} from './limit.ts';
import * as policyRules from './policy-rules.ts';
import { policyStep, } from './policy-rule-step.ts';
import {
  type Edit,
  nextStep,
  type Planned,
  type Step,
} from './step.ts';

/**
 Writes one line to the journal, tagged with this program's name.

 @param machine - where the line goes

 @param level - `info`, `debug`, `warn` or `error`

 @param text - the sentence

 @example
 ```ts
 writeLine({ machine, level: LEVEL_DEBUG, text: 'nothing to do.', },);
 ```
 */
export function writeLine({
  machine,
  level,
  text,
}: Readonly<{
  machine: Machine;
  level: string;
  text: string;
}>): void {
  machine.write(`[${PROGRAM_NAME}] ${level}: ${text}\n`,);
}

/**
 Runs one command of an edit, and reports a refused one at debug.

 @param machine - where the command goes

 @param words - the words of one invocation

 @returns whether the command answered

 @example
 ```ts
 await runCommand({ machine, words: [IP6TABLES, '-S'], },);
 ```
 */
export async function runCommand({
  machine,
  words,
}: Readonly<{
  machine: Machine;
  words: Rule;
}>): Promise<boolean> {
  /**
   What the command gave.
   */
  const result = await machine.run(words,);
  if (result.ok) return true;
  writeLine({
    machine,
    level: LEVEL_DEBUG,
    text: `\`${words.join(' ',)}\` did not answer (${result.why}), so the chains are no longer the ones this round decided about: ${result.text
      .trim()}`,
  },);
  return false;
}

/**
 Whether a chain holds a rule now, read fresh.

 @param machine - where the read goes

 @param table - the table the chain is in
 
 @param chain - the chain's name
 
 @param rule - the rule to look for

 @returns whether the chain holds it at this moment

 @throws when the table cannot be read

 @example
 ```ts
 await holdsNow({ machine, table: FILTER_TABLE, chain: CHAIN_OUTPUT, rule: drop, },);
 ```
 */
export async function holdsNow({
  machine,
  table,
  chain,
  rule,
}: Readonly<{
  machine: Machine;
  table: string;
  chain: string;
  rule: Rule;
}>): Promise<boolean> {
  /**
   The table's chains at this moment.
   */
  const chains: readonly Chain[] = await readTable({
    binary: IP6TABLES,
    table,
    machine,
  },);
  /**
   The chain the guard names, when the table declares it.
   */
  const found = chainNamed({
    chains,
    name: chain,
  },);
  if (!found.found) return false;
  return countOf({
    rules: found.value
      .rules,
    rule,
  },) > 0;
}

/**
 Runs one round's commands, in the order the round chose.
 A command carrying a guard is preceded by a fresh read of the chain it writes to, and is skipped when the
 rule it would add is already there, so a client rebuild a moment earlier cannot leave two copies. A refused
 command ends the round, and the next round reads the chains again instead of acting on the earlier reading.

 @param machine - where the commands and the reads go

 @param edit - the round's commands and the sentence they earn

 @returns whether every command answered or was skipped

 @example
 ```ts
 await applyEdit({ machine, edit, },);
 ```
 */
export function applyEdit({
  machine,
  edit,
}: Readonly<{
  machine: Machine;
  edit: Edit;
}>): Promise<boolean> {
  return applyOne({
    machine,
    commands: edit.commands,
    index: 0,
  },);
}

/**
 Runs the commands from one position on, one at a time and in order.
 A command is only started once the one before it answered, so a refused command stops the round at once rather
 than letting the commands after it run against chains that changed under the round.

 @param machine - where the commands and their guard reads go

 @param commands - the round's commands

 @param index - the position of the next command

 @returns whether every command answered or was skipped

 @throws when a guard's table cannot be read
 */
async function applyOne({
  machine,
  commands,
  index,
}: Readonly<{
  machine: Machine;
  commands: readonly Planned[];
  index: number;
}>): Promise<boolean> {
  /**
   The command this position holds, or nothing when the round is done.
   */
  const command = commands[index];
  if (command === undefined) return true;
  /**
   Whether that command answered, or its guard skipped it.
   */
  const answered = await runPlanned({
    machine,
    command,
  },);
  if (!answered) return false;
  return applyOne({
    machine,
    commands,
    index: index + 1,
  },);
}

/**
 Runs one planned command, after the fresh read that decides whether to skip it.

 @param machine - where the read and the command go

 @param command - the command and its guard

 @returns whether the command answered, or the guard skipped it

 @throws when the guard's table cannot be read

 @example
 ```ts
 await runPlanned({ machine, command, },);
 ```
 */
async function runPlanned({
  machine,
  command,
}: Readonly<{
  machine: Machine;
  command: Planned;
}>): Promise<boolean> {
  /**
   The rule this command must not find already there, when it has one.
   */
  const guard = command.skipWhenPresent;
  if (guard !== undefined) {
    /**
     Whether the chain holds that rule now.
     */
    const present = await holdsNow({
      machine,
      table: guard.table,
      chain: guard.chain,
      rule: guard.rule,
    },);
    if (present) {
      writeLine({
        machine,
        level: LEVEL_DEBUG,
        text: `${guard.chain} already holds the rule this round would add, so the client rebuilt its chains first and the rule is not added again.`,
      },);
      return true;
    }
  }
  return runCommand({
    machine,
    words: command.words,
  },);
}

/**
 What the rounds of one pass carry between them.
 */
type Carried = Readonly<{
  round: number;
  addedBlocks: boolean;
  repairs: readonly string[];
}>;

/**
 Runs one round and, when it edited the chains, the round after it.

 @param machine - where the commands, the reads and the lines go

 @param checkOnly - whether to decide and report without running a command that changes a rule

 @param carried - the rounds behind this one

 @returns the status the process exits with

 @throws when a table or the route cannot be read

 @example
 ```ts
 await runRound({ machine, checkOnly: false, carried: { round: 0, addedBlocks: false, repairs: [], }, },);
 ```
 */
export async function runRound({
  machine,
  checkOnly,
  carried,
}: Readonly<{
  machine: Machine;
  checkOnly: boolean;
  carried: Carried;
}>): Promise<number> {
  /**
   What the machine says now.
   */
  const snapshot: Snapshot = await readSnapshot({ machine, },);
  /**
   What the IPv6 policy rule list says, or the sentence that leaves those rules alone. A rule this package does
   not know stops only the policy rule step: the chains keep the VPN's protection and are repaired all the same.
   */
  const policy = policyRules.assessPolicyRules({ lines: snapshot.rules, },);
  /**
   What IVPN's chains say about themselves.
   */
  const assessment: Assessment = assess({ snapshot, },);
  if (assessment.kind === 'refused') {
    writeLine({
      machine,
      level: LEVEL_WARN,
      text: assessment.line,
    },);
    return EXIT_OK;
  }
  /**
   The chain step, or the sentence that says there are no chains to repair.
   */
  const chainStep: Step = assessment.kind === 'known'
    ? nextStep({
      state: assessment.state,
      snapshot,
      addedBlocks: carried.addedBlocks,
    },)
    : {
      kind: 'done',
      quiet: true,
      line: `nothing to do: ip6tables holds none of IVPN's six chains, so the client's split tunnel is not on.`,
    };
  /**
   The policy rule step this round would take.
   */
  const policyStepAt = policyStep({
    policy,
    splitTunnelOn: assessment.kind === 'known',
  },);
  /**
   The step this round takes: the chain edit first, or the policy rule step when the chains need none.
   */
  const step = chainStep.kind === 'edit' ? chainStep : policyStepAt.kind === 'edit' ? policyStepAt : chainStep;
  if (step.kind === 'done') {
    if ((typeof policy) === 'string') {
      writeLine({
        machine,
        level: LEVEL_WARN,
        text: policy,
      },);
    }
    writeLine({
      machine,
      level: carried.repairs
        .length
        === 0 ? LEVEL_DEBUG : LEVEL_INFO,
      text: carried.repairs
        .length
        === 0 ? step.line : carried.repairs
          .join(' ',),
    },);
    return EXIT_OK;
  }
  if (checkOnly) {
    writeLine({
      machine,
      level: LEVEL_INFO,
      text: `would ${step.edit
        .effect}`,
    },);
    return EXIT_OK;
  }
  writeLine({
    machine,
    level: LEVEL_DEBUG,
    text: `running ${String(step.edit
      .commands
      .length,)} command(s): ${step.edit
        .effect}`,
  },);
  /**
   Whether every command of the step answered or was skipped.
   */
  const applied = await applyEdit({
    machine,
    edit: step.edit,
  },);
  /**
   The effects this pass has applied so far.
   */
  const repairs = applied ? [
    ...carried.repairs,
    step.edit
      .effect,
  ] : carried.repairs;
  /**
   The round after this one.
   */
  const round = carried.round + 1;
  if (round >= MAX_ROUNDS) {
    writeLine({
      machine,
      level: LEVEL_WARN,
      text: `${repairs.join(' ')} The client rebuilt its chains through all ${String(MAX_ROUNDS,)} rounds of this pass, so the chains hold what the client last wrote; the next pass reads them again.`,
    },);
    return EXIT_OK;
  }
  return runRound({
    machine,
    checkOnly,
    carried: {
      round,
      addedBlocks: carried.addedBlocks || (applied
        && step.edit
          .addedBlocks),
      repairs,
    },
  },);
}

/**
 Runs one pass: read, decide, edit, and read again until the machine says there is nothing to do.

 @param machine - where the commands, the interface list and the lines go

 @param checkOnly - whether to decide and report without running a command that changes a rule

 @returns the status the process exits with

 @throws when a table or the route cannot be read

 @example
 ```ts
 await runPass({ machine: thisMachine({ signal, },), checkOnly: false, },);
 ```
 */
export function runPass({
  machine,
  checkOnly,
}: Readonly<{
  machine: Machine;
  checkOnly: boolean;
}>): Promise<number> {
  return runRound({
    machine,
    checkOnly,
    carried: {
      round: 0,
      addedBlocks: false,
      repairs: [],
    },
  },);
}

/**
 Runs the program the unit starts: one pass, then the status.

 @param machine - where the pass reads, writes and logs

 @returns the status the process exits with

 @example
 ```ts
 await main({ machine: thisMachine({ signal: AbortSignal.timeout(30_000,), },), checkOnly: false, },);
 ```
 */
export function main({
  machine,
  checkOnly,
}: Readonly<{
  machine: Machine;
  checkOnly: boolean;
}>): Promise<number> {
  return runPass({
    machine,
    checkOnly,
  },);
}

/**
 The deadline one pass runs under, so a stuck `ip6tables` cannot hold the unit past its own limit.

 @returns the signal every command of the pass carries

 @example
 ```ts
 passDeadline();
 ```
 */
export function passDeadline(): AbortSignal {
  return AbortSignal.timeout(PASS_DEADLINE_MILLISECONDS * MILLISECONDS_PER_SECOND,);
}
