/**
 Compares two releases of Git, as `git --version` prints them or as a bare spelling names them.

 @module
 */

/**
 The numbers of a release of Git, from its bare spelling or from the line `git --version` prints.

 @param text - the spelling or the line

 @returns the numbers in order, none when the text holds no release

 @example
 ```ts
 gitReleaseOf('git version 2.56.1'); // [2, 56, 1]
 ```
 */
export function gitReleaseOf(text: string,): readonly number[] {
  /**
   The word that starts with a digit.
   */
  const word = text.trim()
    .split(' ',)
    .find(function startsWithDigit(candidate: string,): boolean {
      /**
       The word's first character.
       */
      const first = candidate[0] ?? '';
      return (first >= '0') && (first <= '9');
    },);
  if (word === undefined) return [];
  /**
   Its parts, up to the first that is no number, such as the `rc1` of a release candidate.
   */
  const parts = word.split('.',);
  /**
   Where the first part stands that is no number.
   */
  const end = parts.findIndex(function isNoNumber(part: string,): boolean {
    return (!Number.isInteger(Number(part,),)) || (part === '');
  },);
  /**
   The parts before it.
   */
  const numbers = parts.slice(
    0,
    end === (-1) ? parts.length : end,
  );
  return numbers.map(Number,);
}

/**
 Whether one release of Git is older than another.

 @param release - the release asked about

 @param than - the release it is compared with

 @returns whether it is older; a missing part counts as zero, and a text without a release is older than every release

 @example
 ```ts
 isOlderGit({ release: '2.55.0', than: '2.56.0' }); // true
 ```
 */
export function isOlderGit({
  release,
  than,
}: {
  readonly release: string;
  readonly than: string;
},): boolean {
  /**
   The numbers of the release asked about.
   */
  const own = gitReleaseOf(release,);
  /**
   The numbers of the other release.
   */
  const other = gitReleaseOf(than,);
  if (own.length === 0) return true;
  for (let at = 0; at < Math.max(
    own.length,
    other.length,
  ); at += 1) {
    /**
     How far the two are apart in this part.
     */
    const difference = (own[at] ?? 0) - (other[at] ?? 0);
    if (difference !== 0) return difference < 0;
  }
  return false;
}
