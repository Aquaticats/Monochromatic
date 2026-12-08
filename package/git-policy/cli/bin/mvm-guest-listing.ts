/**
 What a guest driver reads out of `mvm list`, kept where a unit test can hold it.

 A driver that creates a guest refuses a name `mvm list` already reports, because `mvm create` on a name another run
 holds would either refuse or, worse, adopt that run's guest and destroy it at this run's end. The listing pads each
 name to a fixed column and follows it with the guest's state, so the name is the line's first word.
 */

/**
 Whether a guest of one name is already listed.

 The line's own leading whitespace is skipped, and only the start of the line is compared: `mvm list` writes
 `<name><padding><state>`, so a name is listed when a line begins with it. A name that is a prefix of another guest's
 name reads as listed, which refuses the run rather than risking another run's guest.

 @param listing - what `mvm list` printed, one guest per line

 @param name - the guest name the run would create

 @returns true when a line of the listing begins with that name

 @example
 ```ts
 holdsGuestName({ listing: 'git-policy-lock   running\n', name: 'git-policy-lock' }); // true
 ```
 */
export function holdsGuestName({
  listing,
  name,
}: {
  readonly listing: string;
  readonly name: string;
},): boolean {
  for (const line of listing.split('\n',)) {
    if (line.trimStart()
      .startsWith(name,))
      return true;
  }
  return false;
}

/**
 Every machine one round's prefix holds in a listing, in the order the listing printed them.

 The prefix is what says which machines are the round's, and a listing a call asked for by prefix holds only those. The
 name is each row's first word, because `mvm list` writes `<name><padding><state>`: the counts and places after the state
 are separated from it by whitespace, and a name holds none.

 @param listing - what `mvm list --prefix <prefix>` printed, one machine per row

 @param prefix - the round's own prefix, two lowercase Latin letters and a hyphen

 @returns each distinct name the listing holds under that prefix, in the listing's own order

 @example
 ```ts
 namesOfThePrefixInAListing({ listing: 'zh-r1                  active\nzh-r2                  active\n', prefix: 'zh-' });
 // ['zh-r1', 'zh-r2']
 ```
 */
export function namesOfThePrefixInAListing({
  listing,
  prefix,
}: {
  readonly listing: string;
  readonly prefix: string;
},): readonly string[] {
  /**
   The names collected so far, in the listing's own order and each one once.
   */
  const names: string[] = [];
  for (const line of listing.split('\n',)) {
    /**
     The row without its leading whitespace.
     */
    const trimmed = line.trimStart();
    /**
     The row's first word, which is the machine's name: `mvm list` writes the name, then the padding that fills the
     column, then the state, so a single space is what ends the name and no pattern is needed to find it.
     */
    const [firstWord,] = trimmed.split(
      ' ',
      1,
    );
    if (firstWord === undefined)
      continue;
    if (!firstWord.startsWith(prefix,))
      continue;
    if (names.includes(firstWord,))
      continue;
    names.push(firstWord,);
  }
  return names;
}
