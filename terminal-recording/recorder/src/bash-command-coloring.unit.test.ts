/**
 Tests for coloring typed commands in a finished bash recording.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BASH_COMMAND_COLORS,
  bashCommandPartsOf,
  colorTypedBashCommands,
  finishedCastText,
  type BashCommandPart,
  type BashCommandPartsReader,
  type CastEvent,
  type ScenarioStep,
} from '../dist/final/node/index.mjs';

/**
 Names the first word of a command and each word that starts with a hyphen,
 which is all these tests need of the real program.
 */
const readParts: BashCommandPartsReader = async (commands,) =>
  commands.map((command,) => {
    const parts: BashCommandPart[] = [];
    let start = 0;
    for (const word of command.replaceAll('\n', ' ',).split(' ',)) {
      const end = start + word.length;
      if ((word !== '') && ((start === 0) || word.startsWith('-',)))
        parts.push({ start, end, kind: start === 0 ? 'command' : 'option', },);
      start = end + 1;
    }
    return parts;
  },);

/**
 Wraps text in the color of a kind of part, one character at a time.
 */
function colored(
  text: string,
  kind: keyof typeof BASH_COMMAND_COLORS,
): string {
  return Array.from(text,)
    .map((character,) => `\u001B[${BASH_COMMAND_COLORS[kind]}m${character}\u001B[0m`)
    .join('',);
}

/**
 Output events that follow each other without a pause.
 */
function outputs(texts: readonly string[],): readonly CastEvent[] {
  return texts.map((data,) => ({ time: 0, code: 'o', data, }));
}

/**
 Steps that type each line and press Enter.
 */
function typing(lines: readonly string[],): readonly ScenarioStep[] {
  return lines.map((text,) => ({ kind: 'type', text, }));
}

/**
 Text of colored events as one.
 */
async function coloredText({ events, steps, }: {
  readonly events: readonly CastEvent[];
  readonly steps: readonly ScenarioStep[];
},): Promise<string> {
  const result = await colorTypedBashCommands({ events, steps, readParts, },);
  return result.map(({ data, },) => data).join('',);
}

await describe({
  name: colorTypedBashCommands.name,
  children: [
    it({
      name: 'colors each typed character where it was echoed and nothing in the prompt or the output',
      fn: async () => {
        expect(await coloredText({
          events: outputs(['\u001B[?2004hls$ ', 'l', 's', ' -a', '\r\n\u001B[?2004l\r', 'ls -a\r\n',],),
          steps: typing(['ls -a',],),
        },),).toBe(
          `\u001B[?2004hls$ ${colored('ls', 'command',)} ${colored('-a', 'option',)}\r\n\u001B[?2004l\rls -a\r\n`,
        );
      },
    },),
    it({
      name: 'passes over what a prompt program paints elsewhere while a command is typed',
      fn: async () => {
        const painted = '\u001B7\u001B[1A\r\u001B[Kmain [+]\u001B8';
        expect(await coloredText({
          events: outputs(['\u001B[?2004h> ', 'l', painted, 's', '\r\n\u001B[?2004l\r',],),
          steps: typing(['ls',],),
        },),).toBe(
          `\u001B[?2004h> ${colored('l', 'command',)}${painted}${colored('s', 'command',)}\r\n\u001B[?2004l\r`,
        );
      },
    },),
    it({
      name: 'keeps coloring past the edge of the screen',
      fn: async () => {
        expect(await coloredText({
          events: outputs(['\u001B[?2004h> ls -', ' \ra', '\r\n\u001B[?2004l\r',],),
          steps: typing(['ls -a',],),
        },),).toBe(
          `\u001B[?2004h> ${colored('ls', 'command',)} ${colored('-', 'option',)} \r${colored('a', 'option',)}\r\n\u001B[?2004l\r`,
        );
      },
    },),
    it({
      name: 'reads a command typed over two lines as one',
      fn: async () => {
        expect(await coloredText({
          events: outputs([
            '\u001B[?2004h$ tool \\\r\n\u001B[?2004l\r',
            '\u001B[?2004h> run -v\r\n\u001B[?2004l\r',
          ],),
          steps: typing(['tool \\', 'run -v',],),
        },),).toBe(
          `\u001B[?2004h$ ${colored('tool', 'command',)} \\\r\n\u001B[?2004l\r`
            + `\u001B[?2004h> run ${colored('-v', 'option',)}\r\n\u001B[?2004l\r`,
        );
      },
    },),
    it({
      name: 'does not take an answer typed into a program for the end of a command',
      fn: async () => {
        expect(await coloredText({
          events: outputs(['\u001B[?2004h> notify\r\n\u001B[?2004l\r',],),
          steps: typing(['y', 'notify',],),
        },),).toBe(`\u001B[?2004h> ${colored('notify', 'command',)}\r\n\u001B[?2004l\r`,);
      },
    },),
    it({
      name: 'colors the typed line and the one a program puts in its place, each by its own words',
      fn: async () => {
        const prompt = '~  \u001B[1mba\u001B[0m ❯ ';
        expect(await coloredText({
          events: outputs([
            `\u001B[?2004h${prompt}`,
            'sort a',
            '\r\u001B[K\r',
            'you typed: sort a\r\n',
            `${prompt}sort --sort a\r\n\u001B[?2004l\r`,
            `\u001B[?2004h${prompt}ls -a\r\n\u001B[?2004l\r`,
          ],),
          steps: typing(['sort a', 'ls -a',],),
        },),).toBe([
          `\u001B[?2004h${prompt}${colored('sort', 'command',)} a\r\u001B[K\ryou typed: sort a\r\n`,
          `${prompt}${colored('sort', 'command',)} ${colored('--sort', 'option',)} a\r\n\u001B[?2004l\r`,
          `\u001B[?2004h${prompt}${colored('ls', 'command',)} ${colored('-a', 'option',)}\r\n\u001B[?2004l\r`,
        ].join('',),);
      },
    },),
    it({
      name: 'colors a line recalled and edited with Backspace as it stands in the end',
      fn: async () => {
        expect(await coloredText({
          events: outputs([
            '\u001B[?2004hba ❯ ',
            'cat -x bc',
            '\b\u001B[K\b\u001B[K',
            'd',
            '\r\n\u001B[?2004l\r',
          ],),
          steps: typing(['d',],),
        },),).toBe(
          `\u001B[?2004hba ❯ ${colored('cat', 'command',)} ${colored('-x', 'option',)} bc\b\u001B[K\b\u001B[Kd\r\n\u001B[?2004l\r`,
        );
      },
    },),
    it({
      name: 'colors a line whose middle was changed',
      fn: async () => {
        expect(await coloredText({
          events: outputs(['\u001B[?2004hba ❯ ', 'ls a', '\b', '-a', '\b', '\r\n\u001B[?2004l\r',],),
          steps: typing(['ls a',],),
        },),).toBe(
          `\u001B[?2004hba ❯ ${colored('ls', 'command',)} a\b${colored('-a', 'option',)}\b\r\n\u001B[?2004l\r`,
        );
      },
    },),
    it({
      name: 'leaves a line the scenario did not type and colors the next one',
      fn: async () => {
        expect(await coloredText({
          events: outputs([
            '\u001B[?2004h> recalled\r\n\u001B[?2004l\r',
            '\u001B[?2004h> ls\r\n\u001B[?2004l\r',
          ],),
          steps: typing(['ls',],),
        },),).toBe(
          `\u001B[?2004h> recalled\r\n\u001B[?2004l\r\u001B[?2004h> ${colored('ls', 'command',)}\r\n\u001B[?2004l\r`,
        );
      },
    },),
    it({
      name: 'colors characters of several code units whole',
      fn: async () => {
        expect(await coloredText({
          events: outputs(['\u001B[?2004h> 🎵 -🎵\r\n\u001B[?2004l\r',],),
          steps: typing(['🎵 -🎵',],),
        },),).toContain(colored('🎵', 'command',),);
      },
    },),
  ],
},);

/**
 Cast of one typed command as asciinema writes it.
 */
const CAST_TEXT = [
  '{"version":3,"term":{"cols":80,"rows":24}}',
  String.raw`[0.100, "o", "\u001b[?2004h> "]`,
  '[0.040, "o", "ls"]',
  String.raw`[0.000, "o", "\r\n\u001b[?2004l\r"]`,
  '[0.000, "x", "0"]',
  '',
].join('\n',);

await describe({
  name: finishedCastText.name,
  children: [
    it({
      name: 'changes only the typed text of a bash cast and keeps each time as written',
      fn: async () => {
        expect(await finishedCastText({
          castText: CAST_TEXT,
          scenario: { name: 'a', title: 'A', steps: typing(['ls',],), },
          readBashCommandParts: readParts,
        },),).toBe(CAST_TEXT.replace(
          '"ls"',
          () => JSON.stringify(colored('ls', 'command',),),
        ),);
      },
    },),
    it({
      name: 'leaves a cast of another shell as it is and asks nothing about it',
      fn: async () => {
        expect(await finishedCastText({
          castText: CAST_TEXT,
          scenario: { name: 'a', title: 'A', shell: 'zsh', steps: typing(['ls',],), },
          readBashCommandParts: async () => {
            throw new Error('another shell must not be asked about',);
          },
        },),).toBe(CAST_TEXT,);
      },
    },),
  ],
},);

await describe({
  name: bashCommandPartsOf.name,
  children: [
    it({
      name: 'reads the parts of each command',
      fn: async () => {
        expect(bashCommandPartsOf({
          output: '[[{"start":0,"end":2,"kind":"command"}],[]]\n',
          count: 2,
        },),).toStrictEqual([[{ start: 0, end: 2, kind: 'command', },], [],],);
      },
    },),
    it({
      name: 'refuses another count, another shape and a kind without a color, naming the build',
      fn: async () => {
        for (const output of ['[]', '{}', '[1]', '[[{"start":0,"end":2,"kind":"other"}]]', '[[{"start":"0"}]]',]) {
          expect(() => bashCommandPartsOf({ output, count: 1, },)).toThrow('bash-command-colors',);
        }
      },
    },),
  ],
},);
