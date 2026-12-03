/**
 The paths one shell command writes, read from its own words with the analyzer this repository ships
 (`@monochromatic-dev/agent-harness-shared-shell-command-analyzer`).

 What counts as a write is named rather than guessed: a redirect that writes a file, the destination of `cp` or `mv`, every operand
 of `tee` and `touch`, the files an in-place `sed` rewrites, and the folder a mutating `git -C` names. Every other word of a command
 is a read, which is why `cat`, `grep`, `git -C <folder> status` and `cp <folder>/x <worktree>/y` are taken as reads of whatever they
 name.

 A relative path is read from the folder the command is in when it reaches that word: the one `cd` the command itself made before it,
 or the folder the session starts in. A `cd` whose word the shell computes leaves that folder unknown, and every relative path after
 it is left unjudged rather than read from a folder this module would have to guess.

 The analyzer reports one record for each simple command, with the words the command spelled, in the order the shell would reach
 them, including the commands inside a command substitution, a subshell and a loop body. A command the parser rejected, a subtree the
 analyzer names rather than walks, a word the shell computes, and a folder a program other than `cd` changes are not read, and
 `README.md` names each of them as what the shell guard still does not refuse.

 @module
 */

import {
  analyzeShellCommand,
  shellWordCarriesExpansion,
  type ShellCommandInfo,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import { mutatesRepository, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/git-subcommand-mutation.ts';
import { absolutePathOfAPiToolPath, } from './refusal-of-a-write-to-the-main-checkout.ts';

//region Constants

/**
 The word that ends a program's options, after which every word is an operand.
 */
const OPTIONS_END = '--';

/**
 The name of the shell builtin that changes the folder every later command of the same command line runs in.
 */
const CHANGE_FOLDER_PROGRAM = 'cd';

/**
 The word `cd` takes to mean the folder the command came from, which no relation of the command line names.
 */
const PREVIOUS_FOLDER_WORD = '-';

/**
 The options whose value is the folder `cp` and `mv` write their operands into.
 */
const TARGET_FOLDER_OPTIONS: readonly string[] = [
  '-t',
  '--target-directory',
];

/**
 The global Git option whose value is the repository every later word of the command runs in.
 */
const GIT_FOLDER_OPTIONS: readonly string[] = ['-C',];

/**
 The programs whose every operand is a path they write.
 */
const PROGRAMS_THAT_WRITE_EVERY_OPERAND: ReadonlySet<string> = new Set([
  'tee',
  'touch',
]);

/**
 The programs whose last operand, or whose target-folder option, is the path they write.
 */
const PROGRAMS_THAT_WRITE_ONE_DESTINATION: ReadonlySet<string> = new Set([
  'cp',
  'mv',
]);

/**
 The option words that mean `sed` rewrites its file operands in place, short of the clustered and suffixed forms the check below
 reads.
 */
const IN_PLACE_OPTION_WORDS: ReadonlySet<string> = new Set([
  '--in-place',
]);

/**
 The prefix of the long in-place option when it carries its own value, as in `--in-place=.bak`.
 */
const IN_PLACE_OPTION_PREFIX = '--in-place=';

/**
 The short in-place option's letter, which a cluster of short options carries among the others and which a suffix of the same word
 may follow, as in `-ni` and `-i.bak`.
 */
const IN_PLACE_LETTER = 'i';

/**
 The separator between the short in-place option and the backup suffix it may carry.
 */
const IN_PLACE_SUFFIX_SEPARATOR = '.';

/**
 The options whose value is the `sed` script, which leave every operand a file the program rewrites.
 */
const SED_SCRIPT_OPTIONS: readonly string[] = [
  '-e',
  '--expression',
  '-f',
  '--file',
];

/**
 The program whose files are rewritten only when it is asked to write them in place.
 */
const SED_PROGRAM = 'sed';

/**
 The program whose `-C` folder holds the repository it changes.
 */
const GIT_PROGRAM = 'git';

//endregion Constants

//region Types

/**
 One path a shell command writes, as the shell reads the word and where the shell would put it.

 The word is the one the analyzer reports, with the quotes the command may have written it in removed, so what the refusal names is a
 path a person can copy. It is built onto the folder the command line has reached at that word, and no symbolic link is read here:
 `given` is what the refusal names, and `absolute` is what the guard resolves and compares.
 */
export type APathAShellCommandWrites = {
  /**
   The word the command wrote, with the quotes removed, exactly as the analyzer reports it.
   */
  readonly given: string;

  /**
   Where the word points when it is built onto the folder the command is in at that point, with nothing resolved.
   */
  readonly absolute: string;
};

//endregion Types

//region Reading one command's words

/**
 Says whether a word is an option rather than an operand.

 @param word - one word of a command

 @returns whether the word is an option

 @example
 ```ts
 const option = isAnOptionWord('-i',);
 ```
 */
function isAnOptionWord(word: string,): boolean {
  return word.startsWith('-',) && (word.length > 1);
}

/**
 Reads the operands of one command's words: every word that is not an option and is not the word that ends them.

 @param words - the words after the program's name

 @returns the operands, in the order the command spelled them

 @example
 ```ts
 const operands = operandsOf(['-a', 'a.ts', 'b.ts',],);
 ```
 */
function operandsOf(words: readonly string[],): readonly string[] {
  /**
   The operands read so far.
   */
  const operands: string[] = [];
  /**
   Whether the word that ends the options has been read.
   */
  let optionsEnded = false;
  for (const word of words) {
    if (!optionsEnded && (word === OPTIONS_END)) {
      optionsEnded = true;
      continue;
    }
    if (!optionsEnded && isAnOptionWord(word,)) {
      continue;
    }
    operands.push(word,);
  }
  return operands;
}

/**
 Reads the value one option carries, in each of the three shapes a command may spell it with: a value in the word after it, a value
 joined to a long option by `=`, and a value joined to a short option by nothing at all.

 @param words - the words after the program's name

 @param names - the options whose value is asked for, short and long

 @returns the value, or nothing when the command gives that option no value

 @example
 ```ts
 const folder = valueOfAnOption({ words: ['-t', '/repo/out', 'a.ts',], names: ['-t', '--target-directory',], });
 ```
 */
function valueOfAnOption({
  words,
  names,
}: {
  readonly words: readonly string[];
  readonly names: readonly string[];
},): string | undefined {
  for (const [index, word,] of words.entries()) {
    for (const name of names) {
      if (word === name) {
        return words[index + 1];
      }
      if (word.startsWith(`${name}=`,)) {
        return word.slice(name.length + 1,);
      }
      if ((!name.startsWith('--',)) && word.startsWith(name,) && (word.length > name.length)) {
        return word.slice(name.length,);
      }
    }
  }
  return undefined;
}

/**
 Reads the program a command runs, without the folders the command spelled its path with.

 @param info - one command of the analyzer's reading

 @returns the program's own name

 @example
 ```ts
 const program = programOf({ info, }); // 'cp' for the command `/usr/bin/cp a.ts b.ts`
 ```
 */
function programOf({ info, }: { readonly info: ShellCommandInfo },): string {
  /**
   Where the last folder separator of the program's word sits.
   */
  const separatorAt = info.name.lastIndexOf('/',);
  return (separatorAt === -1) ? info.name : info.name.slice(separatorAt + 1,);
}

/**
 Says whether `sed` was asked to rewrite its files in place, reading the long option, the short option and the cluster or suffix the
 short one may arrive in.

 @param words - the words after the program's name

 @returns whether the program rewrites its files

 @example
 ```ts
 const inPlace = sedWritesInPlace(['-i.bak', 's/a/b/', 'a.ts',],);
 ```
 */
function sedWritesInPlace(words: readonly string[],): boolean {
  return words.some(function isTheInPlaceOption(word,) {
    if (IN_PLACE_OPTION_WORDS.has(word,)) {
      return true;
    }
    if (word.startsWith(IN_PLACE_OPTION_PREFIX,)) {
      return true;
    }
    if ((!isAnOptionWord(word,)) || word.startsWith('--',)) {
      return false;
    }
    /**
     The option's letters, with any backup suffix the word carries dropped.
     */
    const letters = word.slice(1,)
      .split(IN_PLACE_SUFFIX_SEPARATOR,)[0] ?? '';
    return letters.includes(IN_PLACE_LETTER,);
  },);
}

/**
 Reads the paths a `sed` that rewrites its files in place writes.

 The script is the first operand unless the command gave it with `-e`, `--expression`, `-f` or `--file`, so a word that carries an
 `=` or a `/` of its own before the files is the script and not a file.

 @param words - the words after the program's name

 @returns the file operands, in the order the command spelled them

 @example
 ```ts
 const files = sedWrites(['-i', 's/a/b/', 'a.ts',],);
 ```
 */
function sedWrites(words: readonly string[],): readonly string[] {
  if (!sedWritesInPlace(words,)) {
    return [];
  }
  /**
   Every operand of the command.
   */
  const operands = operandsOf(words,);
  /**
   Whether the script came as the value of an option rather than as the first operand.
   */
  const scriptCameAsAnOption = words.some(function isAScriptOption(word,) {
    return SED_SCRIPT_OPTIONS.some(function isThatOption(name,) {
      return (word === name) || word.startsWith(`${name}=`,);
    },);
  },);
  return scriptCameAsAnOption ? operands : operands.slice(1,);
}

/**
 Reads the path `cp`, `mv`, `tee` or `touch` writes, each program with the words its own spelling gives it.

 @param info - one command of the analyzer's reading

 @returns the paths the command writes, in the order the command spelled them

 @example
 ```ts
 const writes = writesOfAWriter({ info, });
 ```
 */
function writesOfAWriter({ info, }: { readonly info: ShellCommandInfo },): readonly string[] {
  /**
   The command's program, without the folders the command spelled its path with.
   */
  const program = programOf({ info, },);
  if (PROGRAMS_THAT_WRITE_EVERY_OPERAND.has(program,)) {
    return operandsOf(info.args,);
  }
  if (PROGRAMS_THAT_WRITE_ONE_DESTINATION.has(program,)) {
    /**
     The folder the command was told to write into, which replaces the last operand it would otherwise write.
     */
    const targetFolder = valueOfAnOption({
      words: info.args,
      names: TARGET_FOLDER_OPTIONS,
    },);
    if (targetFolder !== undefined) {
      return [targetFolder,];
    }
    /**
     Every operand the command named, whose last one is what it writes.
     */
    const operands = operandsOf(info.args,);
    return operands.slice(-1,);
  }
  if (program === SED_PROGRAM) {
    return sedWrites(info.args,);
  }
  return [];
}

/**
 Reads the folder a `git -C` names, when the same command would change the repository there.

 A `git -C <folder> status`, a `git -C <folder> log` and a `git -C <folder> diff` read that repository and are taken as reads; every
 subcommand the analyzer cannot prove reads only is taken as a write, which is the analyzer's own answer for it
 (`mutatesRepository` in `src/git-subcommand-mutation.ts`).

 @param info - one command of the analyzer's reading

 @returns the folder the command changes, or nothing when the command changes none

 @example
 ```ts
 const folder = gitWrites(['-C', '/repo', 'commit', '-m', 'x',],);
 ```
 */
function gitWrites({ info, }: { readonly info: ShellCommandInfo },): readonly string[] {
  if (programOf({ info, },) !== GIT_PROGRAM) {
    return [];
  }
  if (!mutatesRepository(info.args,)) {
    return [];
  }
  /**
   The folder the command was told to run in.
   */
  const folder = valueOfAnOption({
    words: info.args,
    names: GIT_FOLDER_OPTIONS,
  },);
  return (folder === undefined) ? [] : [folder,];
}

//endregion Reading one command's words

//region Reading the command line

/**
 Reads where the command line's folder stands after one command of it.

 Only `cd` changes it, and only when the guard can read its one operand. A `cd` the shell computes, a `cd -`, a `cd` with more words
 than a folder, and a `cd` that runs before the folder is known all leave the folder unknown, which the caller reads as "do not judge
 a relative path after this".

 @param info - one command of the analyzer's reading

 @param folder - the folder the command line has reached, or nothing when it is unknown

 @returns the folder after this command

 @example
 ```ts
 const after = folderAfterAChangeInto({ info, folder: '/repo/pi-a', });
 ```
 */
function folderAfterAChangeInto({
  info,
  folder,
  home,
}: {
  readonly info: ShellCommandInfo;
  readonly folder: string | undefined;
  readonly home: string;
},): string | undefined {
  if (programOf({ info, },) !== CHANGE_FOLDER_PROGRAM) {
    return folder;
  }
  /**
   The operands of the change.
   */
  const operands = operandsOf(info.args,);
  /**
   The folder the command changes into, which is the one word the builtin takes.
   */
  const [into,] = operands;
  if ((operands.length !== 1) || (into === undefined)) {
    return undefined;
  }
  if ((into === PREVIOUS_FOLDER_WORD) || shellWordCarriesExpansion(into,)) {
    return undefined;
  }
  if (folder === undefined) {
    return undefined;
  }
  return absolutePathOfAPiToolPath({
    given: into,
    cwd: folder,
    home,
  },);
}

/**
 Builds one written word onto the folder the command is in, or answers nothing when the guard cannot read the word or does not know
 the folder.

 @param word - the word the command wrote

 @param folder - the folder the command is in at that word, or nothing when it is unknown

 @param home - the home folder a `~` path names

 @returns the path, or nothing when this word is left unjudged

 @example
 ```ts
 const path = absolutePathWritten({ word: '../x.ts', folder: '/repo/pi-a', home: '/home/a', });
 ```
 */
function absolutePathWritten({
  word,
  folder,
  home,
}: {
  readonly word: string;
  readonly folder: string | undefined;
  readonly home: string;
},): string | undefined {
  // A word the shell computes at run time names no path a guard can compare, which the analyzer's own `carriesExpansion` check says.
  if (shellWordCarriesExpansion(word,)) {
    return undefined;
  }
  if (folder === undefined) {
    return undefined;
  }
  return absolutePathOfAPiToolPath({
    given: word,
    cwd: folder,
    home,
  },);
}

/**
 Reads every path one shell command writes, in the order the shell would reach them.

 @param command - the shell command, as the model wrote it

 @param cwd - the folder the command runs in, which is the session's own

 @param home - the home folder a `~` path names

 @returns the paths the command writes, each with the word that spelled it

 @example
 ```ts
 const writes = pathsAShellCommandWrites({ command: 'cp a.ts /repo/b.ts', cwd: '/repo/pi-a', home: '/home/a', });
 ```
 */
export function pathsAShellCommandWrites({
  command,
  cwd,
  home,
}: {
  readonly command: string;
  readonly cwd: string;
  readonly home: string;
},): readonly APathAShellCommandWrites[] {
  /**
   The analyzer's reading of the command.
   */
  const analysis = analyzeShellCommand(command,);
  // A command the parser rejected is one whose words no guard can read, and `README.md` names it as what the shell guard still does
  // not refuse.
  if (!analysis.parsed) {
    return [];
  }
  /**
   The folder the command line has reached: the session's own, or nothing once a change the guard cannot read has run.
   */
  let folder: string | undefined = cwd;
  /**
   Every path read so far, in the order the shell would reach each word.
   */
  const writes: APathAShellCommandWrites[] = [];
  for (const info of analysis.commands) {
    /**
     The words this command writes, before the folder it is in is built onto them.
     */
    const words: readonly string[] = [
      ...info.redirects.flatMap(function targetOf(redirect,) {
        return (redirect.writesFile && (redirect.target !== undefined)) ? [redirect.target,] : [];
      },),
      ...writesOfAWriter({ info, },),
      ...gitWrites({ info, },),
    ];
    for (const word of words) {
      /**
       The path this word writes, or nothing when it is left unjudged.
       */
      const absolute = absolutePathWritten({
        word,
        folder,
        home,
      },);
      if (absolute !== undefined) {
        writes.push({
          given: word,
          absolute,
        },);
      }
    }
    folder = folderAfterAChangeInto({
      info,
      folder,
      home,
    },);
  }
  return writes;
}

//endregion Reading the command line
