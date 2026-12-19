/**
 Guards the secret launcher every printed guest-driver command carries: `env-local-json exec --keys ... -- node`.

 What:  two cases read every guest driver beside this file and the driver page (`e2e/README.md`), and name each line that
        prints `node e2e/<driver>-guest.ts` without the `env-local-json exec --keys` launcher in front of it.
 Why:   the provider names a rented machine's driver needs (`OVH_APPLICATION_KEY` and the rest) reach a program of this
        repository through the encrypted store rather than through a shell's environment, so a bare `node e2e/<driver>-guest.ts`
        reaches no credential at all. A page or a driver that prints such a command
        hands its reader a command that cannot reach a rented machine at all
        (`doc/the-step-22-drivers-log-reader-on-each-backend-2026-12-07.md`, "The driver's run on the rented backend").
 Why each planted case: a reading that only ever saw the passing folder could pass on a folder where it read no file, so
        the planted cases give it a driver whose usage line is bare (it must be named), one whose usage line carries the
        prefix (it must not), and a page whose fenced block is bare beside one whose prose only mentions the bare word (it
        must name the fenced one alone).
 */
import {
  mkdtempDisposable,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  basename,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { GUEST_BACKEND_ENV_VAR, } from '../bin/mvm-guest-backend.ts';

/**
 The folder the guest drivers and the driver page live in, which is this file's own.
 */
const thisFolder = import.meta.dirname;

/**
 The name every guest driver of this package carries, after its own name.
 */
const guestDriverSuffix = '-guest.ts';

/**
 The page a round reads before it starts a driver by hand.
 */
const driverPageName = 'README.md';

/**
 The secret launcher and keys every printed driver command carries in front of `node`.
 */
const secretLauncherWords = 'env-local-json exec --keys OVH_ENDPOINT,OVH_APPLICATION_KEY,OVH_APPLICATION_SECRET,OVH_CONSUMER_KEY,MVM_OVH_PROJECT_ID -- node';

/**
 The word that names a driver command, which no bare `node` may print without {@link secretLauncherWords}.
 */
const driverWord = 'node e2e/';

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 One line that prints a command someone runs, and where it stands.

 @param where - the file and line the command stands at, as `<path>:<line>`
 @param command - the line's own text, without the indentation a fenced block may carry
 */
type PrintedCommand = {
  /**
   The file and line the command stands at, so a failure names where to fix it.
   */
  readonly where: string;
  /**
   The command the line prints.
   */
  readonly command: string;
};

/**
 One scratch folder holding the files a planted case reads, removed however the case ends.
 */
type APrintedCommandFixture = AsyncDisposable & {
  /** Absolute path of the scratch folder. */
  readonly path: string;
};

/**
 One scratch folder holding the given files, made under the place every agent run keeps its scratch.

 @param files - each file's name and its whole text

 @returns the folder, which is removed when the case ends

 @throws Error when the folder or one of its files cannot be written
 */
async function commandFixture({ files }: {
  readonly files: Readonly<Record<string, string>>;
},): Promise<APrintedCommandFixture> {
  const folder = await mkdtempDisposable(join(scratchParent, 'guest-driver-commands-',),);
  await Promise.all(Object.entries(files,).map(async function writesOne([name, text,],) {
    await writeFile(join(folder.path, name,), text, 'utf8',);
  },),);
  return folder;
}

/**
 The lines of one file's leading block comment, which is where a driver prints its own usage.

 A driver's own words before its first declaration are one TSDoc block, so the reading stops at the comment's closing
 mark and leaves the code below alone: a driver that starts a program named `node` is doing work, not printing a
 command.

 @param text - the file's whole text

 @returns the comment's lines with the file line each stands on, in order
 */
function headerCommentLinesOf({ text }: { readonly text: string; },): readonly { readonly line: number; readonly text: string }[] {
  /**
   The lines read so far, with the file line each stands on.
   */
  const lines: { readonly line: number; readonly text: string }[] = [];
  /**
   Whether the reading has reached the comment and not yet its end.
   */
  let inside = false;
  for (const [index, line,] of text.split('\n',).entries()) {
    if (!inside) {
      if (!line.trimStart()
        .startsWith('/**'))
        continue;
      inside = true;
    }
    lines.push({ line: index + 1, text: line, },);
    if (line.includes('*/',))
      break;
  }
  return lines;
}

/**
 Every driver command one driver's own usage text prints.

 @param text - the file's whole text

 @param where - the file's path, which each command is named by

 @returns one entry per printed driver command, with the line it stands at
 */
function driverCommandsOf({ text, where }: {
  readonly text: string;
  readonly where: string;
},): readonly PrintedCommand[] {
  /**
   The commands this driver prints, in the order its comment holds them.
   */
  const commands: PrintedCommand[] = [];
  /**
   The driver's own comment lines, which are where its usage stands.
   */
  const lines = headerCommentLinesOf({ text, },);
  for (const { line, text: commentLine, } of lines) {
    if (!commentLine.includes(driverWord,))
      continue;
    commands.push({
      where: `${where}:${String(line,)}`,
      command: commentLine.trim(),
    },);
  }
  return commands;
}

/**
 Every driver command one page prints inside a fenced code block.

 Prose is left alone because a page may name a command while explaining what it costs: a fenced block is what a reader
 copies and runs, so a block is what must carry the prefix.

 @param text - the page's whole text

 @param where - the page's path, which each command is named by

 @returns one entry per printed driver command, with the line it stands at
 */
function pageCommandsOf({ text, where }: {
  readonly text: string;
  readonly where: string;
},): readonly PrintedCommand[] {
  /**
   The commands the page prints, in the order its blocks hold them.
   */
  const commands: PrintedCommand[] = [];
  /**
   Whether the reading is inside a fenced block.
   */
  let insideFence = false;
  for (const [index, line,] of text.split('\n',).entries()) {
    if (line.trimStart()
      .startsWith('```')) {
      insideFence = !insideFence;
      continue;
    }
    if (!insideFence)
      continue;
    if (!line.includes(driverWord,))
      continue;
    commands.push({
      where: `${where}:${String(index + 1,)}`,
      command: line.trim(),
    },);
  }
  return commands;
}

/**
 The printed commands that reach no provider, which are the ones that print a bare `node`.

 @param commands - every printed driver command a reading found

 @returns the commands that carry no {@link secretLauncherWords}
 */
function commandsWithoutSecretLauncher({ commands, }: {
  readonly commands: readonly PrintedCommand[];
},): readonly PrintedCommand[] {
  return commands.filter(function reachesNoProvider(printed: PrintedCommand,): boolean {
    return !printed.command.includes(secretLauncherWords,);
  },);
}

/**
 Every guest driver file of one folder, in the order the folder lists them.

 @param folder - the folder holding the drivers

 @returns each driver's name, its base name kept for the failure's sake
 */
async function guestDriverNamesIn({ folder, }: { readonly folder: string; },): Promise<readonly string[]> {
  return (await readdir(folder,))
    .filter(function isADriver(name: string,): boolean {
      return name.endsWith(guestDriverSuffix,);
    },)
    .toSorted();
}

/**
 Every driver command the guest drivers of one folder print, and the commands the page beside them prints.

 @param folder - the folder holding the drivers and their page

 @param pageName - the page's name inside that folder

 @returns one entry per printed command, in the order the reading found them
 */
async function commandsPrintedIn({ folder, pageName }: {
  readonly folder: string;
  readonly pageName: string;
},): Promise<readonly PrintedCommand[]> {
  /**
   One reading per driver of the folder.
   */
  const drivers = await Promise.all(
    (await guestDriverNamesIn({ folder, },)).map(async function readsOne(name: string,) {
      return driverCommandsOf({
        text: await readFile(join(folder, name,), 'utf8',),
        where: name,
      },);
    },),
  );
  /**
   The page's own blocks, which a reader copies and runs.
   */
  const page = pageCommandsOf({
    text: await readFile(join(folder, pageName,), 'utf8',),
    where: basename(pageName,),
  },);
  return [
    ...drivers.flat(),
    ...page,
  ];
}

await describe({
  name: 'guest-driver-commands-name-env-local-json',
  children: [
    it({
      name: 'reads every guest driver of this folder, so an empty reading cannot pass for a page that names none',
      fn: async () => {
        /**
         Every command this folder's drivers and page print.
         */
        const printed = await commandsPrintedIn({ folder: thisFolder, pageName: driverPageName, },);
        /**
         Every guest driver file this folder holds, which its own usage line stands in.
         */
        const drivers = await guestDriverNamesIn({ folder: thisFolder, },);
        // The reading must see the drivers' own usage lines, which is one per driver that prints one at all.
        expect(printed.length,).toBeGreaterThanOrEqual(drivers.length,);
        expect(printed.some(function namesAKnownDriver(command: PrintedCommand,): boolean {
          return command.command.includes('node e2e/forced-act-guest.ts',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'names no driver command of this folder, or of its page, that a bare node would refuse',
      fn: async () => {
        /**
         The printed commands that reach no provider.
         */
        const bare = commandsWithoutSecretLauncher({
          commands: await commandsPrintedIn({ folder: thisFolder, pageName: driverPageName, },),
        },);
        expect(bare.map(function saysWhere(printed: PrintedCommand,): string {
          return `${printed.where} ${printed.command}`;
        },),).toEqual([],);
      },
    },),
    it({
      name: 'names a planted driver whose usage line is bare, which is what the passing folder cannot show',
      fn: async () => {
        await using fixture = await commandFixture({
          files: {
            'a-guest.ts': '#!/usr/bin/env node\n/**\n Usage: node e2e/a-guest.ts <create|destroy>\n */\n',
            'b-guest.ts': '#!/usr/bin/env node\n/**\n Usage: env-local-json exec --keys OVH_ENDPOINT,OVH_APPLICATION_KEY,OVH_APPLICATION_SECRET,OVH_CONSUMER_KEY,MVM_OVH_PROJECT_ID -- node e2e/b-guest.ts <create|destroy>\n */\n',
            [driverPageName]: '',
          },
        },);
        expect(commandsWithoutSecretLauncher({
          commands: await commandsPrintedIn({ folder: fixture.path, pageName: driverPageName, },),
        },),).toEqual([
          {
            where: 'a-guest.ts:3',
            command: 'Usage: node e2e/a-guest.ts <create|destroy>',
          },
        ],);
      },
    },),
    it({
      name: 'names the fenced command of a planted page and leaves a prose mention of the bare word alone',
      fn: async () => {
        await using fixture = await commandFixture({
          files: {
            'c-guest.ts': '',
            [driverPageName]: [
              'A round runs the guest for the whole arm:',
              '',
              '```sh',
              `${GUEST_BACKEND_ENV_VAR}=ovh node e2e/c-guest.ts all --name <guest>`,
              '```',
              '',
              'A bare `node e2e/c-guest.ts` reaches no provider at all.',
              '',
              '```sh',
              `${GUEST_BACKEND_ENV_VAR}=ovh env-local-json exec --keys OVH_ENDPOINT,OVH_APPLICATION_KEY,OVH_APPLICATION_SECRET,OVH_CONSUMER_KEY,MVM_OVH_PROJECT_ID -- node e2e/c-guest.ts all --name <guest>`,
              '```',
              '',
            ].join('\n',),
          },
        },);
        expect(commandsWithoutSecretLauncher({
          commands: await commandsPrintedIn({ folder: fixture.path, pageName: driverPageName, },),
        },),).toEqual([
          {
            where: `${driverPageName}:4`,
            command: `${GUEST_BACKEND_ENV_VAR}=ovh node e2e/c-guest.ts all --name <guest>`,
          },
        ],);
      },
    },),
  ],
},);
