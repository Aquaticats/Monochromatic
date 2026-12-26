/**
 The words of the `post-notification` command, which posts one notification for a shell script or a system unit.

 @module
 */

import { parseArgs, } from 'node:util';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { DesktopNotification, } from './types.ts';

/**
 The options, each with what its value is. The usage text is written from them.
 */
const OPTIONS: Readonly<Record<string, string>> = {
  'app-name': 'name of the program, shown in the header; required',
  'title': 'the bold line; required',
  'body': 'text under the title',
  'app-icon': 'icon name or picture path of the program',
  'channel-name': 'which kind of notification this is, never shown: ASCII letters, digits, ".", "-" and "_"',
  'channel-title': 'words System Settings lists the channel by; required with a channel',
  'channel-description': 'sentence that says what the channel is for; required with a channel',
  'channel-icon': 'icon name System Settings shows beside the channel',
};

/**
 An option's name and what it is about.
 */
type Named<Meaning,> = readonly [
  name: string,
  meaning: Meaning,
];

/**
 The word that asks for the usage text.
 */
const HELP = '--help';

/**
 The part of the usage text that lists the options.
 */
const OPTION_LINES = Object.entries(OPTIONS,)
  .map(function lineOf([name, meaning,]: Named<string>,) {
    return `  --${name}=<text>\n      ${meaning}`;
  },)
  .join('\n',);

/**
 Usage text of the command.
 */
export const POST_NOTIFICATION_USAGE: string = `Usage: node post-notification.ts --app-name=<text> --title=<text> [options]

Posts one desktop notification as the account that runs it, and ends with 0 once the desktop has it.
Write each option as --<name>=<text>, so that a text may start with a hyphen.

${OPTION_LINES}
  ${HELP}
      print this text`;

/**
 The words given to the command are not ones it can work with.

 @example
 ```ts
 throw new PostNotificationUsageError('--title is missing.',);
 ```
 */
export class PostNotificationUsageError extends Error {
  /**
   Name of the class, which the error text starts with.
   */
  override readonly name = 'PostNotificationUsageError';
}

/**
 What the words ask for: the usage text, or a notification.

 @example
 ```ts
 const request: PostNotificationRequest = { asks: 'help', };
 ```
 */
export type PostNotificationRequest =
  | { readonly asks: 'help'; }
    | {
      readonly asks: 'post';
      readonly notification: DesktopNotification;
    };

/**
 Reads the options out of the words.

 @param words - words after the script path

 @returns the text of each option given, by its name

 @throws PostNotificationUsageError when a word is no option of the command, or an option has no text

 @example
 ```ts
 optionTexts(['--title=Done',],);
 ```
 */
function optionTexts(words: readonly string[],): ReadonlyMap<string, string> {
  try {
    /**
     The options as Node reads them.
     */
    const { values, } = parseArgs({
      args: [...words,],
      options: Object.fromEntries(Object.keys(OPTIONS,)
        .map(function textOption(name,) {
          return [
            name,
            { type: 'string', },
          ] as const;
        },),),
    },);
    return new Map(Object.entries(values,)
      .map(function textOf([name, value,]: Named<unknown>,): Named<string> {
        return [
          name,
          String(value,),
        ];
      },),);
  }
  catch (error: unknown) {
    throw new PostNotificationUsageError(
      caughtValueText(error,),
      { cause: error, },
    );
  }
}

/**
 Reads an option the notification cannot do without.

 @param texts - the options given

 @param name - the option

 @returns its text

 @throws PostNotificationUsageError when it is missing or empty

 @example
 ```ts
 requiredText({ texts, name: 'title', },);
 ```
 */
function requiredText({
  texts,
  name,
}: {
  readonly texts: ReadonlyMap<string, string>;
  readonly name: string;
},): string {
  /**
   The text, empty for an option that was not given.
   */
  const given = texts.get(name,) ?? '';
  if (given === '')
    throw new PostNotificationUsageError(`--${name} is missing or empty.`,);
  return given;
}

/**
 Reads what the words ask for.

 @param words - words after the script path

 @returns the notification, or that the usage text is asked for

 @throws PostNotificationUsageError when a word is no option, or a required one is missing

 @example
 ```ts
 readPostNotificationWords(['--app-name=Disk watcher', '--title=The disk reports errors',],);
 ```
 */
export function readPostNotificationWords(words: readonly string[],): PostNotificationRequest {
  if (words.includes(HELP,))
    return { asks: 'help', };
  /**
   The options given.
   */
  const texts = optionTexts(words,);
  /**
   Text under the title.
   */
  const body = texts.get('body',);
  /**
   Icon of the program.
   */
  const appIcon = texts.get('app-icon',);
  /**
   Whether the notification belongs to a channel, which any option of one says.
   */
  const hasChannel = [...texts.keys(),].some(function isAboutTheChannel(name,) {
    return name.startsWith('channel-',);
  },);
  return {
    asks: 'post',
    notification: {
      appName: requiredText({
        texts,
        name: 'app-name',
      },),
      title: requiredText({
        texts,
        name: 'title',
      },),
      ...(body === undefined ? {} : { body, }),
      ...(appIcon === undefined ? {} : { appIcon, }),
      ...(hasChannel
        ? {
          channel: {
            name: requiredText({
              texts,
              name: 'channel-name',
            },),
            title: requiredText({
              texts,
              name: 'channel-title',
            },),
            description: requiredText({
              texts,
              name: 'channel-description',
            },),
            icon: texts.get('channel-icon',) ?? '',
            startsWithoutPopUp: false,
          },
        }
        : {}),
    },
  };
}
