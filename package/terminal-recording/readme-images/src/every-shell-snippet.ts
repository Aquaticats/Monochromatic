/**
 README text for one scenario recorded in every shell: the zsh picture
 directly, and the other shells in a collapsed section under it.
 
 @module
 */

/**
 Shells in the order a README shows them, with the name a reader knows and the
 ending of their cast names. The first one is shown directly.
 */
export const README_SHELLS = [
  {
    ending: '-in-zsh',
    label: 'zsh',
  },
  {
    ending: '-in-bash',
    label: 'bash',
  },
  {
    ending: '-in-fish',
    label: 'fish',
  },
  {
    ending: '-in-pwsh',
    label: 'PowerShell',
  },
] as const;

/**
 One shell of a README.
 */
export type ReadmeShell = typeof README_SHELLS[number];

/**
 Line that opens the collapsed section and lets a later run find it.
 */
const OTHER_SHELLS_OPEN = [
  '<details>',
  '<summary>The same in bash, fish and PowerShell</summary>',
].join('\n',);

/**
 Line that closes the collapsed section.
 */
const OTHER_SHELLS_CLOSE = '</details>';

/**
 Joins the snippets of one scenario.
 
 @param snippets - snippet of each shell, in the order of {@link README_SHELLS}
 
 @returns README text
 
 @example
 ```ts
 const text = everyShellSnippet(['<a …zsh…', '<a …bash…', '<a …fish…', '<a …pwsh…']);
 ```
 */
export function everyShellSnippet(snippets: readonly string[],): string {
  return [
    snippets[0] ?? '',
    '',
    OTHER_SHELLS_OPEN,
    '',
    ...README_SHELLS.slice(1,)
      .flatMap(function inShell(
        { label, },
        index,
      ): readonly string[] {
        return [
          `In ${label}:`,
          '',
          snippets[index + 1] ?? '',
          '',
        ];
      },),
    OTHER_SHELLS_CLOSE,
  ].join('\n',);
}

/**
 Place of a scenario's snippet in a README and the alternative text it has.
 */
export type FoundSnippet = {
  readonly start: number;
  readonly end: number;
  readonly escapedAlt: string;
};

/**
 Finds the snippet of a scenario in a README, with the collapsed section that
 follows it when there is one.
 
 @param readme - README text
 
 @param castPaths - repository paths the snippet may link, such as the one of
   before a scenario was recorded in every shell
 
 @returns places of every snippet of the scenario, in order
 
 @example
 ```ts
 const [found] = findSnippets({ readme, castPaths: ['package/a/cli/asset/readme/demo.cast'] });
 ```
 */
export function findSnippets({
  readme,
  castPaths,
}: {
  readonly readme: string;
  readonly castPaths: readonly string[];
},): readonly FoundSnippet[] {
  /**
   Snippets found so far.
   */
  const found: FoundSnippet[] = [];
  for (const castPath of castPaths) {
    /**
     End of the link that opens a snippet of this cast.
     */
    const link = `?recording=${castPath}">`;
    for (let at = readme.indexOf(link,); at !== (-1); at = readme.indexOf(
      link,
      at + link.length,
    )) {
      /**
       Start of the link element.
       */
      const start = readme.lastIndexOf(
        '<a href="',
        at,
      );
      /**
       End of the link element.
       */
      const linkEnd = readme.indexOf(
        '</a>',
        at,
      ) + '</a>'.length;
      /**
       Element text, which holds the alternative text.
       */
      const element = readme.slice(
        start,
        linkEnd,
      );
      if (!element.includes('<picture>',))
        continue;
      /**
       Start of the alternative text.
       */
      const altStart = element.lastIndexOf(' alt="',) + ' alt="'.length;
      /**
       Whether the collapsed section of an earlier run follows.
       */
      const hasOthers = readme.startsWith(
        `\n\n${OTHER_SHELLS_OPEN}`,
        linkEnd,
      );
      found.push({
        start,
        end: hasOthers
          ? readme.indexOf(
            OTHER_SHELLS_CLOSE,
            linkEnd,
          ) + OTHER_SHELLS_CLOSE.length
          : linkEnd,
        escapedAlt: element.slice(
          altStart,
          element.indexOf(
            '"',
            altStart,
          ),
        ),
      },);
    }
  }
  return found.toSorted(function byStart(
    left,
    right,
  ): number {
    return left.start - right.start;
  },);
}
