// Cases data for inspect-find-reference.
/**
 One find reference case: synthetic source text and the query the browser finds in it.
 */
export type FindCase = {
  readonly name: string;
  readonly text: string;
  readonly query: string
};
/**
 The cases value.
 */
export const cases: readonly FindCase[] = [
  {
    name: 'positive-literal',
    text: 'a needle here',
    query: 'needle'
  },
  {
    name: 'negative-literal',
    text: 'ordinary text',
    query: 'needle'
  },
  {
    name: 'ascii-case',
    text: 'Needle',
    query: 'NEEDLE'
  },
  {
    name: 'regex-metacharacters',
    text: 'a [bracket] b',
    query: '['
  },
  {
    name: 'significant-spaces',
    text: 'a cat b',
    query: ' cat '
  },
  {
    name: 'cjk',
    text: 'a 猫 b',
    query: '猫'
  },
  {
    name: 'canonical-accent',
    text: 'cafe\u0301',
    query: 'café'
  },
  {
    name: 'plain-accent',
    text: 'café',
    query: 'cafe'
  },
  {
    name: 'case-expansion',
    text: 'Straße',
    query: 'STRASSE'
  },
  {
    name: 'compatibility-ligature',
    text: 'o\uFB03ce',
    query: 'office'
  },
  {
    name: 'sigma',
    text: 'ς',
    query: 'Σ'
  },
  {
    name: 'dotted-i',
    text: 'İ',
    query: 'i'
  },
  {
    name: 'newline-as-space',
    text: 'one\ntwo',
    query: 'one two'
  },
  {
    name: 'literal-newline',
    text: 'one\ntwo',
    query: 'one\ntwo'
  },
  {
    name: 'tab-as-space',
    text: 'one\ttwo',
    query: 'one two'
  },
  {
    name: 'nbsp-as-space',
    text: 'one\u00A0two',
    query: 'one two'
  },
  {
    name: 'empty-pattern',
    text: 'a needle here',
    query: ''
  },
  {
    name: 'kana-script',
    text: 'か',
    query: 'カ'
  },
  {
    name: 'kana-width',
    text: 'ｶ',
    query: 'カ'
  },
  {
    name: 'kana-small',
    text: 'ゃ',
    query: 'や'
  },
  {
    name: 'kana-voiced',
    text: 'が',
    query: 'か'
  },
  {
    name: 'kana-composed',
    text: 'か\u3099',
    query: 'が'
  },
  {
    name: 'kana-halfwidth-voiced',
    text: 'ｶﾞ',
    query: 'ガ'
  },
  {
    name: 'single-quote',
    text: 'can’t',
    query: "can't"
  },
  {
    name: 'double-quote',
    text: '“text”',
    query: '"text"'
  },
  {
    name: 'soft-hyphen',
    text: 'co\u00ADoperate',
    query: 'cooperate'
  },
  {
    name: 'soft-hyphen-only',
    text: 'cooperate',
    query: '\u00AD'
  },
  {
    name: 'half-expansion',
    text: 'ß',
    query: 's'
  },
  {
    name: 'combining-mark-only',
    text: 'cafe\u0301',
    query: '\u0301'
  },
];
