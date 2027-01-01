import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureConfigPath,
  fixturePackageRoot,
  type OxlintRuleDiagnostic,
  runOxlintFixture,
} from '@monochromatic-dev/oxlint-plugin-test-support/ts';
import {
  readFileSync,
} from 'node:fs';
import {
  resolve,
} from 'node:path';

/** Fixture package name under `package/test-fixture`. */
const FIXTURE_PACKAGE_NAME = 'oxlint-test-import';

/** Diagnostic code prefix identifying this plugin's findings. */
const CODE_PREFIX = 'test-import(';

/** Diagnostic code the configured rule reports. */
const RULE_CODE = 'test-import(require-eventual-artifact)';

/** Prefix of the verdict marker comment above a fixture import. */
const EXPECT_PREFIX = '// expect: ';

/** Separator introducing an import specifier literal. */
const FROM_SEPARATOR = " from '";

/** Prefix of the quoted specifier every rule diagnostic message carries. */
const MESSAGE_SPECIFIER_PREFIX = 'Test imports `';

/** Absolute path to the fixture oxlint config. */
const FIXTURE_CONFIG = fixtureConfigPath({
  fixturePackageName: FIXTURE_PACKAGE_NAME,
  fileName: '.oxlintrc.fixture.json',
},);

/** Absolute root of the nested pseudo-packages. */
const CASE_ROOT = resolve(
  fixturePackageRoot({ fixturePackageName: FIXTURE_PACKAGE_NAME, },),
  'case',
);

/**
 Absolute path to fixture config emptying `fixturePatterns`.
 
 Serves as positive control that rule options are read at all: with no globs
 exempting anything, an import the default list allows must become a finding.
 */
const NO_FIXTURES_CONFIG = fixtureConfigPath({
  fixturePackageName: FIXTURE_PACKAGE_NAME,
  fileName: '.oxlintrc.no-fixtures.fixture.json',
},);

/**
 One expected or reported diagnostic, named by rule and place.
 */
type DiagnosticPlace = {
  /**
   Rule code in `plugin(rule-name)` form.
   */
  readonly code: string;
  /**
   One-based line of the import specifier.
   */
  readonly line: number;
  /**
   Import specifier text the diagnostic names.
   */
  readonly specifier: string;
};

/**
 One import statement in a fixture file, named by place and specifier.
 */
type ImportPlace = {
  /**
   One-based line of the import statement.
   */
  readonly line: number;
  /**
   Import specifier text.
   */
  readonly specifier: string;
};

/**
 Options naming one fixture file inside a case's `src`.
 */
type FixtureFile = {
  /**
   Nested pseudo-package directory name.
   */
  readonly caseName: string;
  /**
   File inside that case's `src`.
   */
  readonly fileName: string;
};

/**
 Returns absolute path of one fixture file inside a case's `src`.
 
 @param params - case and file names
 
 @returns absolute path of the fixture file
 
 @example
 ```ts
 fixtureFilePath({ caseName: 'standard', fileName: 'rejected.test.ts' });
 ```
 */
function fixtureFilePath({
  caseName,
  fileName,
}: FixtureFile,): string {
  return resolve(
    CASE_ROOT,
    caseName,
    'src',
    fileName,
  );
}

/**
 Reads the quoted specifier from one fixture import line.
 
 @param params - fixture path, import line text, and its line number
 
 @returns specifier text between the single quotes
 
 @throws {@link Error} when the line carries no quoted specifier
 
 @example
 ```ts
 importSpecifierFromLine({ filePath, line: "import { x, } from './x.ts';", lineNumber: 1 });
 ```
 */
function importSpecifierFromLine({
  filePath,
  line,
  lineNumber,
}: {
  readonly filePath: string;
  readonly line: string;
  readonly lineNumber: number;
},): string {
  /**
   Position of the ` from '` separator preceding the literal.
   */
  const separatorIndex = line.indexOf(FROM_SEPARATOR,);
  if (separatorIndex === (-1)) {
    throw new Error(
      `Import at ${filePath}:${String(lineNumber,)} has no readable specifier`,
    );
  }
  /**
   First character of the specifier literal.
   */
  const specifierStart = separatorIndex + FROM_SEPARATOR.length;
  /**
   Closing quote of the specifier literal.
   */
  const specifierEnd = line.indexOf("'", specifierStart,);
  if (specifierEnd === (-1)) {
    throw new Error(
      `Import at ${filePath}:${String(lineNumber,)} has no closing quote`,
    );
  }
  return line.slice(specifierStart, specifierEnd,);
}

/**
 Reads the imports and their `// expect:` verdict markers from one fixture file.
 
 The marker on the line directly above an import names either `allowed` or the
 rule code that must report on the import. Every import must carry a marker, so
 adding an import without stating its verdict fails the reading with a message
 naming the file and line.
 
 @param params - case and file names
 
 @returns expected diagnostics and allowed import lines
 
 @throws {@link Error} when a marker is malformed or an import has no marker
 
 @example
 ```ts
 fixtureVerdicts({ caseName: 'standard', fileName: 'rejected.test.ts' });
 ```
 */
function fixtureVerdicts(params: FixtureFile,): {
  readonly expected: readonly DiagnosticPlace[];
  readonly allowedLines: readonly number[];
} {
  /**
   Absolute path of the fixture file read for markers.
   */
  const filePath = fixtureFilePath(params,);
  /**
   Lines of the fixture file, kept for line-number reporting.
   */
  const lines = readFileSync(filePath, 'utf8',)
    .split('\n',);
  /**
   Expected diagnostics declared by rejection markers.
   */
  const expected: DiagnosticPlace[] = [];
  /**
   One-based lines of imports marked allowed.
   */
  const allowedLines: number[] = [];
  /**
   One-based lines of imports that carried a marker.
   */
  const markedLines = new Set<number>();

  lines.forEach(function readMarker(line, index,): void {
    /**
     Position of the expectation marker comment on this line.
     */
    const markerIndex = line.indexOf(EXPECT_PREFIX,);
    if (markerIndex === (-1))
      return;
    /**
     Verdict text from the marker.
     */
    const verdict = line.slice(markerIndex + EXPECT_PREFIX.length,).trim();
    if ((verdict !== 'allowed') && (verdict !== RULE_CODE)) {
      throw new Error(
        `Fixture ${filePath}:${String(index + 1,)} has an unknown verdict: ${verdict}`,
      );
    }
    /**
     Zero-based index of the import line the marker governs.
     */
    const importIndex = index + 1;
    /**
     Import line the marker governs.
     */
    const importLine = lines[importIndex];
    if ((importLine === undefined) || (!importLine.startsWith('import ',))) {
      throw new Error(
        `Marker at ${filePath}:${String(index + 1,)} is not followed by an import line`,
      );
    }
    /**
     One-based line of the marked import.
     */
    const lineNumber = importIndex + 1;
    /**
     Specifier literal on the import line.
     */
    const specifier = importSpecifierFromLine({
      filePath,
      line: importLine,
      lineNumber,
    },);
    markedLines.add(lineNumber,);
    if (verdict === 'allowed') {
      allowedLines.push(lineNumber,);
      return;
    }
    expected.push({
      code: verdict,
      line: lineNumber,
      specifier,
    },);
  },);

  lines.forEach(function requireMarker(line, index,): void {
    if ((line.startsWith('import ',)) && (!markedLines.has(index + 1,))) {
      throw new Error(
        `Import at ${filePath}:${String(index + 1,)} has no // expect: marker`,
      );
    }
  },);

  return {
    expected,
    allowedLines,
  };
}

/**
 Reads every import specifier and its one-based line from one fixture file.
 
 @param params - case and file names
 
 @returns each import's line and specifier
 
 @example
 ```ts
 fixtureImports({ caseName: 'standard', fileName: 'allowed.test.ts' });
 ```
 */
function fixtureImports(params: FixtureFile,): readonly ImportPlace[] {
  /**
   Absolute path of the fixture file read for imports.
   */
  const filePath = fixtureFilePath(params,);
  /**
   Import places collected from the fixture file.
   */
  const imports: ImportPlace[] = [];
  readFileSync(filePath, 'utf8',)
    .split('\n',)
    .forEach(function readImport(line, index,): void {
      if (!line.startsWith('import ',))
        return;
      imports.push({
        line: index + 1,
        specifier: importSpecifierFromLine({ filePath, line, lineNumber: index + 1, },),
      },);
    },);
  return imports;
}

/**
 Maps plugin diagnostics to rule code, line, and quoted specifier.
 
 @param diagnostics - plugin diagnostics from one lint run
 
 @returns sorted diagnostic places
 
 @throws {@link Error} when a diagnostic names no quoted specifier
 
 @example
 ```ts
 diagnosticPlaces({ diagnostics });
 ```
 */
function diagnosticPlaces(
  { diagnostics, }: { readonly diagnostics: readonly OxlintRuleDiagnostic[]; },
): readonly DiagnosticPlace[] {
  return diagnostics
    .map(function toPlace(diagnostic,): DiagnosticPlace {
      /**
       Position of the quoted specifier in the diagnostic message.
       */
      const specifierStart = diagnostic.message.indexOf(MESSAGE_SPECIFIER_PREFIX,)
        + MESSAGE_SPECIFIER_PREFIX.length;
      /**
       Closing backtick of the quoted specifier.
       */
      const specifierEnd = diagnostic.message.indexOf('`', specifierStart,);
      if ((specifierStart < MESSAGE_SPECIFIER_PREFIX.length) || (specifierEnd === (-1))) {
        throw new Error(
          `Diagnostic ${diagnostic.code} does not name its specifier: ${diagnostic.message}`,
        );
      }
      return {
        code: diagnostic.code,
        line: diagnostic.labels?.[0]?.span.line ?? 0,
        specifier: diagnostic.message.slice(specifierStart, specifierEnd,),
      };
    },)
    .toSorted(function byPlace(left, right,): number {
      if (left.line !== right.line)
        return left.line - right.line;
      return left.specifier.localeCompare(right.specifier,);
    },);
}

/**
 Runs the rule over one fixture file through a real oxlint process.
 
 @param params - case, file, and optional config to drive the run
 
 @returns diagnostics this plugin emitted for that file
 
 @example
 ```ts
 await lintCase({ caseName: 'standard', fileName: 'rejected.test.ts' });
 ```
 */
async function lintCase({
  caseName,
  fileName,
  fixtureConfig = FIXTURE_CONFIG,
}: FixtureFile & {
  /**
   Oxlint config driving this run.
   */
  readonly fixtureConfig?: string;
},): Promise<readonly OxlintRuleDiagnostic[]> {
  return await runOxlintFixture({
    codePrefix: CODE_PREFIX,
    configFlag: '--config',
    fixtureConfig,
    target: fixtureFilePath({ caseName, fileName, },),
  },);
}

/**
 Asserts the diagnostics oxlint reports for a fixture match the markers.
 
 @param params - case and file whose markers and lint run are compared
 
 @throws {@link Error} when the fixture markers are malformed
 
 @example
 ```ts
 await expectMarkedFixtureDiagnostics({ caseName: 'asset-dist', fileName: 'bare-dist-root.test.ts' });
 ```
 */
async function expectMarkedFixtureDiagnostics(params: FixtureFile,): Promise<void> {
  const { expected, } = fixtureVerdicts(params,);
  /**
   Diagnostics oxlint reported for the fixture under its default config.
   */
  const diagnostics = await lintCase(params,);
  expect(diagnosticPlaces({ diagnostics, },),).toEqual([...expected,].toSorted(
    function byPlace(left, right,): number {
      if (left.line !== right.line)
        return left.line - right.line;
      return left.specifier.localeCompare(right.specifier,);
    },
  ),);
}

await describe({
  name: 'require-eventual-artifact end to end',
  children: [
    it({
      name: 'reports nothing for every allowed import form in standard/src/allowed.test.ts',
      fn: async () => {
        const verdicts = fixtureVerdicts({
          caseName: 'standard',
          fileName: 'allowed.test.ts',
        },);
        expect(verdicts.expected,).toEqual([],);
        expect(verdicts.allowedLines.length,).toBeGreaterThan(0,);
        await expectMarkedFixtureDiagnostics({
          caseName: 'standard',
          fileName: 'allowed.test.ts',
        },);
      },
    },),
    it({
      name: 'honors a configured fixturePatterns list rather than always using defaults',
      fn: async () => {
        // Positive control. `allowed.test.ts` imports `./fixture.data.ts`, exempt only
        // because `**/fixture.*` sits in the default glob list. The control config removes
        // that one exemption while keeping `**/test-support.ts`, because fixturePatterns
        // also selects which helper files the rule inspects. A rule that reads
        // `context.options` inside `createOnce`, where oxlint leaves it null, silently
        // keeps the defaults and reports nothing here, which is the failure this case
        // exists to catch.
        expect(diagnosticPlaces({
          diagnostics: await lintCase({
            caseName: 'standard',
            fileName: 'allowed.test.ts',
          },),
        },),).toEqual([],);

        /**
         The fixture import the control config must stop exempting.
         */
        const fixtureDataImport = fixtureImports({
          caseName: 'standard',
          fileName: 'allowed.test.ts',
        },).find(function isFixtureData(entry,): boolean {
          return entry.specifier === './fixture.data.ts';
        },);
        if (fixtureDataImport === undefined)
          throw new Error('allowed.test.ts no longer imports ./fixture.data.ts',);

        const allowedWithControl = await lintCase({
          caseName: 'standard',
          fileName: 'allowed.test.ts',
          fixtureConfig: NO_FIXTURES_CONFIG,
        },);
        expect(diagnosticPlaces({ diagnostics: allowedWithControl, },),).toEqual([
          {
            code: RULE_CODE,
            line: fixtureDataImport.line,
            specifier: './fixture.data.ts',
          },
        ],);

        // Losing the support module's own diagnostic would show only as a count that
        // stayed the same while one exemption gained a finding and another disappeared.
        await expectMarkedFixtureDiagnostics({
          caseName: 'standard',
          fileName: 'test-support.ts',
        },);
        const supportWithControl = await lintCase({
          caseName: 'standard',
          fileName: 'test-support.ts',
          fixtureConfig: NO_FIXTURES_CONFIG,
        },);
        expect(diagnosticPlaces({ diagnostics: supportWithControl, },),)
          .toEqual(diagnosticPlaces({
            diagnostics: await lintCase({
              caseName: 'standard',
              fileName: 'test-support.ts',
            },),
          },),);
      },
    },),
    it({
      name: 'reports every rejected import form in standard/src/rejected.test.ts by (code, line, specifier)',
      fn: async () => {
        await expectMarkedFixtureDiagnostics({
          caseName: 'standard',
          fileName: 'rejected.test.ts',
        },);
      },
    },),
    it({
      name: 'names the offending specifier in the message for every marked rejected import in standard/src/rejected.test.ts',
      fn: async () => {
        const { expected, } = fixtureVerdicts({
          caseName: 'standard',
          fileName: 'rejected.test.ts',
        },);
        const diagnostics = await lintCase({
          caseName: 'standard',
          fileName: 'rejected.test.ts',
        },);
        const allNameSpecifier = expected.every(function mentionsSpecifier(entry,): boolean {
          return diagnostics.some(function namesPlace(diagnostic,): boolean {
            return (entry.line === (diagnostic.labels?.[0]?.span.line ?? 0))
              && diagnostic.message.includes(`\`${entry.specifier}\``,);
          },);
        },);
        expect(allNameSpecifier,).toBe(true,);
      },
    },),
    it({
      name: 'checks allowlisted modules themselves in standard/src/test-support.ts, closing the re-export laundering path',
      fn: async () => {
        await expectMarkedFixtureDiagnostics({
          caseName: 'standard',
          fileName: 'test-support.ts',
        },);
      },
    },),
    it({
      name: 'allows siblings of a main entry outside dist/final in electron/src/entry-directory.test.ts',
      fn: async () => {
        await expectMarkedFixtureDiagnostics({
          caseName: 'electron',
          fileName: 'entry-directory.test.ts',
        },);
      },
    },),
    it({
      name: 'never blesses the bare dist root from a single asset entry in asset-dist/src/bare-dist-root.test.ts',
      fn: async () => {
        await expectMarkedFixtureDiagnostics({
          caseName: 'asset-dist',
          fileName: 'bare-dist-root.test.ts',
        },);
      },
    },),
    it({
      name: 'discards manifest entries pointing into source in src-entry/src/discarded-src-entry.test.ts',
      fn: async () => {
        await expectMarkedFixtureDiagnostics({
          caseName: 'src-entry',
          fileName: 'discarded-src-entry.test.ts',
        },);
      },
    },),
    it({
      name: 'exempts a package declaring no build task in buildless/src/exempt.test.ts',
      fn: async () => {
        const verdicts = fixtureVerdicts({
          caseName: 'buildless',
          fileName: 'exempt.test.ts',
        },);
        expect(verdicts.expected,).toEqual([],);
        expect(verdicts.allowedLines.length,).toBeGreaterThan(0,);
        await expectMarkedFixtureDiagnostics({
          caseName: 'buildless',
          fileName: 'exempt.test.ts',
        },);
      },
    },),
  ],
},);
