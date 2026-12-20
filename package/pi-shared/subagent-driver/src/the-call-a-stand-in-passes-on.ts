/**
 The shell this run's guard leaves in front of the real tool, and the words it puts there: the one program of the guard that becomes
 `systemctl` or `systemd-run`, so a call it lets through keeps the words and the descriptors its caller gave it.

 The shell names the link it was reached by, and the call's words after that name, so the entry reads one shape of command line from
 this shell and another from a link that starts it directly; `the-call-a-stand-in-was-given.ts` reads both, so neither can lose a
 call's first word to a position.

 Why a shell and not the guard's own Node entry, measured on 2026-11-30:

 - a word that is not UTF-8 cannot be kept in a Node process: `process.argv` turns every byte the text cannot hold into U+FFFD, and
   `process.execve` refuses a `Buffer` (`ERR_INVALID_ARG_VALUE`) and encodes a lone surrogate as U+FFFD, so a run's `printf '%s\0'
   '\xff\xfe'` reached through a stand-in as `\xef\xbf\xbd\xef\xbf\xbd`;
 - touching any of Node's three `node:process` streams puts every inherited pipe into non-blocking mode, which the file-status flags
   carry on the open file description the caller shares, so a program that became the tool read its standard input with `EAGAIN` and
   wrote `cat: -: Resource temporarily unavailable`.

 Both are properties of `execve` from a Node process and neither can be undone from inside one, but a shell keeps a call's words as the
 bytes the kernel gave it and keeps its own descriptors untouched as long as it never hands them to another program. So the guard's
 decision is a child's, whose three standard descriptors are private, and this shell is what becomes the real tool.

 @module
 */

import {
  chmod,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Constants

/**
 The script's name inside the guard's folder, which says what it does to a reader who knows only `git push`: it passes the call on,
 and it changes nothing about it.
 */
export const PASSES_THE_CALL_ON_SCRIPT_NAME = 'passes-the-call-on-unchanged.sh';

/**
 The mode the script is written with: this account may read and run it, and no other account may do either.
 */
const SCRIPT_MODE = 0o700;

//endregion Constants

//region The words the shell reads

/**
 Quotes one text so that a shell reads it back as exactly those bytes: everything between two single quotes, with each single quote
 of the text closed, escaped and reopened.

 A `$`, a backtick, a space, a line feed and a backslash all stand literally between single quotes, so nothing here depends on the
 text being a path this repository expected.

 @param text - the text a shell is to read back unchanged

 @returns the text as one shell word

 @example
 ```ts
 const word = quotedForTheShell(`/a folder/it's here/system-manager-guard-of-a-run.ts`);
 ```
 */
function quotedForTheShell(text: string,): string {
  /**
   The quote the shell reads as a delimiter, written once so that the two uses below cannot drift apart.
   */
  const singleQuote = String.raw`'`;
  /**
   One single quote of a quoted word's own: the word is closed, the quote is escaped, and the word is opened again, which is the four
   characters a shell reads as one quote.
   */
  const anEscapedQuote = String.raw`'\''`;
  return [
    singleQuote,
    text.replaceAll(
      singleQuote,
      anEscapedQuote,
    ),
    singleQuote,
  ].join('',);
}

//endregion The words the shell reads

//region The script

/**
 Writes the script this run's guard's links point at: what it is, why it is a shell, and the one place the guard's entry is named.

 The entry is the only thing baked in, because this run's own copy of the guard lives in this run's folder and nowhere else: a shell
 that searched for it would be a shell that could be pointed at another run's copy.

 @param entry - the guard's entry, which the shell runs to ask what the call comes to

 @returns the script's whole text, ready to be written and run

 @example
 ```ts
 const script = passesTheCallOnScript({ entry: '/runs/copy-route-4/stand-ins-for-the-system-manager/the-guards-source/system-manager-guard-of-a-run.ts' });
 ```
 */
export function passesTheCallOnScript({ entry, }: { readonly entry: string },): string {
  return `#!/bin/sh
# What: the program this run reaches as \`systemctl\`, as \`systemd-run\`, and as each of the four names that only end this machine.
# It asks the guard what the call comes to, refuses it with the guard's own sentence when the guard says so, and otherwise becomes
# the real tool itself.
# Why: a call's words must reach the real tool as the bytes its caller gave them, and its three standard descriptors must be the ones
# its caller set, and a program written in Node can keep neither: \`process.argv\` cannot hold a byte that is not UTF-8,
# \`process.execve\` takes only text, and reaching one \`node:process\` stream puts every inherited pipe into non-blocking mode. A
# shell keeps both, so the guard's decision is a child's, with three private descriptors, and this shell is what becomes the tool.
# Written by arming-the-stand-ins-of-a-run-from-the-copy-in-its-folder.ts on every start of a run; there is nothing here to edit.

# What the guard answers, as the lines of its standard output when its status is 0: the real tool's path, and then the words to
# put in front of this call's own words, one per line, when it has any to put there. Any other status is a refusal, and the same
# lines carry the sentence a run reads.
#
# The words this call was given are \`"\${@}"\` and stay so: the tool is handed them as they are, and the guard's own words, where
# there are any, stand in front of them. The tool's \`argv[0]\` becomes its own path rather than the name the call used, because a
# POSIX shell cannot set \`argv[0]\`, and neither tool reads it for what it does: \`systemctl --version\` answers the same through
# either name.
answered=$(${quotedForTheShell(entry,)} "\${0}" "\${@}" </dev/null 2>/dev/null)
status=$?
newline='
'
realTool=\${answered%%"\${newline}"*}
inFront=\${answered#"\${realTool}"}
case "\${inFront}" in
  "\${newline}"*) inFront=\${inFront#"\${newline}"} ;;
esac

if [ "\${status}" -eq 0 ]; then
  if [ -z "\${answered}" ]; then
    printf '%s\\n' "the guard of this run answered a call to \${0##*/} with status 0 and named no tool to become" >&2
    exit 1
  fi
  # The tool is read before the shell becomes it, because a shell whose \`exec\` fails ends with the shell's own status and its own
  # words, and a run that is told the tool could not be run learns more from this sentence than from either. A directory named as the
  # tool is not a program, and neither is a path this run may not run.
  if [ ! -f "\${realTool}" ] || [ ! -x "\${realTool}" ]; then
    printf '%s\\n' "the guard of this run found the real tool at \${realTool} and could not become it: that path is not a program this account may run" >&2
    exit 1
  fi
  if [ -z "\${inFront}" ]; then
    exec "\${realTool}" "\${@}"
  fi
  first=\${inFront%%"\${newline}"*}
  afterFirst=\${inFront#"\${first}"}
  if [ "\${afterFirst}" = "\${inFront}" ]; then
    exec "\${realTool}" "\${first}" "\${@}"
  fi
  second=\${afterFirst#"\${newline}"}
  if [ -z "\${second}" ]; then
    exec "\${realTool}" "\${first}" "\${@}"
  fi
  second=\${second%%"\${newline}"*}
  exec "\${realTool}" "\${first}" "\${second}" "\${@}"
fi

if [ -z "\${answered}" ]; then
  printf '%s\\n' "the guard of this run answered a call to \${0##*/} with status \${status} and said nothing about why" >&2
  exit "\${status}"
fi
printf '%s\\n' "\${answered}" >&2
exit "\${status}"
`;
}

//endregion The script

//region Writing it

/**
 Writes the script into the folder of links this run's guard puts first on its `PATH`.

 The file is written rather than linked to, because the entry it names is this run's own copy of the guard, and a run's folder is the
 one place that answer can be written down. A start that runs twice over one run folder writes the same text again.

 @param folder - the guard's folder, which the caller has already made

 @param entry - the guard's entry, which the shell runs to ask what the call comes to

 @returns the script's own path, which every link of the folder points at

 @throws Error when the file cannot be written, because a link with nothing behind it would refuse every call it was given

 @example
 ```ts
 const script = await writeThePassesTheCallOnScript({ folder: '/run/stand-ins-for-the-system-manager', entry });
 ```
 */
export async function writeThePassesTheCallOnScript({
  folder,
  entry,
}: {
  readonly folder: string;
  readonly entry: string;
},): Promise<string> {
  /**
   The script's own path inside the guard's folder.
   */
  const path = join(
    folder,
    PASSES_THE_CALL_ON_SCRIPT_NAME,
  );
  await writeFile(
    path,
    passesTheCallOnScript({ entry, },),
    { mode: SCRIPT_MODE, },
  );
  // `writeFile` keeps the mode of a file that is already there, so the mode is stated every time rather than only when it is new.
  await chmod(
    path,
    SCRIPT_MODE,
  );
  return path;
}

//endregion Writing it
