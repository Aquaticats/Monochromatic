/**
 The three reads the count over every remote ref rests on, each turned from the text a program printed into what the count asks of
 it: the machines a listing names, the remote refs a machine's name may stand in, and the refs and the files that hold one name as
 a whole word.

 A machine is never named in a line the count prints: a prefix, a count and the words of a read that failed are all its lines carry.
 A name is kept here only long enough to ask git for it, because a grep needs the name it greps for, and a name the list of a
 listing does not hold is no name to grep for at all.

 Every read is one pass over the text it is given, so the work stays linear in a listing and in a grep's answer of any length,
 as `AGENTS.md` rule `RG2` asks.

 @module
 */

import { prefixOfMachineName, } from './machines-standing-by-prefix.ts';

//region Constants

/**
 The tab `git for-each-ref` puts between a ref's name and the ref it points at when that ref is another one.
 */
const SYMREF_SEPARATOR = '\t';

/**
 The colon `git grep` puts between a ref's name and the path of the file it found the name in.
 */
const REF_AND_PATH_SEPARATOR = ':';

/**
 The space `package/mvm/cli/src/cli.ts` puts between a machine's name and its state, which is the whole of the whitespace a row
 carries: a listing pads a name to a column and writes one space after it.
 */
const NAME_AND_STATE_SEPARATOR = ' ';

//endregion Constants

//region The rows of a text

/**
 The rows of a text that hold anything, in the order they were printed.

 @param shown - what a program printed

 @returns its rows, without the empty ones

 @example
 ```ts
 const rows = rowsOf({ shown: 'a\n\nb\n' });
 ```
 */
function rowsOf({ shown, }: { readonly shown: string },): readonly string[] {
  return shown
    .split('\n',)
    .filter(function holdsSomething(row,) {
      return row.trim() !== '';
    },);
}

//endregion The rows of a text

//region The machines a listing names

/**
 One machine a listing names: the two letters its name begins with, and the label its name is counted by.

 The label is the name the listing prints, which is the name a round gave its machine without the program's own prefix: the
 provider's side carries `mvm-` in front of it, and a whole-word count of the label finds both forms.
 */
export type NamedMachine = {
  /**
   The two letters the machine's name begins with.
   */
  readonly prefix: string;

  /**
   The label the machine's name is counted by.
   */
  readonly name: string;
};

/**
 Reads the label one row of a listing names, which is its first field.

 @param row - one row that holds anything

 @returns the row up to the space that ends its first field, trimmed

 @example
 ```ts
 const label = labelInRow({ row: 'yg-hopper                running  (4 vCPUs, 12 GiB)' });
 ```
 */
function labelInRow({ row, }: { readonly row: string },): string {
  /**
   The row without the spaces a listing may put in front of it.
   */
  const trimmed = row.trim();
  /**
   Where the name ends, which is where the row ends when it carries no state.
   */
  const end = trimmed.indexOf(NAME_AND_STATE_SEPARATOR,);
  return (end === (-1)) ? trimmed : trimmed.slice(
    0,
    end,
  );
}

/**
 Reads the machines a listing of rented machines names, in the listing's order.

 A row of another shape names no machine of a round, which is the same row `standingIn` counts as another shape, so both reads
 agree about how many machines a listing holds.

 @param shown - what the listing program printed on its standard output

 @returns every machine the listing names, each with the two letters of its prefix and the label it is counted by

 @example
 ```ts
 const machines = machinesNamedIn({ shown: 'yg-hopper                running  (4 vCPUs, 12 GiB)\n' });
 ```
 */
export function machinesNamedIn({ shown, }: { readonly shown: string },): readonly NamedMachine[] {
  /**
   The machines found so far, in the listing's order.
   */
  const machines: NamedMachine[] = [];
  for (const row of rowsOf({ shown, },)) {
    /**
     The two letters the row's machine is named with, or nothing for a row of another shape.
     */
    const { prefix, } = prefixOfMachineName({ name: row, },);
    if (prefix === undefined) {
      continue;
    }
    machines.push({
      prefix,
      name: labelInRow({ row, },),
    },);
  }
  return machines;
}

//endregion The machines a listing names

//region The refs a name may stand in

/**
 The remote refs of a checkout, and how many refs of it were left unread.

 A ref that points at another ref is read as the ref it points at, so counting it too would count the same tree twice: a
 checkout's `refs/remotes/origin/HEAD` is one ref in git's own answer and no branch of the remote.
 */
export type RemoteRefs = {
  /**
   The refs a machine's name is counted in, in git's own order.
   */
  readonly names: readonly string[];

  /**
   How many refs pointed at another ref and were therefore not read.
   */
  readonly symbolic: number;
};

/**
 One row of `git for-each-ref`'s answer: the ref it names, and the ref that one points at.
 */
type ARefRow = {
  /**
   The ref's own name.
   */
  readonly name: string;

  /**
   The ref this one points at, empty when it stands for a tree of its own.
   */
  readonly symref: string;
};

/**
 Reads the remote refs of a checkout out of `git for-each-ref`'s answer.

 @param shown - what `git for-each-ref --format=%(refname)%09%(symref) refs/remotes` printed

 @returns every ref that stands for a tree of its own, and how many pointed at another ref

 @example
 ```ts
 const { names, symbolic } = remoteRefsIn({ shown: 'refs/remotes/origin/main\t\nrefs/remotes/origin/HEAD\trefs/remotes/origin/main\n' });
 ```
 */
export function remoteRefsIn({ shown, }: { readonly shown: string },): RemoteRefs {
  /**
   The ref each row names, and the ref that one points at, which is empty when it points at none.
   */
  const rows = rowsOf({ shown, },)
    .map(function fieldsOf(row,): ARefRow {
      /**
       Where the ref this one points at begins, which is where the row ends when it points at none.
       */
      const separator = row.indexOf(SYMREF_SEPARATOR,);
      return {
        name: ((separator === (-1)) ? row : row.slice(
          0,
          separator,
        )).trim(),
        symref: (separator === (-1)) ? '' : row.slice(separator + SYMREF_SEPARATOR.length,)
          .trim(),
      };
    },)
    .filter(function namesARef(fields,) {
      return fields.name !== '';
    },);
  return {
    names: rows.filter(function standsForATree(fields,) {
      return fields.symref === '';
    },)
      .map(function nameOf(fields,) {
        return fields.name;
      },),
    symbolic: rows.filter(function pointsAtARef(fields,) {
      return fields.symref !== '';
    },)
      .length,
  };
}

//endregion The refs a name may stand in

//region The refs and files that hold one name

/**
 The refs and the files of a checkout that hold one machine's name as a whole word.
 */
export type RefsAndFiles = {
  /**
   How many refs hold the name.
   */
  readonly refs: number;

  /**
   How many files hold it, a file of two refs counting once for each ref it was found in.
   */
  readonly files: number;
};

/**
 An answer of `git grep` that is not the rows this read knows, so no count can rest on it.
 */
export class GrepAnswerNotReadError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'GrepAnswerNotReadError';
}

/**
 Reads the refs and the files one `git grep` found a name in.

 @param shown - what `git grep --name-only -z` printed for one name

 @returns how many refs hold the name, and how many files in all

 @throws GrepAnswerNotReadError when a row is not the `ref:path` pair this reads, so no count rests on the answer

 @example
 ```ts
 const { refs, files } = refsAndFilesOf({ shown: 'refs/remotes/origin/main:doc/a.log\0' });
 ```
 */
export function refsAndFilesOf({ shown, }: { readonly shown: string },): RefsAndFiles {
  /**
   The ref of every row git printed, one row for each file it found the name in.
   */
  const refs = shown
    .split('\0',)
    .filter(function holdsSomething(row,) {
      return row.trim() !== '';
    },)
    .map(function refOfRow(row,) {
      /**
       Where the ref's name ends and the file's path begins.
       */
      const separator = row.indexOf(REF_AND_PATH_SEPARATOR,);
      if (separator === (-1)) {
        // The row is not a pair, and a name found in a place this cannot name is no count: saying so stops the count rather than
        // reporting a ref nobody can check.
        throw new GrepAnswerNotReadError(
          'the answer git grep gave is not the ref:path rows this count reads, so no ref and no file is counted from it.',
        );
      }
      return row.slice(
        0,
        separator,
      );
    },);
  return {
    refs: new Set(refs,).size,
    files: refs.length,
  };
}

//endregion The refs and files that hold one name
