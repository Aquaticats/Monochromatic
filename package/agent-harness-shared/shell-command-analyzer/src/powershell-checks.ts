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

import { isBunTestCommandLine, } from './bun-test-command-line.ts';
import { invokesBunTest, } from './bun-test.ts';
import { unwrapWrappers, } from './command-wrapper-words.ts';
import { lastPathSegment, } from './executable-path-words.ts';
import type { LiteralRmPathFinding, } from './literal-rm-path-finding.ts';
import { findLiteralRmPathsInCommand, } from './literal-rm-paths-in-command.ts';
import {
  findPowerShellDeletionFindings,
} from './powershell-deletion-checks.ts';
import { scriptFileFindings, } from './powershell-script-files.ts';
import type { PowerShellCommand, } from './powershell-command-events.ts';
import type { PowerShellWordToken, } from './powershell-token-types.ts';
import { readPowerShellCommands, } from './powershell-command-reader.ts';
import { waitsOnProcessName, } from './process-name-wait.ts';
import {
  invokesMutatingGitThroughRealGitPath,
  realGitGuardContextOf,
  wordsMutateRealGitOutsideWrapper,
  type RealGitGuardContext,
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
    words: command.words
      .map(function valueOf(word,): string {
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
    const program = wrapped.words
      .at(0,);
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
    .some(function payloadWaits(payload,): boolean {
      return waitsOnProcessName(payload,);
    },);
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
  const bare = (word.value
    .startsWith('${',)
    && word.value
      .endsWith('}',))
    ? word.value
      .slice(
      2,
      (-1),
      )
    : ((word.value
      .startsWith('$',)) ? word.value
        .slice(1,) : word.value);
  return bare.toLowerCase() === 'env:path';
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
function commandMutatesRealGit({
  command,
  searchPathExcludesWrapper,
  context,
}: {
  readonly command: PowerShellCommand;
  readonly searchPathExcludesWrapper: boolean;
  readonly context: RealGitGuardContext;
},): boolean {
  return wordsMutateRealGitOutsideWrapper({
    words: command.words
      .map(function valueOf(word,): string {
        return word.value;
      },),
    searchPathExcludesWrapper,
    context,
  },);
}

//endregion Command facts

//region Checks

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
  const gitContext = (realGitBasenames === undefined) && (realGitDirectories === undefined)
    ? await realGitGuardContextOf({ cwd, },)
    : await realGitGuardContextOf({
      cwd,
      ...(realGitBasenames === undefined ? {} : { realGitBasenames, }),
      ...(realGitDirectories === undefined ? {} : { realGitDirectories, }),
    },);
  if ((typeof gitContext) !== 'symbol') {
    /**
     Search-path state carried from event to event.
     */
    const pathState = {
      excludesWrapper: false,
    };
    /**
     Command snapshots with the search-path state each inherits.
     */
    const snapshots: {
      readonly command: PowerShellCommand;
      readonly searchPathExcludesWrapper: boolean;
    }[] = [];
    for (const event of source.events) {
      if (event.kind === 'path-assignment') {
        if (isEnvPathVariable(event.assignment
          .variable,)
          && searchPathNamesRealGitDirectory({
            value: pathAssignmentLiteralText(event.assignment
              .valueWords,),
            realGitDirectories: gitContext.realGitDirectories,
          },)) {
          pathState.excludesWrapper = true;
        }
        continue;
      }
      snapshots.push({
        command: event.command,
        searchPathExcludesWrapper: pathState.excludesWrapper,
      },);
    }
    for (const snapshot of snapshots) {
      if (commandMutatesRealGit({
        command: snapshot.command,
        searchPathExcludesWrapper: snapshot.searchPathExcludesWrapper,
        context: gitContext,
      },))
        return {
          violation: { kind: 'real-git-mutation', },
          unreadReasons,
        };
    }
    /**
     Bash payload checks started together for every command that hands a script to another shell.
     */
    const payloadChecks = snapshots.flatMap(function payloadChecksOf(snapshot,) {
      return shellScriptPayloads({
        words: snapshot.command
          .words
          .map(function valueOf(word,): string {
            return word.value;
          },),
      },)
        .map(async function checkPayload(payload,): Promise<boolean> {
          return await invokesMutatingGitThroughRealGitPath({
            command: payload,
            cwd,
            ...(realGitBasenames === undefined ? {} : { realGitBasenames, }),
            ...(realGitDirectories === undefined ? {} : { realGitDirectories, }),
          },);
        },);
    },);
    /**
     Whether any Bash script payload mutates real Git outside the wrapper.
     */
    const payloadMutates = await Promise.all(payloadChecks,);
    if (payloadMutates.some(Boolean,))
      return {
        violation: { kind: 'real-git-mutation', },
        unreadReasons,
      };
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
  /**
   Bash payload paths started together for every command that hands a script to another shell.
   */
  const payloadFindings = await Promise.all(commands
    .flatMap(function payloadsOf(sourceCommand,): readonly string[] {
      return shellScriptPayloads({
        words: sourceCommand.words
          .map(function valueOf(word,): string {
            return word.value;
          },),
      },);
    },)
    .map(async function findingsOfPayload(payload,): Promise<readonly LiteralRmPathFinding[]> {
      return await findLiteralRmPathsInCommand({
        command: payload,
        cwd,
        homeFolder,
      },);
    },));
  for (const payloadResult of payloadFindings)
    findings.push(...payloadResult,);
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
