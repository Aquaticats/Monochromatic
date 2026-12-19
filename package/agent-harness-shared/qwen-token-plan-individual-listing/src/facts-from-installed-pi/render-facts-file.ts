/**
 The text of the generated facts file, written from what the installed Pi said.

 Rendering is a pure function of that read, so a build run twice against one Pi
 writes byte-identical text: nothing here stamps a time, which keeps a rebuild
 from invalidating every consumer's bundle. The file is written the way a person
 would write it (one property per line, a comma after every member, a semicolon
 after every declaration), so reading it beside the table it feeds stays easy.

 No regular expression runs over Pi's text: grouping a number and deciding
 whether a key needs quotes are both index scans, which is what rule `RG2` asks
 of code reading unbounded input. @module
 */

import type { QwenTokenPlanCatalogFactsFromPi, } from '../model-facts.ts';
import {
  commaTerminated,
  exportedLines,
  joiningKey,
  keyText,
  literalLines,
  quoteText,
} from './render-facts-literal-lines.ts';



//region Public API

/**
 The whole generated module's text: what the file holds, which Pi answered, and
 the facts themselves.

 @param installedPiVersion - the pi-ai version the facts came from

 @param catalogSpecifier - the exported module the catalog was read through

 @param defaultContextWindow - the window Pi gives a model that declares none

 @param defaultMaxTokens - the output cap Pi gives a model that declares none

 @param facts - the rows, keyed by the table id, in table order

 @returns the file's text, ready to write

 @example
 ```ts
 await writeFile(targetFile, renderPiOwnedFactsFile({ ... }));
 ```
 */
export function renderPiOwnedFactsFile({
  installedPiVersion,
  catalogSpecifier,
  defaultContextWindow,
  defaultMaxTokens,
  facts,
}: {
  readonly installedPiVersion: string;
  readonly catalogSpecifier: string;
  readonly defaultContextWindow: number;
  readonly defaultMaxTokens: number;
  readonly facts: Readonly<Record<string, QwenTokenPlanCatalogFactsFromPi>>;
}): string {
  return [
    '/**',
    ' Written by',
    ' `pants --no-pantsd export-codegen //package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate`',
    ` from the installed \`@earendil-works/pi-ai\` ${installedPiVersion}, never by hand,`,
    ' and ignored by Git.',
    '',
    ' Every fact here is a limit or a capability Pi owns, so `OLR` has it read',
    ' from Pi at build time instead of typed in this package: the catalog',
    ' rows of the Qwen Token Plan facts table, and the window and output cap Pi',
    ' gives a model that declares none. A Pi release that changes a number',
    ' changes this file at the next build, with no edit by a person.',
    '',
    ' `qwen4-max-preview` is absent because no catalog row names it: the table',
    ' carries that one row typed, citing its own audit.',
    ' @module',
    ' */',
    '',
    'import type { QwenTokenPlanCatalogFactsFromPi, } from \'../model-facts.ts\';',
    '',
    '//region Public API',
    '',
    ...exportedLines({
      doc: [
        'Version of the installed Pi the facts below were read from, which the',
        'generate task prints and the tests report.',
      ],
      declaration: 'export const INSTALLED_PI_VERSION: string =',
      value: installedPiVersion,
    },),
    '',
    ...exportedLines({
      doc: [
        'The exported module the rows were read through: pi-ai\'s',
        '`./providers/*` subpath, whose generated `.models` module carries the',
        'route\'s catalog rows.',
      ],
      declaration: 'export const PI_QWEN_CATALOG_MODULE: string =',
      value: catalogSpecifier,
    },),
    '',
    ...exportedLines({
      doc: [
        'Context window the installed Pi composes for a model that declares none,',
        'asked of Pi\'s own `ModelRuntime` at build time (`OLR`; the owner chose',
        '"Generate at build" on 2026-11-30,',
        '`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,',
        '"Pi\'s default window and output cap"). This is the pair an id with no',
        'family falls to, after the sibling walk.',
      ],
      declaration: 'export const QWEN_TOKEN_PLAN_DEFAULT_CONTEXT_WINDOW: number =',
      value: defaultContextWindow,
    },),
    '',
    ...exportedLines({
      doc: [
        'Output cap the installed Pi composes for a model that declares none, the',
        'same read as the window above.',
      ],
      declaration: 'export const QWEN_TOKEN_PLAN_DEFAULT_MAX_TOKENS: number =',
      value: defaultMaxTokens,
    },),
    '',
    '/**',
    ' The catalog rows of the Qwen Token Plan facts table, keyed by the',
    ' table\'s own id and in the table\'s order: name, window, output cap, input',
    ' kinds, reasoning flag and image-input limits, exactly as',
    ` \`${catalogSpecifier}\` states them.`,
    '',
    ' Effort maps and wire-compat pins are not here: they are no limits, so the',
    ' table keeps them typed.',
    ' */',
    'export const qwenTokenPlanCatalogFactsFromPi: Readonly<',
    '  Record<string, QwenTokenPlanCatalogFactsFromPi>',
    '> = {',
    ...Object.keys(facts,)
      .flatMap(function rowLines(id,) {
        /**
         The facts the installed Pi states for this id, as a plain record so the
         renderer can walk its fields in the order the catalog reader wrote them.
         */
        const row: Readonly<Record<string, unknown>> = facts[id] ?? {};
        return commaTerminated({
          lines: joiningKey({
            key: quoteText(id,),
            lines: [
              '{',
              ...Object.keys(row,)
                .flatMap(function propertyLines(key,) {
                  return commaTerminated({
                    lines: joiningKey({
                      key: keyText(key,),
                      lines: literalLines({
                        value: row[key],
                        depth: 2,
                      },),
                    },),
                    depth: 2,
                  },);
                },),
              '  }',
            ],
          },),
          depth: 1,
        },);
      },),
    '};',
    '',
    '//endregion Public API',
    '',
  ].join('\n',);
}

//endregion Public API
