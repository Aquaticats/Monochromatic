#!/usr/bin/env node
/**
 Puts this plugin first in the extension list of the account's Pi settings, takes it out again, or says where it stands.

 This is the one step a person takes for the window the driver's refresh leaves: a Pi session started by typing `pi` loads the built
 file the last run's start left, unless an extension loaded before that file rebuilds it. `README.md` of this package says what the
 plugin does and what it rests on; this command is how it is installed and undone.

 It writes one thing, the `extensions` array of `~/.pi/agent/settings.json` (or of the folder `PI_CODING_AGENT_DIR` names), and it
 prints no part of that file: a count and a position are the most it says, because the file names this account's own folders.

 `--check` is the default and changes nothing. It exits 0 when the plugin is the first entry, 1 when it is not, and 2 when the settings
 file is there and cannot be read.

 @module
 */

import {
  homedir,
} from 'node:os';
import {
  dirname,
  resolve,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';
import {
  parseArgs,
} from 'node:util';
import {
  extensionsIn,
  isTheFirstExtension,
  positionOf,
  readSettingsOf,
  settingsFolderOf,
  settingsPathIn,
  SettingsFileUnreadableError,
  withTheExtensionFirst,
  withoutTheExtension,
  writeSettingsOf,
} from './the-first-extension-of-the-pi-settings.ts';

//region Constants

/**
 The status a person reads as "the plugin is where it must be".
 */
const WHERE_IT_MUST_BE = 0;

/**
 The status a person reads as "the plugin is not where it must be", which is what a script waits on.
 */
const NOT_WHERE_IT_MUST_BE = 1;

/**
 The status a run leaves when the settings file is there and could not be read, which the error itself explains.
 */
const COULD_NOT_READ = 2;

/**
 What each word of this command does.

 `parseArgs` reads the word without its leading `--`, so the same table names the option it declares.
 */
const WORDS: Readonly<Record<string, 'check' | 'install' | 'remove'>> = {
  '--check': 'check',
  '--install': 'install',
  '--remove': 'remove',
};

//endregion Constants

//region The words of this run

/**
 The parsed words of this run.
 */
const parsed = parseArgs({
  options: {
    check: {
      type: 'boolean',
      default: false,
    },
    install: {
      type: 'boolean',
      default: false,
    },
    remove: {
      type: 'boolean',
      default: false,
    },
  },
  strict: true,
},);

/**
 The words that were given, which is what decides what this run does.
 */
const chosen = Object.keys(WORDS,)
  .filter(function wasGiven(word,) {
    /**
     The name `parseArgs` reads this option under.
     */
    const name = WORDS[word];
    return (name !== undefined) && (parsed.values[name]);
  },);

/**
 This plugin's own folder, which is what the settings entry names.
 */
const pluginFolder = resolve(
  import.meta.dirname,
  '..',
);

//endregion The words of this run

//region The command

/**
 Says a settings file's extension list with this plugin first.

 @param listed - the list as the settings file holds it

 @returns the list with this plugin first

 @example
 ```ts
 const next = withThePluginFirst({ listed, },);
 ```
 */
function withThePluginFirst({ listed, }: { readonly listed: readonly string[]; },): readonly string[] {
  return withTheExtensionFirst({
    extensions: listed,
    path: pluginFolder,
  },);
}

/**
 Says what to write on the standard output, and what status to leave, for one run.

 @param what - which of the three words this run was given

 @param listed - the list as the settings file holds it

 @param settingsPath - the file that list belongs to

 @returns the lines to write and the status to leave

 @example
 ```ts
 const { lines, status } = theAnswerOfAChoice({ what: 'check', listed, settingsPath },);
 ```
 */
function theAnswerOfAChoice({
  what,
  listed,
  settingsPath,
}: {
  readonly what: 'check' | 'install' | 'remove';
  readonly listed: readonly string[];
  readonly settingsPath: string;
},): {
  readonly lines: readonly string[];
  readonly status: number
} {
  if (what === 'install') {
    return {
      lines: [`${settingsPath} now lists ${pluginFolder} first, of ${String(withThePluginFirst({ listed, },)
        .length,)} extension entries.`],
      status: WHERE_IT_MUST_BE,
    };
  }
  if (what === 'remove') {
    return {
      lines: [`${settingsPath} no longer lists ${pluginFolder}, and ${String(withoutTheExtension({
        extensions: listed,
        path: pluginFolder,
      },)
        .length,)} extension entries remain.`],
      status: WHERE_IT_MUST_BE,
    };
  }
  if (isTheFirstExtension({
    extensions: listed,
    path: pluginFolder,
  },)) {
    return {
      lines: [`${pluginFolder} is the first of ${String(listed.length,)} extension entries in ${settingsPath}.`],
      status: WHERE_IT_MUST_BE,
    };
  }
  /**
   Where the plugin stands when it is not first, or a position no list holds when it is nowhere.
   */
  const position = positionOf({
    extensions: listed,
    path: pluginFolder,
  },);
  return {
    lines: [
      position < 0
        ? `${pluginFolder} is not in ${settingsPath}, which lists ${String(listed.length,)} extension entries.`
        : `${pluginFolder} stands at position ${String(position + 1,)} of ${String(listed.length,)} extension entries in ${settingsPath}.`,
      'Pi would import it after every plugin listed before it, so it would rebuild nothing that session loads.',
    ],
    status: NOT_WHERE_IT_MUST_BE,
  };
}

/**
 Reads or writes the settings file as this run was asked to, and says what it did.

 @param what - which of the three words this run was given

 @example
 ```ts
 await changeTheSettings({ what: 'check', },);
 ```
 */
async function changeTheSettings({ what, }: { readonly what: 'check' | 'install' | 'remove'; },): Promise<void> {
  /**
   The folder the environment names, which is empty when it names none.
   */
  const namedFolder = process.env
    .PI_CODING_AGENT_DIR
    ?? '';
  /**
   The folder Pi keeps this account's settings in.
   */
  const folder = settingsFolderOf({
    environment: { PI_CODING_AGENT_DIR: namedFolder, },
    home: homedir(),
  },);
  /**
   The file this run reads, and writes when it was asked to install or remove.
   */
  const settingsPath = settingsPathIn({ folder, },);
  try {
    /**
     What the settings file holds.
     */
    const settings = await readSettingsOf({ settingsPath, },);
    /**
     The extension list it holds.
     */
    const listed = extensionsIn({ settings, },);
    if (what !== 'check') {
      await writeSettingsOf({
        settingsPath,
        settings: {
          ...settings,
          extensions: what === 'install' ? withThePluginFirst({ listed, },) : withoutTheExtension({
            extensions: listed,
            path: pluginFolder,
          },),
        },
      },);
    }
    /**
     What to say and which status to leave.
     */
    const answered = theAnswerOfAChoice({
      what,
      listed,
      settingsPath,
    },);
    process.stdout
      .write(`${answered.lines
        .join('\n',)}\n`,);
    process.exitCode = answered.status;
  }
  catch (error) {
    if (error instanceof SettingsFileUnreadableError) {
      process.stderr
        .write(`${error.message}\n`,);
      process.exitCode = COULD_NOT_READ;
    }
    else {
      throw error;
    }
  }
}

if (chosen.length > 1) {
  process.stderr
    .write(`Give one of ${Object.keys(WORDS,)
      .join(', ',)}, and not ${chosen.join(' with ',)}: this command changes the extension list once per run.\n`,);
  process.exitCode = NOT_WHERE_IT_MUST_BE;
}
else {
  await changeTheSettings({ what: WORDS[chosen[0] ?? '--check'] ?? 'check', },);
}

//endregion The command
