/**
 The repository holds one error-code guard family, and every module uses each
 guard from the package that owns it.

 Hand-written copies diverged into bodies that accepted an errno-shaped plain
 object and bodies that accepted an `Error` with no code, so the same caught
 value passed the guard in one module and failed in another. This suite fails
 when an active package declares a guard of its own or uses one without
 importing it from the owning package or from a package-local re-export of
 that import.
 */
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  errorCodeIn,
  hasErrorCode,
  isErrnoException,
} from '../dist/final/neutral/index.mjs';

//region Source scanning

/**
 Repository root, four folders above this package's `src` folder.
 */
const REPOSITORY_ROOT = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 Active packages root; `package-paused/` and `package-deprecated/` are outside
 the workspace roots and keep their recorded own copies.
 */
const PACKAGE_ROOT = join(
  REPOSITORY_ROOT,
  'package',
);

/**
 Guards this package owns, in the order its entry re-exports them.
 */
const GUARD_NAMES = [
  'errorCodeIn',
  'hasErrorCode',
  'isErrnoException',
] as const;

/**
 One guard name this suite scans for.
 */
type GuardName = (typeof GUARD_NAMES)[number];

/**
 Repository-relative path of the module that declares each guard.
 */
const OWNER_MODULE_BY_GUARD: Readonly<Record<GuardName, string>> = {
  errorCodeIn: 'package/type-guard/core/src/error-code-in.ts',
  hasErrorCode: 'package/type-guard/core/src/has-error-code.ts',
  isErrnoException: 'package/type-guard/core/src/is-errno-exception.ts',
};

/**
 Import specifier every package reaches the owning modules by.
 */
const OWNER_SPECIFIER = '@monochromatic-dev/type-guard-core/ts';

/**
 Prefixes that open a guard declaration of one name in product source.

 @param guardName - guard name to build declaration prefixes for

 @returns prefixes that start a declaration of that name

 @example
 ```ts
 declarationPrefixesOf('hasErrorCode'); // ['function hasErrorCode', ...]
 ```
 */
function declarationPrefixesOf(guardName: GuardName,): readonly string[] {
  return [
    `function ${guardName}`,
    `const ${guardName} =`,
    `let ${guardName} =`,
    `var ${guardName} =`,
  ];
}

/**
 Suffix of a test module, which may name a guard without being a caller.
 */
const TEST_FILE_SUFFIX = '.test.ts';

/**
 Directory names no product source scan descends into.
 */
const SKIPPED_DIRECTORY_NAMES: ReadonlySet<string> = new Set([
  'node_modules',
  'dist',
  '.git',
  '.cache',
],);

/**
 Keyword that opens an import statement.
 */
const IMPORT_KEYWORD = 'import';

/**
 Keyword that opens an export statement.
 */
const EXPORT_KEYWORD = 'export';

/**
 Sentinel for a statement that names no module specifier.
 */
const NO_SPECIFIER: unique symbol = Symbol('statement names no module specifier',);

/**
 One product module read for the scan.
 */
type ProductModule = {
  /**
   Absolute path of the module.
   */
  readonly path: string;
  /**
   Repository-relative path, which a failure names.
   */
  readonly relativePath: string;
  /**
   Source text of the module.
   */
  readonly text: string;
};

/**
 Lists product modules below a folder, skipping tests and build or dependency folders.
 
 @param directory - Absolute path of the folder to read.
 
 @returns Absolute paths of the `.ts` product modules below it.
 */
async function productSourcePaths(directory: string,): Promise<string[]> {
  /**
   Entries of the folder read once.
   */
  const entries = await readdir(
    directory,
    { withFileTypes: true, },
  );
  /**
   Paths each entry contributed, subfolders expanded in place.
   */
  const contributed = await Promise.all(entries.map(async function readEntry(entry,) {
    if (entry.isDirectory()) {
      if (SKIPPED_DIRECTORY_NAMES.has(entry.name,))
        return [];
      return await productSourcePaths(join(directory, entry.name,),);
    }
    if (!entry.isFile())
      return [];
    if ((!entry.name.endsWith('.ts',)) || entry.name.endsWith(TEST_FILE_SUFFIX,))
      return [];
    return [join(directory, entry.name,),];
  },),);
  return contributed.flat();
}

/**
 Text of one source module.
 
 @param filePath - Absolute path of the module to read.
 
 @returns Source text of the module.
 */
async function sourceTextOf(filePath: string,): Promise<string> {
  return readFile(
    filePath,
    'utf8',
  );
}

/**
 Text of one statement, from after its keyword to its semicolon.
 
 @param statementText - Source text following an import or export keyword.
 
 @returns The statement text, without what follows its semicolon.
 */
function statementOf(statementText: string,): string {
  /**
   Position of the semicolon that ends this statement, absent when the
   statement runs to the end of the file.
   */
  const statementEnd = statementText.indexOf(';',);
  return statementEnd === (-1)
    ? statementText
    : statementText.slice(
      0,
      statementEnd,
    );
}

/**
 Statements of one keyword kind in a module.
 
 @param options - Module text and the keyword that opens its statements.
 
 @returns Text of each statement, up to its semicolon.
 */
function statementsOf({
  keyword,
  text,
}: {
  readonly keyword: string;
  readonly text: string;
},): string[] {
  return text
    .split(keyword,)
    .slice(1,)
    .map(statementOf,);
}

/**
 Tells whether a module imports or re-exports one guard from the owning package.
 
 @param options - Module text and the guard name to look for.
 
 @returns Whether one statement names the guard and the owner specifier.
 */
function referencesOwnerSpecifier({
  guardName,
  text,
}: {
  readonly guardName: GuardName;
  readonly text: string;
},): boolean {
  /**
   Specifier in single quotes, as most statements write it.
   */
  const singleQuoted = `'${OWNER_SPECIFIER}'`;
  /**
   Specifier in double quotes, as a formatter may write it.
   */
  const doubleQuoted = `"${OWNER_SPECIFIER}"`;
  return [
    ...statementsOf({
      keyword: IMPORT_KEYWORD,
      text,
    },),
    ...statementsOf({
      keyword: EXPORT_KEYWORD,
      text,
    },),
  ].some(function namesGuardAndOwner(statement,) {
    if (!statement.includes(guardName,))
      return false;
    return statement.includes(singleQuoted,) || statement.includes(doubleQuoted,);
  },);
}

/**
 The module specifier of one import or export statement.
 
 @param statement - Text of a statement, up to its semicolon.
 
 @returns The specifier named after `from`, or {@link NO_SPECIFIER} when the
  statement names none.
 */
function importSpecifierOf(statement: string,): string | typeof NO_SPECIFIER {
  /**
   Position of the `from` keyword that introduces the specifier.
   */
  const fromIndex = statement.indexOf('from ',);
  if (fromIndex === (-1))
    return NO_SPECIFIER;
  /**
   Text after `from`, starting at its opening quote.
   */
  const afterFrom = statement.slice(fromIndex + 'from '.length,);
  /**
   Quote character that opens the specifier.
   */
  const quote = afterFrom.charAt(0,);
  if ((quote !== '\'') && (quote !== '"'))
    return NO_SPECIFIER;
  /**
   Position of the quote that closes the specifier.
   */
  const closingQuote = afterFrom.indexOf(
    quote,
    1,
  );
  return closingQuote === (-1)
    ? NO_SPECIFIER
    : afterFrom.slice(
      1,
      closingQuote,
    );
}

/**
 Tells whether a module specifier is relative to the importing module.
 
 @param specifier - Bare or relative module specifier.
 
 @returns Whether the specifier starts with `./` or `../`.
 */
function isRelativeSpecifier(specifier: string,): boolean {
  return specifier.startsWith('./',) || specifier.startsWith('../',);
}

/**
 Tells whether a module imports or re-exports one guard from a relative module.
 
 @param options - Guard name, the module under inspection, and every product
  module's text.
 
 @returns Whether one statement names the guard from a relative target that is
  the owner module or imports or re-exports it from the owning package.
 */
function importsGuardFromRelativeModule({
  guardName,
  module,
  textByPath,
}: {
  readonly guardName: GuardName;
  readonly module: ProductModule;
  readonly textByPath: ReadonlyMap<string, string>;
},): boolean {
  /**
   Absolute path of the module that declares this guard.
   */
  const ownerAbsolutePath = join(
    REPOSITORY_ROOT,
    OWNER_MODULE_BY_GUARD[guardName],
  );
  return [
    ...statementsOf({
      keyword: IMPORT_KEYWORD,
      text: module.text,
    },),
    ...statementsOf({
      keyword: EXPORT_KEYWORD,
      text: module.text,
    },),
  ].some(function importsGuardFromRelative(statement,) {
    if (!statement.includes(guardName,))
      return false;
    /**
     Specifier of the statement, absent when it names none.
     */
    const specifier = importSpecifierOf(statement,);
    if ((specifier === NO_SPECIFIER) || (!isRelativeSpecifier(specifier,)))
      return false;
    /**
     Absolute path of the relative module the statement names.
     */
    const targetPath = resolve(
      dirname(module.path,),
      specifier,
    );
    if (targetPath === ownerAbsolutePath)
      return true;
    /**
     Source text of the relative target, absent when the target is no scanned module.
     */
    const targetText = textByPath.get(targetPath,);
    if (targetText === undefined)
      return false;
    return referencesOwnerSpecifier({
      guardName,
      text: targetText,
    },);
  },);
}

/**
 Tells whether a module reaches one guard from its owner, directly or through
 a relative re-export module.
 
 @param options - Guard name, the module under inspection, and every product
  module's text.
 
 @returns Whether the module's use of the guard is imported from an owner path.
 */
function usesGuardFromOwner({
  guardName,
  module,
  textByPath,
}: {
  readonly guardName: GuardName;
  readonly module: ProductModule;
  readonly textByPath: ReadonlyMap<string, string>;
},): boolean {
  return referencesOwnerSpecifier({
    guardName,
    text: module.text,
  },)
    || importsGuardFromRelativeModule({
      guardName,
      module,
      textByPath,
    },);
}

//endregion Source scanning

await describe({
  name: 'error code guard sites',
  children: [
    it({
      name: 'exports each guard from the owning package, so every caller reaches the same body',
      fn: async () => {
        /**
         Runtime exports of the owning package, keyed by guard name.
         */
        const guards: Readonly<Record<GuardName, unknown>> = {
          errorCodeIn,
          hasErrorCode,
          isErrnoException,
        };
        for (const guardName of GUARD_NAMES) {
          expect(typeof guards[guardName],).toBe('function',);
          expect((guards[guardName] as { readonly name: string; }).name,).toBe(guardName,);
        }
      },
    },),
    it({
      name: 'declares each guard once, in the module that owns it, and nowhere else under package',
      fn: async () => {
        /**
         Product module paths below the active packages root.
         */
        const paths = await productSourcePaths(PACKAGE_ROOT,);
        /**
         Every product module with its text, read once for the declaration check.
         */
        const modules: ProductModule[] = await Promise.all(paths.map(async function readModule(path,) {
          return {
            path,
            relativePath: relative(REPOSITORY_ROOT, path,).replaceAll('\\', '/',),
            text: await sourceTextOf(path,),
          };
        },),);
        for (const guardName of GUARD_NAMES) {
          /**
           Product modules whose text declares a guard of this name.
           */
          const declaringModules = modules
            .filter(function declaresGuard(module,) {
              return declarationPrefixesOf(guardName,)
                .some(function hasDeclaration(prefix,) {
                  return module.text.includes(prefix,);
                },);
            },)
            .map(function toRelativePath(module,) {
              return module.relativePath;
            },);
          expect(declaringModules,).toEqual([OWNER_MODULE_BY_GUARD[guardName],],);
        }
      },
    },),
    it({
      name: 'imports each guard from its owner, directly or through a relative re-export, wherever a module uses it',
      fn: async () => {
        /**
         Product module paths below the active packages root.
         */
        const paths = await productSourcePaths(PACKAGE_ROOT,);
        /**
         Every product module with its text, read once for the import check.
         */
        const modules: ProductModule[] = await Promise.all(paths.map(async function readModule(path,) {
          return {
            path,
            relativePath: relative(REPOSITORY_ROOT, path,).replaceAll('\\', '/',),
            text: await sourceTextOf(path,),
          };
        },),);
        /**
         Module text keyed by absolute path, for relative re-export resolution.
         */
        const textByPath = new Map(modules.map(function pair(module,) {
          return [module.path, module.text,] as const;
        },),);
        for (const guardName of GUARD_NAMES) {
          /**
           Owner module's repository-relative path, which may use its own guard.
           */
          const ownerRelativePath = OWNER_MODULE_BY_GUARD[guardName];
          /**
           Modules naming this guard without importing it from an owner path.
           */
          const offenders = modules
            .filter(function isCaller(module,) {
              return (module.relativePath !== ownerRelativePath)
                && module.text.includes(guardName,);
            },)
            .filter(function lacksOwnerImport(module,) {
              return !usesGuardFromOwner({
                guardName,
                module,
                textByPath,
              },);
            },)
            .map(function toRelativePath(module,) {
              return module.relativePath;
            },);
          expect(offenders,).toEqual([],);
        }
      },
    },),
  ],
},);
