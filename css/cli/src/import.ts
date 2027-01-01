/**
 Monorepo-aware `\@import` inlining over the css-edit CST.
 
 Resolution strategy (mirrors CSS URL resolution):
 1. Absolute paths (`/foo.css`): used as written
 2. Every other specifier, `./foo.css`, `foo.css`, `sub/foo.css`, and
    `\@scope/pkg/foo.css` alike: probed as a URL relative to the importing
    stylesheet first, which is how CSS reads them
 3. Package specifiers (`\@scope/pkg/path.css`, `pkg/path.css`): when no file
    sits beside the importer at that path, resolved via `node_modules`
    traversal, checking `exports` then `style`/`main` fields
 */
import {
  type CssStylesheet,
  isCssAtRule,
  asCssSource,
  parseCss,
  stringifyNodes,
  transformStylesheet,
} from '@monochromatic-dev/css-core-edit/ts';
import {
  readTextFileSync,
} from './fs.ts';
import {
  importPrelude,
  resolveSpecifier,
} from './import-specifier.ts';
import {
  conditionWrappers,
  wrapInConditions,
} from './import-conditions.ts';

//region Inlining

/**
 Recursively inlines `\@import` rules: each specifier resolves via
 {@link resolveSpecifier}, the file is read synchronously (in-memory registry
 first, `node:fs` fallback), parsed, recursively inlined, and spliced in
 place of the `\@import` node. Conditions the at-rule carried, such as a
 media query, `layer(base)`, or `supports(...)`, wrap the spliced rules in the
 matching at-rule instead of disappearing. Already-imported files (tracked in
 `imported`) splice to nothing, preventing cycles and duplicates.
 
 @param root - Parsed stylesheet to process.
 
 @param fromFile - Absolute path of the file the stylesheet came from.
 
 @param imported - Absolute paths already inlined; mutated as files inline.
 
 @returns Stylesheet with every import replaced by its file's contents.
 
 @example
 ```ts
 inlineCssImports({
   root: parsed.root,
   fromFile: '/project/src/main.css',
   imported: new Set(['/project/src/main.css']),
 });
 ```
 */
export function inlineCssImports({
  root,
  fromFile,
  imported,
}: {
  readonly root: CssStylesheet;
  readonly fromFile: string;
  readonly imported: Set<string>;
},): CssStylesheet {
  return transformStylesheet({
    root,
    visit: function inlineImportNode(node,) {
      if ((!isCssAtRule(node,)) || (node.name !== 'import'))
        return node;

      /**
       Target the at-rule names plus the conditions trailing it.
       */
      const prelude = importPrelude(node,);
      /**
       Absolute path of the imported file.
       */
      const resolvedPath = resolveSpecifier({
        specifier: prelude.specifier,
        fromFile,
      },);

      // Already-inlined files splice to nothing: prevents circular imports
      // and duplicate content.
      if (imported.has(resolvedPath,))
        return [];
      imported.add(resolvedPath,);

      /**
       Imported file parsed and recursively inlined.
       */
      const importedRoot = inlineCssImports({
        root: parseCss({
          source: asCssSource(readTextFileSync(resolvedPath,),),
        },)
          .root,
        fromFile: resolvedPath,
        imported,
      },);

      // An unconditional import splices its rules in place; a conditioned one
      // keeps the condition by wrapping them in the at-rules it named.
      if (prelude.conditionText === '')
        return importedRoot.children;

      return parseCss({
        source: asCssSource(wrapInConditions({
          css: stringifyNodes({ nodes: importedRoot.children, },),
          wrappers: conditionWrappers(prelude.conditionText,),
        },),),
      },)
        .root
        .children;
    },
    pruneTriviaBeforeRemoved: true,
  },);
}

//endregion Inlining
