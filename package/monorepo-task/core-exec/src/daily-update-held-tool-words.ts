/**
 The words a held tool is said in: which command held it, its id, the reason the command printed, what the lock keeps
 for it, and what the step did instead of failing.

 The sentences are written for someone who has never read chromapm's README: they name the command, say that a tool's
 lookup failed while every other tool went on, say what the lock keeps for the held tool, and say when the next attempt
 is. A night whose lookups all failed is a sentence of its own, because naming two hundred tools would say less than
 naming the one event.

 @module
 */

import type { HeldTool, } from './daily-update-update-report.ts';

//region Naming the tools

/**
 One tool as a line of its own: its id in backticks and the reason the command printed.

 @param tool - the held tool

 @returns the line, without a newline

 @example
 ```ts
 heldToolLine({ id: 'node', reason: 'no row for that archive', },); // '`node` is held: no row for that archive'
 ```
 */
export function heldToolLine(tool: HeldTool,): string {
  return `\`${tool.id}\` is held: ${tool.reason}`;
}

//endregion Naming the tools

//region The sentences

/**
 Says a step held tools and went on, with one line per tool.

 @param groupName - the group the step belongs to

 @param commandLabel - the command that held them, as the run logs it

 @param tools - the tools it held, in the order its report named them

 @param unread - lines of its report this run could not read

 @returns the lines the owner reads, without a trailing newline

 @example
 ```ts
 const sentence = heldToolsSentence({ groupName: 'repository toolchain', commandLabel: 'pants --no-pantsd run //:chromapm.update', tools, unread: [], },);
 ```
 */
export function heldToolsSentence({
  groupName,
  commandLabel,
  tools,
  unread,
}: {
  readonly groupName: string;
  readonly commandLabel: string;
  readonly tools: readonly HeldTool[];
  readonly unread: readonly string[];
},): string {
  /**
   Whether every tool was held because its install failed rather than because its lookup failed.
   */
  const failedToInstall = (tools.length > 0) && tools.every(function isInstallFailure(tool,) {
    return tool.heldBy === 'install';
  },);
  /**
   The lines the owner reads, in the order that survives a shortened notification.
   */
  const lines = [
    failedToInstall
      ? `${groupName}: \`${commandLabel}\` could not install ${
        tools.length === 1 ? 'one tool' : `${String(tools.length,)} tools`
      }, so the lock went back to the row it held before this night for each of them and every tool that installed kept `
        + 'its new version. The next night tries them again by itself, with nothing to delete.'
      : `${groupName}: \`${commandLabel}\` held ${
        tools.length === 1 ? 'one tool whose lookup failed' : `${String(tools.length,)} tools whose lookups failed`
      }, so the lock keeps the row it already holds for each of them and every other tool is resolved. The next night tries `
        + 'them again by itself, with nothing to delete.',
    ...tools.map(heldToolLine,),
  ];
  if (unread.length > 0) {
    lines.push(
      `${groupName}: \`${commandLabel}\` printed ${
        unread.length === 1 ? 'one line' : `${String(unread.length,)} lines`
      } this update could not read, so this night is not counted clean and ${
        unread.length === 1 ? 'it is' : 'they are'
      } named here whole:`,
      ...unread.map(function indented(line,) {
        return `  ${line}`;
      },),
    );
  }
  return lines.join('\n',);
}

/**
 Says a step whose report named no held tool cannot be read as clean.

 @param groupName - the group the step belongs to

 @param commandLabel - the command whose report it was

 @param unread - lines of its report this run could not read

 @returns the sentence, without a trailing newline

 @example
 ```ts
 const sentence = noHeldToolNamed({ groupName: 'repository toolchain', commandLabel: 'pants --no-pantsd run //:chromapm.update', unread: [], },);
 ```
 */
export function noHeldToolNamed({
  groupName,
  commandLabel,
  unread,
}: {
  readonly groupName: string;
  readonly commandLabel: string;
  readonly unread: readonly string[];
},): string {
  /**
   The lines the owner reads.
   */
  const lines = [
    `${groupName}: \`${commandLabel}\` ended with the status that means a tool was held and its report named no held `
      + 'tool this update could read, so this night is not counted clean and the tools it held are not known: read the '
      + "command's own output in the journal and run `pants --no-pantsd run //:chromapm.update` by hand to see them.",
  ];
  if (unread.length > 0) {
    lines.push(
      `${groupName}: lines of that report this update could not read:`,
      ...unread.map(function indented(line,) {
        return `  ${line}`;
      },),
    );
  }
  return lines.join('\n',);
}

/**
 Says a night is not counted clean because its report held a line this run could not read.

 @param groupName - the group the step belongs to

 @param commandLabel - the command whose report it was

 @param unread - the lines of its report this run could not read

 @returns the sentence, without a trailing newline

 @example
 ```ts
 const sentence = notCleanNight({ groupName: 'repository toolchain', commandLabel: 'pants --no-pantsd run //:chromapm.update', unread, },);
 ```
 */
export function notCleanNight({
  groupName,
  commandLabel,
  unread,
}: {
  readonly groupName: string;
  readonly commandLabel: string;
  readonly unread: readonly string[];
},): string {
  return `${groupName}: \`${commandLabel}\` printed ${
    unread.length === 1 ? 'one line' : `${String(unread.length,)} lines`
  } this update could not read, so this night is not counted clean; the journal names ${
    unread.length === 1 ? 'it' : 'them'
  } whole.`;
}

/**
 Says no tool answered a lookup, so the whole step could not look anything up.

 @param groupName - the group the step belongs to

 @param commandLabel - the command whose lookups all failed

 @param tools - the tools it held, which is every tool of the plan whose request needs a lookup

 @returns the sentence, without a trailing newline

 @example
 ```ts
 const sentence = nothingWasLookedUp({ groupName: 'repository toolchain', commandLabel: 'pants --no-pantsd run //:chromapm.update', tools, },);
 ```
 */
export function nothingWasLookedUp({
  groupName,
  commandLabel,
  tools,
}: {
  readonly groupName: string;
  readonly commandLabel: string;
  readonly tools: readonly HeldTool[];
},): string {
  return `${groupName}: \`${commandLabel}\` held ${
    tools.length === 1 ? 'its one tool whose request needs a lookup' : `all ${String(tools.length,)} tools whose requests need a lookup`
  } and no tool answered a lookup at all, so no tool is named as held here: every lookup failed on one night, which is `
    + 'one event for the step and not a hold of each tool. A night with no network ends exactly this way. No version '
    + 'moved, so nothing of this group was lost by it, and the next night tries the same lookups again.';
}

/**
 Says the install step refused the plan this run's holds left ahead of the lock.

 @param groupName - the group the step belongs to

 @param commandLabel - the command that refused

 @param tools - the tools whose entries the refusal names, which are the tools this night held

 @returns the sentence, without a trailing newline

 @example
 ```ts
 const sentence = installEchoOfTheHold({ groupName: 'repository toolchain', commandLabel: 'pants --no-pantsd run //:chromapm.install', tools, },);
 ```
 */
export function installEchoOfTheHold({
  groupName,
  commandLabel,
  tools,
}: {
  readonly groupName: string;
  readonly commandLabel: string;
  readonly tools: readonly HeldTool[];
},): string {
  return `${groupName}: \`${commandLabel}\` refused because this run held ${
    tools.length === 1 ? 'a tool' : 'tools'
  } whose plan entry the lock keeps no row for, so it wrote and installed nothing and the lock this night wrote lands `
    + 'anyway. `chromapm` never holds a tool in `install` (`package/chromapm/cli/README.md`, "Installing a plan that '
    + 'is ahead of the lock"), so the moved tools are installed on the next night whose lookups of '
    + `${tools.map(function quoted(tool,) {
      return `\`${tool.id}\``;
    },)
      .join(', ',)} succeed.`;
}

//endregion The sentences
