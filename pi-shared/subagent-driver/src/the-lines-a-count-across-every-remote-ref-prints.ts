/**
 The lines the count over every remote ref prints: how many refs were read, one line for each machine the listing names with the
 two counts that machine is judged by, and the line of a read that failed.

 A line carries a numeral, the two letters of a prefix and the words of a read that failed, and never a machine's name, an address,
 an identifier, a project, an account, a key, the name of a ref or an object id.

 @module
 */

import { maskedProjectIdentifier, } from './the-lines-a-machines-standing-count-prints.ts';

//region Constants

/**
 Text that replaces a remote ref wherever the words of a failed read carry one, because a ref of the public remote is read here and
 the page a count is recorded in holds no ref.
 */
export const MASKED_REF: string = '<a remote ref>';

/**
 Text that replaces an object id wherever the words of a failed read carry one, because the count passes object ids to git and the
 page a count is recorded in holds none.
 */
export const MASKED_OBJECT: string = '<a remote object>';

//endregion Constants

//region Masking what the count passed

/**
 Replaces each text this count passed wherever it stands in a program's words.

 @param shown - the words the program printed

 @param givens - the texts the count passed to the program, each replaced as it is met

 @param replacement - what stands where one of them stood

 @returns the words with the replacement where a given text stood

 @example
 ```ts
 const said = maskedIn({ shown: 'fatal: bad object 1e2d3c', givens: ['1e2d3c'], replacement: '<a remote object>' });
 ```
 */
function maskedIn({
  shown,
  givens,
  replacement,
}: {
  readonly shown: string;
  readonly givens: readonly string[];
  readonly replacement: string;
},): string {
  /**
   The words, with each given text replaced as it is met.
   */
  let masked = shown;
  for (const given of givens) {
    masked = masked.split(given,)
      .join(replacement,);
  }
  return masked;
}

/**
 Rewrites the words of a program that failed so that no remote ref it named stands in them.

 @param shown - the words the program printed

 @param refs - the refs this count read, every one of which is masked

 @returns the words with `<a remote ref>` where a ref's name stood

 @example
 ```ts
 const said = maskedRefsIn({ shown: "fatal: bad revision 'refs/remotes/origin/a'", refs: ['refs/remotes/origin/a'] });
 ```
 */
export function maskedRefsIn({
  shown,
  refs,
}: {
  readonly shown: string;
  readonly refs: readonly string[];
},): string {
  return maskedIn({
    shown,
    givens: refs,
    replacement: MASKED_REF,
  },);
}

/**
 Rewrites the words of a program that failed so that no object id this count passed stands in them.

 @param shown - the words the program printed

 @param objects - the object ids this count passed to the program, every one of which is masked

 @returns the words with `<a remote object>` where an object id stood

 @example
 ```ts
 const said = maskedObjectsIn({ shown: 'fatal: unable to parse object: 1e2d3c', objects: ['1e2d3c'] });
 ```
 */
export function maskedObjectsIn({
  shown,
  objects,
}: {
  readonly shown: string;
  readonly objects: readonly string[];
},): string {
  return maskedIn({
    shown,
    givens: objects,
    replacement: MASKED_OBJECT,
  },);
}

//endregion Masking what the count passed

//region The lines the count prints

/**
 Says how many refs of the remote this count read, and how many refs it left unread.

 The count is taken over every ref of the remote, so a reader comparing two counts of the same repository needs the number of refs
 each one read: the remote grows, and a count over more refs finds more places for a name.

 @param refs - how many refs the count read

 @param symbolic - how many refs pointed at another ref and were not read

 @returns the line

 @example
 ```ts
 const line = remoteRefsLineOf({ refs: 1096, symbolic: 1 });
 ```
 */
export function remoteRefsLineOf({
  refs,
  symbolic,
}: {
  readonly refs: number;
  readonly symbolic: number;
},): string {
  return `remote refs read: ${String(refs,)} | refs pointing at another ref, not read: ${String(symbolic,)}`;
}

/**
 Says how many refs and how many files hold one machine's name as a whole word.

 @param prefix - the two letters the machine's name begins with, which is the only thing about the machine a line carries

 @param refs - how many refs hold the name

 @param files - how many files in all hold it

 @returns the line

 @example
 ```ts
 const line = machineCountLineOf({ prefix: 'yg', refs: 15, files: 140 });
 ```
 */
export function machineCountLineOf({
  prefix,
  refs,
  files,
}: {
  readonly prefix: string;
  readonly refs: number;
  readonly files: number;
},): string {
  return `prefix ${prefix}: refs holding its name: ${String(refs,)} | files holding it: ${String(files,)}`;
}

/**
 Says a read of the remote refs that failed as the line that carries no count of any machine.

 @param complaint - what the read failed with, masked of every ref it named and of the provider's project identifier

 @returns the line

 @example
 ```ts
 const line = refsFailedLineOf({ complaint: 'fatal: not a git repository' });
 ```
 */
export function refsFailedLineOf({ complaint, }: { readonly complaint: string },): string {
  return `REFS FAILED, NO COUNT | ${maskedProjectIdentifier({ shown: complaint, },)}`;
}

/**
 Says a checkout whose remote holds no ref as the line that carries no count of any machine.

 A remote ref that is not there is no remote, and a count of nothing over it would say that no branch holds a live machine's name,
 which is a statement about a remote nobody read.

 @param checkoutFolder - the checkout whose remote holds no ref, which the line names so a caller can fetch it

 @returns the line

 @example
 ```ts
 const line = noRemoteRefsLineOf({ checkoutFolder: '/repo' });
 ```
 */
export function noRemoteRefsLineOf({ checkoutFolder, }: { readonly checkoutFolder: string },): string {
  return `NO REMOTE REFS, NO COUNT | ${maskedProjectIdentifier({ shown: checkoutFolder, },)} holds no ref under refs/remotes, so no branch could be counted: fetch the remote with plain git, then run this command again`;
}

/**
 Says one machine whose count could not be taken as the line that carries no number for it.

 Every other machine's line still stands, because each of those rests on a read that answered, and the command exits nonzero so no
 caller reads the ones that answered as the whole count.

 @param prefix - the two letters the machine's name begins with

 @param complaint - what the read failed with, masked of every ref it named and of the provider's project identifier

 @returns the line

 @example
 ```ts
 const line = machineCountFailedLineOf({ prefix: 'yg', complaint: 'the answer git grep gave is not the ref:path rows this count reads' });
 ```
 */
export function machineCountFailedLineOf({
  prefix,
  complaint,
}: {
  readonly prefix: string;
  readonly complaint: string;
},): string {
  return `COUNT FAILED, NO COUNT | prefix ${prefix} | ${maskedProjectIdentifier({ shown: complaint, },)}`;
}

//endregion The lines the count prints
