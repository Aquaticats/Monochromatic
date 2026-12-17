/**
 Renders one OpenSnitch rule answer with the home folder shown as `~`.

 @module
 */

/**
 Characters that make a home directory path part of a longer path or name when they stand before it.
 */
const PATH_CHARACTERS_BEFORE: ReadonlySet<string> = new Set(
  Array.from('ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-/',),
);

/**
 Characters that make a home directory path part of a longer name when they stand after it.
 */
const PATH_CHARACTERS_AFTER: ReadonlySet<string> = new Set(
  Array.from('ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-',),
);

/**
 One answer line's fields before formatting.
 */
export type CheckOutcome = {
  /**
   Answer word: `allow`, `deny`, `reject`, `ask`, `not known`, or `unresolved`.
   */
  readonly verdict: 'allow' | 'deny' | 'reject' | 'ask' | 'not known' | 'unresolved';

  /**
   Process path, or the word that did not resolve.
   */
  readonly target: string;

  /**
   Rule that decided or blocked the answer,
   absent when no rule is named.
   */
  readonly ruleName?: string;

  /**
   Operator description or reason shown after the rule column.
   */
  readonly detail: string;
};

/**
 Replaces one home directory spelling with `~` wherever it stands as a whole path prefix.

 @param text - Text about to be printed.

 @param home - Home directory spelling.

 @returns Text with that home directory shown as `~`.

 @example
 ```ts
 replaceHome({ text: '/home/me/bin/tool', home: '/home/me' }); // '~/bin/tool'
 ```
 */
function replaceHome(
  {
    text,
    home,
  }: {
    readonly text: string;
    readonly home: string;
  },
): string {
  if ((home === '') || (home === '/'))
    return text;
  /**
   Parts of the output collected so far.
   */
  const parts: string[] = [];
  /**
   Start of the text not yet copied.
   */
  const cursor = { from: 0, };
  while (cursor.from < text.length) {
    /**
     Next occurrence of the home directory at or after the copied position.
     */
    const at = text.indexOf(
      home,
      cursor.from,
    );
    if (at === (-1))
      break;
    /**
     Character before the occurrence, or empty at the start of the text.
     */
    const before = at === 0 ? '' : text[at - 1] ?? '';
    /**
     Character after the occurrence, or empty at the end of the text.
     */
    const after = text[at + home.length] ?? '';
    /**
     Whether the occurrence is the home directory itself rather than part of a longer name.
     */
    const atBoundary = ((before === '') || (!PATH_CHARACTERS_BEFORE.has(before,)))
      && ((after === '') || (!PATH_CHARACTERS_AFTER.has(after,)));
    if (!atBoundary) {
      parts.push(text.slice(
        cursor.from,
        at + home.length,
      ),);
      cursor.from = at + home.length;
      continue;
    }
    parts.push(
      text.slice(
        cursor.from,
        at,
      ),
      '~'
    );
    cursor.from = at + home.length;
  }
  parts.push(text.slice(cursor.from,),);
  return parts.join('',);
}

/**
 Shows a home directory as `~` in printed text.

 @param text - Text about to be printed.

 @param homes - Home directory spellings,
 the configured one and its real path.

 @returns Text with each home directory spelling shown as `~`.

 @example
 ```ts
 abbreviateHome({ text: '/home/me/bin/node', homes: ['/home/me'] }); // '~/bin/node'
 ```
 */
export function abbreviateHome(
  {
    text,
    homes,
  }: {
    readonly text: string;
    readonly homes: readonly string[];
  },
): string {
  /**
   Distinct home spellings without a trailing slash,
   longest first so a longer spelling is replaced before its suffix.
   */
  const ordered = [...new Set(homes.flatMap(function trimmed(home,): readonly string[] {
    if (home === '')
      return [];
    /**
     Spelling without a trailing slash,
     keeping a lone root slash.
     */
    const withoutSlash = (home.length > 1) && home.endsWith('/',)
      ? home.slice(
        0,
        -1,
      )
      : home;
    if (withoutSlash === '/')
      return [];
    return [withoutSlash,];
  },),),].toSorted(function longerFirst(
    left,
    right,
  ): number {
    return right.length - left.length;
  },);
  return ordered.reduce<string>(
    function replaceEach(
      current,
      home,
    ): string {
      return replaceHome({
        text: current,
        home,
      },);
    },
    text,
  );
}

/**
 Formats one target's answer as a tab-separated line with the home directory shown as `~`.

 @param outcome - Verdict, target, rule, and detail.

 @param homes - Home directory spellings to shorten.

 @returns One line without a trailing newline.

 @example
 ```ts
 formatCheckOutcome({ outcome: { verdict: 'allow', target: '/usr/bin/curl', ruleName: 'allow-curl', detail: "simple process.path '/usr/bin/curl'" }, homes: [] });
 ```
 */
export function formatCheckOutcome(
  {
    outcome,
    homes,
  }: {
    readonly outcome: CheckOutcome;
    readonly homes: readonly string[];
  },
): string {
  /**
   Unabbreviated columns of the line.
   */
  const line = [
    outcome.verdict,
    outcome.target,
    outcome.ruleName ?? '-',
    outcome.detail,
  ].join('\t',);
  return abbreviateHome({
    text: line,
    homes,
  },);
}
