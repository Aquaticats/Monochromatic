/**
 The device side of the Android capture: every command the run sends one emulator through `adb`, and the reader for the
 app's accessibility tree.

 Each call names the device explicitly, carries the private adb server's port, and runs with the private `HOME` that
 server's console token lives in, so a capture never speaks to another run's emulator or to the phone on the desk.
 The server's own port and `HOME` come from `emulator.ts`, which starts the server.

 @example
 ```ts
 import { adbShell, uiNodes, } from './driver.ts';

 (await uiNodes({ target, },)).filter(function isSettings(node,) { return node.description === 'Settings'; },).length;
 ```

 @packageDocumentation
 */

import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import type { PixelRect, } from './insets.ts';

/**
 Milliseconds after which one adb call is killed. A `screencap` of a 2076 by 2152 display and a `uiautomator dump` both
 take a second or two; a boot wait asks again rather than waiting longer.
 */
export const ADB_TIMEOUT_MS = 60_000;

/**
 How many times a dump that produced no file is tried before the read fails.
 */
export const UI_DUMP_ATTEMPTS = 5;

/**
 Milliseconds between two dump attempts, so an app still drawing gets a fresh look.
 */
export const UI_DUMP_RETRY_MS = 500;

/**
 Which device a command is sent to, and through which server.
 */
export type AdbTarget = {
  /**
   The `adb` program, from the SDK the repository's toolchain provisions.
   */
  readonly adbPath: string;
  /**
   The `HOME` the adb server was started with, which holds the console token that `adb emu` needs.
   */
  readonly home: string;
  /**
   The port of the private adb server this run started.
   */
  readonly serverPort: number;
  /**
   The emulator's serial, as `adb devices` prints it.
   */
  readonly serial: string;
};

/**
 One node of the app's accessibility tree: its text, its description, the widget class it belongs to, and where it sits.
 */
export type UiNode = {
  /**
   The widget class the platform prints, such as `android.widget.EditText`, which is how a text field is told apart from
   a row that happens to show the same string.
   */
  readonly className: string;
  readonly description: string;
  readonly rect: PixelRect;
  readonly text: string;
};

/**
 The `<node ...>` elements of the accessibility dump, which the app itself writes for a screen reader.

 Regex rather than an XML parser because the dump is one flat list of attributes the app controls, and the module reads
 only three of them; the pattern runs over a dump of a few hundred KB with no nested quantifier.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- a flat attribute list, three fields read, one pass over a few hundred KB
const NODE_PATTERN = /<node [^>]*>/gu;

/**
 The `text` attribute of a node.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one literal attribute of a node element, read in one pass.
const TEXT_PATTERN = /\stext="(?<value>[^"]*)"/u;

/**
 The `content-desc` attribute of a node.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one literal attribute of a node element, read in one pass.
const DESCRIPTION_PATTERN = /\scontent-desc="(?<value>[^"]*)"/u;

/**
 The `class` attribute of a node: the widget class the platform printed for it.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one literal attribute of a node element, read in one pass.
const CLASS_PATTERN = /\sclass="(?<value>[^"]*)"/u;

/**
 The `bounds` attribute of a node: `[left,top][right,bottom]`.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- the platform's own fixed shape for four numbers
const BOUNDS_PATTERN = /\sbounds="\[(?<left>-?\d+),(?<top>-?\d+)\]\[(?<right>-?\d+),(?<bottom>-?\d+)\]"/u;

/**
 The XML entities the dump escapes text with, and what each stands for.
 */
const XML_ENTITIES: Readonly<Record<string, string>> = {
  '&amp;': '&',
  '&apos;': '\'',
  '&gt;': '>',
  '&lt;': '<',
  '&quot;': '"',
};

/**
 Runs one adb command and returns what it printed.

 @param target - which device, and through which server

 @param args - the words after the adb program's own name, with the serial already first

 @param timeoutMs - how long the call may take

 @returns the exit status and both streams

 @example
 ```ts
 await adbRun({ target, args: ['shell', 'getprop', 'sys.boot_completed'], timeoutMs: ADB_TIMEOUT_MS, },);
 ```
 */
export function adbRun(
  {
    target,
    args,
    timeoutMs = ADB_TIMEOUT_MS,
  }: {
    readonly args: readonly string[];
    readonly target: AdbTarget;
    readonly timeoutMs?: number;
  },
): Promise<{
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string
}> {
  return runCommand({
    command: target.adbPath,
    args: [
      '-s',
      target.serial,
      ...args,
    ],
    timeoutMs,
    env: {
      ANDROID_ADB_SERVER_PORT: String(target.serverPort,),
      HOME: target.home,
    },
  },);
}

/**
 Runs one adb shell command and returns its output.

 @param target - which device

 @param args - the shell command's words

 @param timeoutMs - how long the call may take

 @returns what the command printed, trimmed

 @throws CheckFailureError when the command exits nonzero

 @example
 ```ts
 await adbShell({ target, args: ['dumpsys', 'window'], },);
 ```
 */
export async function adbShell(
  {
    target,
    args,
    timeoutMs = ADB_TIMEOUT_MS,
  }: {
    readonly args: readonly string[];
    readonly target: AdbTarget;
    readonly timeoutMs?: number;
  },
): Promise<string> {
  /**
   What the command printed and how it ended.
   */
  const answer = await adbRun({
    target,
    args: [
      'shell',
      ...args,
    ],
    timeoutMs,
  },);
  if (answer.status !== 0)
    throw new CheckFailureError(
      `adb shell ${args.join(' ',)} failed with status ${String(answer.status,)}: ${answer.stderr}`,
    );
  return answer.stdout
    .trim();
}

/**
 Runs one emulator console command through the adb host program and returns what it printed.

 `adb emu` is the host's own route to the console port: `adb shell emu` asks the guest's shell for a program called
 `emu`, which no system image has. The call is checked, because the console answers `KO` and a nonzero status when it
 refuses a command.

 @param target - which device, and through which server

 @param args - the console command's words, such as `posture 2`

 @returns what the console printed

 @throws CheckFailureError when the console refuses the command

 @example
 ```ts
 await adbEmu({ target, args: ['posture', '2'], },);
 ```
 */
export async function adbEmu(
  {
    target,
    args,
  }: {
    readonly args: readonly string[];
    readonly target: AdbTarget;
  },
): Promise<string> {
  /**
   What the console printed and how the call ended.
   */
  const answer = await adbRun({
    target,
    args: [
      'emu',
      ...args,
    ],
  },);
  /**
   What the console printed, trimmed.
   */
  const printed = answer.stdout
    .trim()
    .concat(answer.stderr
      .trim(),);
  if (answer.status !== 0)
    throw new CheckFailureError(
      `adb emu ${args.join(' ',)} failed with status ${String(answer.status,)}: ${printed}`,
    );
  return printed;
}

/**
 Replaces the XML entities the dump escapes its text with.

 @param text - the attribute value as the dump printed it

 @returns the text the app shows

 @example
 ```ts
 unescape('Don&apos;t allow',); // "Don't allow"
 ```
 */
function unescape(text: string,): string {
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- the five entities the dump writes, one pass over a short value
  return text.replaceAll(
    /&(?:amp|apos|gt|lt|quot);/gu,
    function entity(match,) {
      return XML_ENTITIES[match] ?? match;
    },
  );
}

/**
 Reads the accessibility tree of the app on screen.

 The dump is written on the device and read back through `exec-out cat`, so a busy sdcard never turns into a partial
 file, and its nodes are parsed from the text the app itself publishes to a screen reader.

 @param target - which device

 @returns every node that names a text or a description, in the dump's order

 @throws CheckFailureError when the dump holds no node, which means the app drew nothing readable

 @example
 ```ts
 (await uiNodes({ target, },)).length;
 ```
 */
export async function uiNodes({ target, }: { readonly target: AdbTarget },): Promise<readonly UiNode[]> {
  /**
   Where the dump is written on the device.
   */
  const dumpPath = '/sdcard/readme-gallery-ui.xml';
  for (let attempt = 1; attempt <= UI_DUMP_ATTEMPTS; attempt += 1) {
    /**
     What the dump command printed, which says whether it wrote the file at all.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- a failed dump is tried again after a short wait
    const dump = await adbShell({
      target,
      args: [
        'uiautomator',
        'dump',
        dumpPath,
      ],
    },);
    if ((!dump.includes('dumped to:')) || (!dump.includes(dumpPath))) {
      if (attempt === UI_DUMP_ATTEMPTS)
        throw new CheckFailureError(`uiautomator dump could not write ${dumpPath}: ${dump}`,);
      // oxlint-disable-next-line eslint/no-await-in-loop -- wait before the next attempt
      await wait(UI_DUMP_RETRY_MS,);
      continue;
    }
    /**
     The dump's own text.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the read belongs to this attempt
    const xml = await adbShell({
      target,
      args: [
        'cat',
        dumpPath,
      ],
    },);
    /**
     Every node the dump names.
     */
    const nodes: UiNode[] = [];
    for (const element of xml.matchAll(NODE_PATTERN,)) {
      /**
       The element's own text.
       */
      const text = unescape(TEXT_PATTERN.exec(element[0],)
        ?.groups
        ?.value
        ?? '',);
      /**
       The element's own description, which is what a screen reader announces for an icon button.
       */
      const description = unescape(DESCRIPTION_PATTERN.exec(element[0],)
        ?.groups
        ?.value
        ?? '',);
      /**
       The widget class the element belongs to.
       */
      const className = CLASS_PATTERN.exec(element[0],)
        ?.groups
        ?.value
        ?? '';
      /**
       Where the element sits.
       */
      const bounds = BOUNDS_PATTERN.exec(element[0],)
        ?.groups;
      if (((text === '') && (description === '')) || (bounds === undefined))
        continue;
      nodes.push({
        className,
        description,
        rect: {
          bottom: Number(bounds.bottom,),
          left: Number(bounds.left,),
          right: Number(bounds.right,),
          top: Number(bounds.top,),
        },
        text,
      });
    }
    if (nodes.length > 0)
      return nodes;
    if (attempt === UI_DUMP_ATTEMPTS)
      throw new CheckFailureError('the accessibility dump held no node with a text or a description',);
    // oxlint-disable-next-line eslint/no-await-in-loop -- wait before the next attempt
    await wait(UI_DUMP_RETRY_MS,);
  }
  throw new CheckFailureError('the accessibility dump ran no attempt',);
}

/**
 The path of the `adb` program of the SDK the repository's toolchain provisions.

 @returns the path, or `adb` when the SDK is not named in the environment

 @example
 ```ts
 adbPath(); // '~/Android/Sdk/platform-tools/adb'
 ```
 */
export function adbPath(): string {
  /**
   The SDK root the toolchain exports.
   */
  const sdk = process.env
    .ANDROID_HOME
    ?? process.env
      .ANDROID_SDK_ROOT;
  if (sdk === undefined)
    return 'adb';
  return join(
    sdk,
    'platform-tools',
    'adb',
  );
}
