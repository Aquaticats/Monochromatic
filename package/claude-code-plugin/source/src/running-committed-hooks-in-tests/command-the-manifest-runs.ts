/**
 Which command a plugin's `.claude-plugin/plugin.json` runs for one event.

 @module
 */

import type { HookInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import type { ReadonlyDeep, } from 'type-fest';

/**
 One entry of a manifest's hook list for an event.
 */
type ManifestHookEntry = {
  readonly matcher?: string;
  readonly hooks: readonly {
    readonly command: string;
  }[];
};

/**
 The part of a plugin manifest these tests read.
 */
type PluginManifest = {
  readonly hooks?: Readonly<Record<string, readonly ManifestHookEntry[]>>;
};

/**
 Thrown when a manifest does not run exactly one command for an event.
 */
export class ManifestCommandCountError extends Error {
  /**
   Builds the error naming the manifest, the event and the commands found.

   @param manifestPath - manifest that was read

   @param eventName - event asked for

   @param commands - commands it runs for that event
   */
  constructor(
    {
      manifestPath,
      eventName,
      commands,
    }: {
      readonly manifestPath: string;
      readonly eventName: string;
      readonly commands: readonly string[];
    },
  ) {
    super(
      `${manifestPath} runs ${String(commands.length,)} commands for this ${eventName} event, not one: ${
        JSON.stringify(commands,)
      }`,
    );
    this.name = 'ManifestCommandCountError';
  }
}

/**
 Characters of a matcher Claude Code reads as a list of exact names.
 */
const EXACT_MATCHER_CHARACTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_|';

/**
 Whether a manifest entry's matcher selects an event.

 Reads only the forms this repository's manifests hold: none, `*`, and exact names separated by `|`
 (https://code.claude.com/docs/en/hooks#matcher-patterns).

 @param matcher - the entry's matcher

 @param subject - tool name of a tool event, or source of a session start

 @returns whether the entry runs for the event

 @throws Error when the matcher is of a form this function does not read

 @example
 ```ts
 matcherSelects({ matcher: 'startup|resume', subject: 'resume', }); // true
 ```
 */
function matcherSelects(
  {
    matcher,
    subject,
  }: {
    readonly matcher: string;
    readonly subject: string;
  },
): boolean {
  if ((matcher === '') || (matcher === '*'))
    return true;
  for (const character of matcher) {
    if (!EXACT_MATCHER_CHARACTERS.includes(character,))
      throw new Error(`matcher ${JSON.stringify(matcher,)} is not a list of exact names, which is all this reads`,);
  }
  return matcher
    .split('|',)
    .includes(subject,);
}

/**
 The field of an event a manifest's matcher is compared with.

 @param event - hook input

 @returns tool name of a tool event, source of a session start, or the empty string

 @example
 ```ts
 matcherSubjectOf(event,); // 'Bash'
 ```
 */
function matcherSubjectOf(event: ReadonlyDeep<HookInput>,): string {
  if ('tool_name' in event)
    return event.tool_name;
  if (event.hook_event_name === 'SessionStart')
    return event.source;
  return '';
}

/**
 Reads the one command a plugin's manifest runs for an event.

 @param pluginRoot - folder of the plugin, holding `.claude-plugin/plugin.json`

 @param event - hook input the command would be given

 @returns the manifest's command, with `${CLAUDE_PLUGIN_ROOT}` still in it for the shell to expand

 @throws {@link ManifestCommandCountError} when the manifest runs no command or several for this event

 @example
 ```ts
 await commandTheManifestRuns({ pluginRoot, event, }); // '${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs'
 ```
 */
export async function commandTheManifestRuns(
  {
    pluginRoot,
    event,
  }: {
    readonly pluginRoot: string;
    readonly event: ReadonlyDeep<HookInput>;
  },
): Promise<string> {
  /**
   The plugin's manifest file.
   */
  const manifestPath = join(
    pluginRoot,
    '.claude-plugin',
    'plugin.json',
  );
  /**
   What the manifest says.
   */
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the manifest is this repository's own hand-kept file, and a wrong shape fails the test that reads it
  const manifest = JSON.parse(await readFile(
    manifestPath,
    'utf8',
  ),) as PluginManifest;
  /**
   Commands of every entry that selects this event.
   */
  const commands = (manifest.hooks?.[event.hook_event_name] ?? [])
    .filter(function selects(entry,): boolean {
      return matcherSelects({
        matcher: entry.matcher ?? '',
        subject: matcherSubjectOf(event,),
      },);
    },)
    .flatMap(function commandsOf(entry,): readonly string[] {
      return entry
        .hooks
        .map(function commandOf(hook,): string {
          return hook.command;
        },);
    },);
  /**
   The single command, when there is one.
   */
  const [command,] = commands;
  if ((command === undefined) || (commands.length !== 1)) {
    throw new ManifestCommandCountError({
      manifestPath,
      eventName: event.hook_event_name,
      commands,
    },);
  }
  return command;
}
