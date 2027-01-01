/**
 The words `find` takes to match a file by any of several name patterns.

 @module
 */

/**
 The words with which `find` takes an entry that has any of these names.

 @param patterns - The `-name` patterns to match

 @returns The find expression's words

 @example
 ```ts
 const words = nameTestsOf(['music_player-*',]);
 ```
 */
export function nameTestsOf(patterns: readonly string[],): readonly string[] {
  return [
    '(',
    ...patterns.flatMap(function nameTest(
      pattern: string,
      at: number,
    ): readonly string[] {
      return at === 0
        ? [
          '-name',
          pattern,
        ]
        : [
          '-o',
          '-name',
          pattern,
        ];
    },),
    ')',
  ];
}
