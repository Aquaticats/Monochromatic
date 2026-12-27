/**
 Runs the shared shell guard checks over PowerShell 7 source.
 
 The checks that make sense for PowerShell run here: the Bun test runner ban,
 process-name wait loops, mutations through the real Git binary by path or a
 PATH assignment, and deletions whose target is computed or collapsed.
 A construct the PowerShell reader cannot follow yields an unread reason so
 the caller can let the call go on with a sentence for the agent.
 
 @module
 */

import { homedir, } from 'node:os';
import { resolve, } from 'node:path';

import { isBunTestCommandLine, } from './bun-test-command-line.ts';
import { invokesBunTest, } from './bun-test.ts';
import { unwrapWrappers, } from './command-wrapper-words.ts';
import { lastPathSegment, } from './executable-path-words.ts';
import { readGuardFileText, } from './guard-file-read.ts';
import type { LiteralRmPathFinding, } from './literal-rm-path-finding.ts';
import { findLiteralRmPathsInCommand, } from './literal-rm-paths-in-command.ts';
import {
  findPowerShellDeletionFindings,
} from './powershell-deletion-checks.ts';
import {
  powerShellProgramName,
  type PowerShellCommand,
} from './powershell-command-events.ts';
import { readPowerShellCommands, } from './powershell-command-reader.ts';
import type { PowerShellWordToken, } from './powershell-tokens.ts';
import { waitsOnProcessName, } from './process-name-wait.ts';
import {
  invokesMutatingGitThroughRealGitPath,
  realGitGuardContextOf,
  wordsMutateRealGitOutsideWrapper,
} from './real-git-mutation.ts';
import { searchPathNamesRealGitDirectory, } from './search-path-reaches-wrapper.ts';
import { shellScriptPayloads, } from './shell-script-payloads.ts';

//region Types

/**
 One violation a PowerShell call breaks.
 */
export type PowerShellViolation =
  | {
    /**
     Violation discriminator.
     */
    readonly kind: 'bun-test';
  }
  | {
    /**
     Violation discriminator.
     */
    readonly kind: 'process-name-wait';
  }
  | {
    /**
     Violation discriminator.
     */
    readonly kind: 'real-git-mutation';
  }
  | {
    /**
     Violation discriminator.
     */
    readonly kind: 'literal-rm-path';
    /**
     Deletion findings the refusal names.
     */
    readonly findings: readonly LiteralRmPathFinding[];
  };

/**
 Result of checking one PowerShell call.
 */
export type PowerShellCommandCheck = {
  /**
   First violation in the shared check order, or undefined when the call passes.
   */
  readonly violation?: PowerShellViolation;
  /**
   Constructs the reader could not follow.
   */
  readonly unreadReasons: readonly string[];
};

//endregion Types

//region Command facts

/**
 Reads the words of one command after wrapper stripping.
 
 @param command - PowerShell command to read
 
 @returns wrapped words, payload scripts and argument command lines
 
 @example
 ```ts
 wrappedWordsOf(command);
 ```
 */
function wrappedWordsOf(command: PowerShellCommand,): ReturnType<typeof unwrapWrappers> {
  return unwrapWrappers({
    words: command.words.map(function valueOf(word,): string {
      return word.value;
    },),
  },);
}

/**
 Reports whether a command runs `bun test`, directly or through a wrapper.
 
 @param command - PowerShell command to check
 
 @returns whether the command invokes the Bun test runner
 
 @example
 ```ts
 commandInvokesBunTest(command);
 ```
 */
function commandInvokesBunTest(command: PowerShellCommand,): boolean {
  /**
   Command words with wrappers stripped and nested payloads carried.
   */
  const wrapped = wrappedWordsOf(command,);
  if (isBunTestCommandLine({ words: wrapped.words, },))
    return true;
  /**
   Script payloads this command hands to another shell.
   */
  const payloads = [
    ...wrapped.payloads,
    ...shellScriptPayloads({ words: wrapped.words, },),
  ];
  return payloads.some(function payloadInvokesBunTest(payload,): boolean {
    return invokesBunTest(payload,);
  },);
}

/**
 Reports whether a command waits on a process name from inside a loop.
 
 @param command - PowerShell command to check
 
 @returns whether the command runs a process-name lookup in a loop
 
 @example
 ```ts
 commandWaitsOnProcessName(command);
 ```
 */
function commandWaitsOnProcessName(command: PowerShellCommand,): boolean {
  /**
   Command words with wrappers stripped.
   */
  const wrapped = wrappedWordsOf(command,);
  if (command.insideLoop) {
    /**
     Program word of the innermost command.
     */
    const program = wrapped.words.at(0,);
    if (program !== undefined) {
      /**
       Program name after its path segment, lowercased for PowerShell.
       */
      const name = lastPathSegment(program,)
        .toLowerCase();
      if ((name === 'pgrep') || (name === 'pidof'))
        return true;
    }
  }
  return shellScriptPayloads({ words: wrapped.words, },)
    .some(waitsOnProcessName,);
}

/**
 Reports whether a command name is the PowerShell environment PATH variable.
 
 @param word - variable word on the left of an assignment
 
 @returns whether the assignment changes `$env:PATH`
 
 @example
 ```ts
 isEnvPathVariable({ source: '$env:PATH', ... });
 ```
 */
function isEnvPathVariable(word: PowerShellWordToken,): boolean {
  /**
   Variable name with its sigil and optional braces removed.
   */
  let name = word.value;
  if (name.startsWith('${',) && name.endsWith('}',))
    name = name.slice(
      2,
      (-1),
    );
  else if (name.startsWith('$',))
    name = name.slice(1,);
  return name.toLowerCase() === 'env:path';
}

/**
 Joins the literal text an assignment puts into the environment PATH.
 
 @param valueWords - words on the right side of the assignment
 
 @returns literal text with computed parts left out
 
 @example
 ```ts
 pathAssignmentLiteralText(valueWords);
 ```
 */
function pathAssignmentLiteralText(valueWords: readonly PowerShellWordToken[],): string {
  return valueWords
    .filter(function notConcatOperator(word,): boolean {
      return (word.value !== '+') && (word.value !== '-');
    },)
    .map(function literalOf(word,): string {
      return word.literalText;
    },)
    .join('',);
}

/**
 Reports whether a command mutates real Git through a path or wrapper assignment.
 
 @param command - PowerShell command to check
 
 @param searchPathExcludesWrapper - whether an earlier assignment removed the wrapper from PATH
 
 @param context - real-Git comparison context
 
 @returns whether the command runs a mutating Git invocation outside the wrapper
 
 @example
 ```ts
 commandMutatesRealGit(command, false, context);
 ```
 */
function commandMutatesRealGit(
  command: PowerShellCommand,
  searchPathExcludesWrapper: boolean,
  context: NonNullable<Awaited<ReturnType<typeof realGitGuardContextOf>>>,
): boolean {
  return wordsMutateRealGitOutsideWrapper({
    words: command.words.map(function valueOf(word,): string {
      return word.value;
    },),
    searchPathExcludesWrapper,
    context,
  },);
}

//endregion Command facts

//region Checks

/**
 Reads every script file a PowerShell command names as `<name>.ps1`.
 
 @param commands - commands whose words are inspected
 
 @param cwd - working folder relative paths resolve against
 
 @param homeFolder - account home folder for collapse comparison
 
 @param unreadReasons - reason list unread script text appends to
 
 @returns findings from script files in command order
 
 @example
 ```ts
 await scriptFileFindings({ commands, cwd: '/repo', homeFolder: '/home/me', unreadReasons: [] });
 ```
 */
async function scriptFileFindings({
  commands,
  cwd,
  homeFolder,
  unreadReasons,
}: {
  readonly commands: readonly PowerShellCommand[];
  readonly cwd: string;
  readonly homeFolder: string;
  readonly unreadReasons: string[];
},): Promise<readonly LiteralRmPathFinding[]> {
  /**
   Script paths already read, so one file is read once.
   */
  const readPaths = new Set<string>();
  /**
   Findings from every script file read.
   */
  const findings: LiteralRmPathFinding[] = [];
  for (const command of commands) {
    /**
     First command word, which names the program or script.
     */
    const first = command.words.at(0,);
    if (first === undefined)
      continue;
    /**
     Lowercase first word value.
     */
    const firstLower = first.value.toLowerCase();
    /**
     Program name after its last path separator, lowercased.
     */
    const program = powerShellProgramName(first.value,);
    /**
     Script words this command runs.
     */
    const scriptWords: PowerShellWordToken[] = [];
    if (firstLower.endsWith('.ps1',)) {
      scriptWords.push(first,);
    }
    else if ((firstLower === '.') && (command.words[1] !== undefined)) {
      scriptWords.push(command.words[1],);
    }
    else if ((program === 'pwsh') || (program === 'pwsh.exe')
      || (program === 'powershell') || (program === 'powershell.exe')) {
      for (let index = 1; index < command.words.length; index += 1) {
        /**
         Argument word inspected for the -File option.
         */
        const argument = command.words[index];
        if (argument === undefined)
          break;
        /**
         Lowercase option or value text.
         */
        const lower = argument.value.toLowerCase();
        if ((lower === '-file') || (lower === '-f') || (lower === '--file')) {
          /**
           Script path following the -File option.
           */
          const value = command.words[index + 1];
          if (value !== undefined)
            scriptWords.push(value,);
          break;
        }
      }
    }
    for (const word of scriptWords) {
      if (word.expands) {
        unreadReasons.push('a script file path is computed at run time',);
        continue;
      }
      if (!word.value.toLowerCase()
        .endsWith('.ps1',))
        continue;
      /**
       Absolute path the word names from the working folder.
       */
      const path = resolve(
        cwd,
        word.value,
      );
      if (readPaths.has(path,))
        continue;
      readPaths.add(path,);
      /**
       Guard-bounded read of the script file.
       */
      const read = await readGuardFileText({ path, },);
      if (read.outcome !== 'read-whole')
        continue;
      /**
       PowerShell read of the script text.
       */
      const script = readPowerShellCommands({ source: read.text, },);
      for (const reason of script.unreadReasons)
        unreadReasons.push(`script ${path}: ${reason}`,);
      /**
       Commands the script read.
       */
      const scriptCommands = script.events
        .flatMap(function commandOf(event,): readonly PowerShellCommand[] {
          return event.kind === 'command' ? [event.command,] : [];
        },);
      findings.push(...findPowerShellDeletionFindings({
        commands: scriptCommands,
        homeFolder,
        file: path,
      },),);
    }
  }
  return findings;
}

/**
 Checks a PowerShell call against the shared shell guard checks.
 
 @param command - PowerShell command text from the tool input
 
 @param cwd - working folder of the call
 
 @param homeFolder - account home folder, defaulting to this process's
 
 @param realGitBasenames - executable names identifying real Git, for fixtures
 
 @param realGitDirectories - folders holding real Git, for fixtures
 
 @returns first violation in check order and every unread reason
 
 @example
 ```ts
 await checkPowerShellCommand({ command: 'Remove-Item $target', cwd: '/repo' });
 ```
 */
export async function checkPowerShellCommand({
  command,
  cwd,
  homeFolder = homedir(),
  realGitBasenames,
  realGitDirectories,
}: {
  readonly command: string;
  readonly cwd: string;
  readonly homeFolder?: string;
  readonly realGitBasenames?: readonly string[];
  readonly realGitDirectories?: readonly string[];
},): Promise<PowerShellCommandCheck> {
  /**
   Parsed PowerShell source.
   */
  const source = readPowerShellCommands({ source: command, },);
  /**
   Command events in walk order.
   */
  const commands = source.events
    .flatMap(function commandOf(event,): readonly PowerShellCommand[] {
      return event.kind === 'command' ? [event.command,] : [];
    },);
  /**
   Unread reasons collected from the source and any script files it names.
   */
  const unreadReasons = [...source.unreadReasons,];
  if (commands.some(commandInvokesBunTest,))
    return {
      violation: { kind: 'bun-test', },
      unreadReasons,
    };
  if (commands.some(commandWaitsOnProcessName,))
    return {
      violation: { kind: 'process-name-wait', },
      unreadReasons,
    };
  /**
   Real-Git comparison context when this host resolves one.
   */
  const gitContext = realGitBasenames === undefined && realGitDirectories === undefined
    ? await realGitGuardContextOf({},)
    : await realGitGuardContextOf({
      ...(realGitBasenames === undefined ? {} : { realGitBasenames, }),
      ...(realGitDirectories === undefined ? {} : { realGitDirectories, }),
    },);
  if (gitContext !== undefined) {
    /**
     Search-path state carried from event to event.
     */
    const pathState = {
      excludesWrapper: false,
    };
    for (const event of source.events) {
      if (event.kind === 'path-assignment') {
        if (isEnvPathVariable(event.assignment.variable,)
          && searchPathNamesRealGitDirectory({
            value: pathAssignmentLiteralText(event.assignment.valueWords,),
            realGitDirectories: gitContext.realGitDirectories,
          },)) {
          pathState.excludesWrapper = true;
        }
        continue;
      }
      if (commandMutatesRealGit(event.command, pathState.excludesWrapper, gitContext,))
        return {
          violation: { kind: 'real-git-mutation', },
          unreadReasons,
        };
      /**
       Bash scripts this command hands to another shell.
       */
      const shellPayloads = shellScriptPayloads({
        words: event.command.words.map(function valueOf(word,): string {
          return word.value;
        },),
      },);
      for (const payload of shellPayloads) {
        if (await invokesMutatingGitThroughRealGitPath({
          command: payload,
          ...(realGitBasenames === undefined ? {} : { realGitBasenames, }),
          ...(realGitDirectories === undefined ? {} : { realGitDirectories, }),
        },))
          return {
            violation: { kind: 'real-git-mutation', },
            unreadReasons,
          };
      }
    }
  }
  /**
   Findings from command text, script files it names, and Bash scripts it hands to another shell.
   */
  const findings = [
    ...findPowerShellDeletionFindings({
      commands,
      homeFolder,
    },),
    ...(await scriptFileFindings({
      commands,
      cwd,
      homeFolder,
      unreadReasons,
    },)),
  ];
  for (const command of commands) {
    /**
     Bash scripts this command hands to another shell.
     */
    const shellPayloads = shellScriptPayloads({
      words: command.words.map(function valueOf(word,): string {
        return word.value;
      },),
    },);
    for (const payload of shellPayloads) {
      findings.push(...(await findLiteralRmPathsInCommand({
        command: payload,
        cwd,
        homeFolder,
      },)),);
    }
  }
  if (findings.length > 0) {
    return {
      violation: {
        kind: 'literal-rm-path',
        findings,
      },
      unreadReasons,
    };
  }
  return { unreadReasons, };
}

//endregion Checks
