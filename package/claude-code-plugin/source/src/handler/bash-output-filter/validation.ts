/**
 Command validation predicates for Bash output filter hook.
 
 @module
 */

import {
  analyzeShellCommand,
  type ShellCommandAnalysis,
  type ShellCommandInfo,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';

//region Allowlist

/**
 Non-alphanumeric characters that are still safe as a command's leading char.
 */
const ALLOW_LEADING_PUNCT = '_/.~"\'-';

/**
 Whether character is ASCII alphanumeric.
 
 @param c - one-character string to inspect
 
 @returns whether character is alphanumeric
 
 @example
 ```ts
 isAlphaNum('a');
 ```
 */
function isAlphaNum(c: string,): boolean {
  return ((c >= 'A') && (c <= 'Z'))
    || ((c >= 'a') && (c <= 'z'))
    || ((c >= '0') && (c <= '9'));
}

/**
 Whether `command` starts with an allowlisted leading character.
 
 @param command - full Bash command string
 
 @returns whether leading char is allowlisted
 
 @example
 ```ts
 startsWithSafeChar('git status');
 ```
 */
function startsWithSafeChar(command: string,): boolean {
  if (command.length === 0)
    return false;
  /**
   Leading char to test against allow-list set.
   */
  const c = command.charAt(0,);
  return isAlphaNum(c,)
    || ALLOW_LEADING_PUNCT.includes(c,);
}

/**
 Whether command looks like normal text command whose output can be filtered.
 
 @param command - full Bash command string from tool input
 
 @returns `true` if command matches allowlist predicate
 
 @example
 ```ts
 isAllowed('git status');
 ```
 */
function isAllowed(command: string,): boolean {
  return startsWithSafeChar(command,);
}

//endregion Allowlist

//region Denylist helpers

/**
 Binary-handling tools whose output the filter would mangle.
 */
const BINARY_TOOL_NAMES: ReadonlySet<string> = new Set([
  'xxd',
  'hexdump',
  'od',
  'base64',
  'tar',
  'gzip',
  'gunzip',
  'zip',
  'unzip',
  'bzip2',
  'xz',
  'zstd',
],);

/**
 Detachment wrapper utilities that take child off controlling terminal.
 */
const DETACH_WRAPPER_NAMES: ReadonlySet<string> = new Set([
  'nohup',
  'setsid',
],);

/**
 Container runtimes whose `exec` and `run` subcommands may attach TTY.
 */
const CONTAINER_RUNTIMES: ReadonlySet<string> = new Set([
  'docker',
  'podman',
],);

/**
 Container subcommands that accept TTY flags.
 */
const CONTAINER_TTY_SUBCOMMANDS: ReadonlySet<string> = new Set([
  'exec',
  'run',
],);

/**
 Shell builtins that change shell state in ways filter cannot follow.
 */
const STATE_BUILTIN_NAMES: ReadonlySet<string> = new Set([
  'cd',
  'pushd',
  'popd',
  'export',
  'unset',
  'source',
  '.',
],);

/**
 Whether token is short CLI flag containing `i` or `t`.
 
 @param token - parsed command argument
 
 @returns whether token is TTY-style short flag
 
 @example
 ```ts
 isTtyFlag('-it');
 ```
 */
function isTtyFlag(token: string,): boolean {
  if ((!token.startsWith('-',)) || (token.startsWith('--',)))
    return false;
  /**
   Flag body after leading dash.
   */
  const body = token.slice(1,);
  if (body.length === 0)
    return false;
  for (const c of body) {
    if ((c < 'a') || (c > 'z'))
      return false;
  }
  return body.includes('i',)
    || body.includes('t',);
}

/**
 Whether parsed command invokes container runtime with TTY flag.
 
 @param command - parsed command info
 
 @returns whether command attaches container TTY
 
 @example
 ```ts
 commandHasTtyContainerInvoke(command);
 ```
 */
function commandHasTtyContainerInvoke(command: ShellCommandInfo,): boolean {
  if (!CONTAINER_RUNTIMES.has(command.name,))
    return false;
  /**
   Container subcommand after runtime name.
   */
  const subcommand = command.args[0]
    ?? '';
  if (!CONTAINER_TTY_SUBCOMMANDS.has(subcommand,))
    return false;
  return command.args
    .slice(1,)
    .some(function argIsTtyFlag(arg,): boolean {
      return isTtyFlag(arg,);
    },);
}

/**
 Whether parsed command has output file redirect.
 
 @param command - parsed command info
 
 @returns whether command writes to redirected file target
 
 @example
 ```ts
 commandHasOutputRedirect(command);
 ```
 */
function commandHasOutputRedirect(command: ShellCommandInfo,): boolean {
  return command.redirects
    .some(function redirectWritesFile(redirect,): boolean {
      return redirect.writesFile;
    },);
}

/**
 Whether parsed command invokes `bun build` directly.
 
 @param command - parsed command info
 
 @returns whether command is `bun build`
 
 @example
 ```ts
 commandIsBunBuild(command);
 ```
 */
function commandIsBunBuild(command: ShellCommandInfo,): boolean {
  return (command.name === 'bun')
    && (command.args[0] === 'build');
}

/**
 Whether parsed command invokes a state-changing builtin.
 
 @param command - parsed command info
 
 @returns whether command changes shell state
 
 @example
 ```ts
 commandIsStateBuiltin(command);
 ```
 */
function commandIsStateBuiltin(command: ShellCommandInfo,): boolean {
  return STATE_BUILTIN_NAMES.has(command.name,);
}

/**
 Whether parsed command invokes a binary-handling tool.
 
 @param command - parsed command info
 
 @returns whether command output should stay as it is
 
 @example
 ```ts
 commandIsBinaryTool(command);
 ```
 */
function commandIsBinaryTool(command: ShellCommandInfo,): boolean {
  return BINARY_TOOL_NAMES.has(command.name,);
}

/**
 Whether parsed command invokes a detachment wrapper.
 
 @param command - parsed command info
 
 @returns whether command detaches from terminal
 
 @example
 ```ts
 commandIsDetachWrapper(command);
 ```
 */
function commandIsDetachWrapper(command: ShellCommandInfo,): boolean {
  return DETACH_WRAPPER_NAMES.has(command.name,);
}

//endregion Denylist helpers

//region Public denylist

/**
 Whether parsed analysis has any command-level skip reason.
 
 @param analysis - parsed command analysis
 
 @returns whether the output should stay as it is
 
 @example
 ```ts
 analysisHasCommandSkip(analysis);
 ```
 */
function analysisHasCommandSkip(analysis: ShellCommandAnalysis,): boolean {
  return analysis.commands
    .some(function commandShouldSkip(command,): boolean {
      return commandIsBinaryTool(command,)
        || commandHasOutputRedirect(command,)
        || commandIsDetachWrapper(command,)
        || commandHasTtyContainerInvoke(command,)
        || commandIsBunBuild(command,)
        || commandIsStateBuiltin(command,)
        || (command.name === 'eval');
    },);
}

/**
 Whether the output of a command should stay as it is.

 Redirects, substitutions and `eval` are the ways our instructions give to read an output unfiltered.
 
 @param command - full Bash command string from tool input
 
 @returns `true` if command matches any denylist predicate
 
 @example
 ```ts
 shouldSkip('xxd file.bin');
 ```
 */
function shouldSkip(command: string,): boolean {
  /**
   Parsed shell command analysis from shared analyzer.
   */
  const analysis = analyzeShellCommand(command,);
  if (!analysis.parsed)
    return true;

  /**
   Parser node kinds the analyzer has no visitor for; any entry leaves the command list unproven.
   */
  const { notUnderstoodNodeKinds, } = analysis;
  if (notUnderstoodNodeKinds.length > 0)
    return true;

  return analysis.hasBackground
    || analysis.hasCommandSubstitution
    || analysis.hasProcessSubstitution
    || analysis.hasHeredoc
    || analysisHasCommandSkip(analysis,);
}

//endregion Public denylist

export {
  isAllowed,
  shouldSkip,
};
