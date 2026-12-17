import {
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import spawn from 'nano-spawn';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  buildEffectSummaryIndex,
  clearEffectSummaryCache,
  clearFinalEffectIndexCache,
  closeSemanticBridge,
  effectSummaryCacheStats,
  NO_EFFECT_SUMMARY,
  openSemanticFile,
} from '../dist/final/node/index.mjs';

/** Built plugin entry exercised at Oxlint consumer seam. */
const BUILT_PLUGIN_PATH = fileURLToPath(new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
),);

/** Built package entry exercised by independent process probes. */
const BUILT_ENTRY_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/** Source carrying observer-return retention shapes and both positive controls. */
const INPUT_SOURCE = `type Row = { label: string; };

export function plainRead(controlRows: Row[]): number {
  return controlRows.length;
}

export function identityMap(identityRows: Row[]): void {
  void identityRows.map((row) => { return row; });
}

export function wrappedMap(wrappedRows: Row[]): void {
  void wrappedRows
    .map((row) => { return { row }; })
    .map((entry) => { return entry.row; });
}

export function sortedMap(sortedRows: Row[]): void {
  void sortedRows
    .map((row) => { return { row }; })
    .toSorted((left, right) => { return left.row.label.localeCompare(right.row.label); })
    .map((entry) => { return entry.row; });
}

export function flatMapIdentity(flattenedRows: Row[][]): void {
  void flattenedRows.flatMap((row) => { return row; });
}

export function nestedOwnedCaller(nestedRows: Row[][]): void {
  void nestedOwnedHelper(nestedRows);
}

function nestedOwnedHelper(helperRows: Row[][]): Row[][] {
  return helperRows.map((row) => { return row; });
}

export function opaqueObserver(opaqueRows: Row[]): void {
  void opaqueRows.map((row) => {
    void JSON.stringify(row);
  });
}

export function flatRows(flatEntries: Row[][]): void {
  void flatEntries.flat();
}
`;

/** Keeping parameter names whose preference must stay withheld and silent. */
const RETAINING_PARAMETERS = [
  'identityRows',
  'wrappedRows',
  'sortedRows',
  'flattenedRows',
  'nestedRows',
  'helperRows',
] as const;

/** Disposable standalone project for cache-isolated Oxlint processes. */
type DisposableProject = {
  readonly path: string;
  readonly [Symbol.dispose]: () => void;
};

/** Worker selection for one Oxlint process. */
type WorkerSelection =
  | { readonly kind: 'default'; }
  | {
    readonly kind: 'fixed';
    readonly count: number;
  };

/** Captured Oxlint output whether diagnostics make process exit nonzero. */
type OxlintCapture = {
  readonly stdout: string;
  readonly stderr: string;
};

/** One diagnostic record read from Oxlint JSON. */
type DiagnosticRecord = {
  readonly code?: string;
  readonly message: string;
  readonly filename: string;
  readonly labels?: readonly {
    readonly span: {
      readonly line: number;
      readonly column: number;
    };
  }[];
};

/**
 Creates standalone project removed after test scope.
 
 @returns disposable cache-isolated project.
 */
function disposableProject(): DisposableProject {
  /**
   Temporary project root outside repository lockfile ancestry.
   */
  const path = mkdtempSync(join(scratchRoot(), 'readonly-observer-return-',),);
  return {
    path,
    [Symbol.dispose](): void {
      rmSync(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes standalone project configured for the two observed policy rules.
 
 @param projectPath - Standalone project root.
 */
function writeProject(projectPath: string,): void {
  writeFileSync(
    join(projectPath, 'tsconfig.json',),
    '{"compilerOptions":{"strict":true},"include":["input.ts"]}\n',
  );
  writeFileSync(
    join(projectPath, 'oxlint.json',),
    JSON.stringify({
      jsPlugins: [BUILT_PLUGIN_PATH,],
      rules: {
        'prefer-readonly-parameter-type/prefer-readonly-parameter-types': 'error',
        'prefer-readonly-parameter-type/no-opaque-parameter-effects': 'error',
      },
    },),
  );
  writeFileSync(join(projectPath, 'input.ts',), INPUT_SOURCE,);
}

/**
 Captures Oxlint JSON and logger stderr for one worker selection.
 
 @param projectPath - Standalone project root.
 
 @param workers - Fixed or host-default worker policy.
 
 @returns captured stdout and stderr on success or diagnostic exit.
 */
async function runOxlint({
  projectPath,
  workers,
}: {
  readonly projectPath: string;
  readonly workers: WorkerSelection;
}): Promise<OxlintCapture> {
  /**
   Optional explicit worker arguments.
   */
  const workerArguments = workers.kind === 'fixed'
    ? [
      '--threads',
      String(workers.count,),
    ]
    : [];
  try {
    return await spawn(
      'oxlint',
      [
        ...workerArguments,
        '--format',
        'json',
        '--config',
        join(projectPath, 'oxlint.json',),
        join(projectPath, 'input.ts',),
      ],
      { cwd: projectPath, },
    );
  }
  catch (error: unknown) {
    if (((typeof error) !== 'object')
      || (error === null)
      || (!('stdout' in error))
      || (!('stderr' in error))
      || ((typeof error.stdout) !== 'string')
      || ((typeof error.stderr) !== 'string'))
      throw error;
    return {
      stdout: error.stdout,
      stderr: error.stderr,
    };
  }
}

/**
 Reads exact diagnostic records from Oxlint JSON output.
 
 @param capture - Captured Oxlint process output.
 
 @returns parsed diagnostic records without timing or process metadata.
 */
function diagnosticRecords(capture: OxlintCapture,): readonly DiagnosticRecord[] {
  /**
   Parsed output narrowed only to consumed diagnostic array.
   */
  const parsed = JSON.parse(capture.stdout,) as { readonly diagnostics?: readonly DiagnosticRecord[]; };
  return parsed.diagnostics ?? [];
}

await describe({
  name: 'observer-return retention',
  concurrency: 1,
  children: [
    it({
      name: 'keeps cold warm and worker diagnostics equal while retention stays silent',
      fn: async () => {
        using project = disposableProject();
        writeProject(project.path,);
        const cold = await runOxlint({
          projectPath: project.path,
          workers: { kind: 'fixed', count: 1, },
        },);
        const warm = await runOxlint({
          projectPath: project.path,
          workers: { kind: 'fixed', count: 1, },
        },);
        const defaultWorkers = await runOxlint({
          projectPath: project.path,
          workers: { kind: 'default', },
        },);
        /**
         Positive-control records proving the observer-return run happened.
         */
        const coldDiagnostics = diagnosticRecords(cold,);
        expect(coldDiagnostics.length,).toBeGreaterThan(0,);
        expect(diagnosticRecords(warm,),).toEqual(coldDiagnostics,);
        expect(diagnosticRecords(defaultWorkers,),).toEqual(coldDiagnostics,);
        /**
         Preference parameter subjects offered by the positive control.
         */
        const preferenceMessages = coldDiagnostics
          .filter(function isPreference(diagnostic,): boolean {
            return diagnostic.code
              === 'prefer-readonly-parameter-type(prefer-readonly-parameter-types)';
          },)
          .map(function preferenceMessage(diagnostic,): string {
            return diagnostic.message;
          },);
        expect(preferenceMessages.some(function offersControl(message,): boolean {
          return message.includes('"controlRows" can be deeply readonly',);
        },),).toBe(true,);
        RETAINING_PARAMETERS.forEach(function retainedPreferenceStaysWithheld(
          parameterName,
        ): void {
          expect(preferenceMessages.some(function namesRetained(message,): boolean {
            return message.includes(`"${parameterName}" can be deeply readonly`,);
          },),).toBe(false,);
        },);
        /**
         Opacity records narrowed to the two rules' output.
         */
        const opacityMessages = coldDiagnostics
          .filter(function isOpacity(diagnostic,): boolean {
            return diagnostic.code
              === 'prefer-readonly-parameter-type(no-opaque-parameter-effects)';
          },)
          .map(function opacityMessage(diagnostic,): string {
            return diagnostic.message;
          },);
        expect(opacityMessages.some(function namesUnnamedCall(message,): boolean {
          return message.includes('a call whose name this rule could not determine',);
        },),).toBe(false,);
        RETAINING_PARAMETERS.forEach(function retainedOpacityStaysSilent(
          parameterName,
        ): void {
          expect(opacityMessages.some(function namesRetained(message,): boolean {
            return message.includes(`"${parameterName}"`,);
          },),).toBe(false,);
        },);
        expect(opacityMessages.filter(function namesOpaqueObserver(message,): boolean {
          return message.includes('"opaqueRows"')
            && message.includes('JSON.stringify',);
        },).length,).toBe(1,);
        expect(opacityMessages.filter(function namesFlatCall(message,): boolean {
          return message.includes('"flatEntries"')
            && message.startsWith(
              'The function input named "flatEntries" is exposed through these unresolved collection calls: flatEntries.flat [',
            );
        },).length,).toBe(1,);
      },
    },),
    it({
      name: 'restores exact observer-return retention provenance across processes',
      fn: async () => {
        using project = disposableProject();
        /**
         Persistent cache root isolated from every other test.
         */
        const cacheRoot = join(project.path, '.effect-cache',);
        /**
         Single source analyzed identically by both independent processes.
         */
        const inputPath = join(project.path, 'input.ts',);
        writeFileSync(
          join(project.path, 'tsconfig.json',),
          '{"compilerOptions":{"strict":true},"include":["input.ts"]}\n',
        );
        writeFileSync(inputPath, INPUT_SOURCE,);
        /**
         Independent process probe importing only the built package API.
         */
        const probePath = join(project.path, 'retention-probe.mjs',);
        const probeFunctions = [
          'identityMap',
          'wrappedMap',
          'sortedMap',
          'flatMapIdentity',
          'nestedOwnedCaller',
          'nestedOwnedHelper',
        ];
        const probeSource = `import { readFileSync } from 'node:fs';\nimport { buildEffectSummaryIndex, closeSemanticBridge, effectSummaryCacheStats, openSemanticFile, NO_EFFECT_SUMMARY } from ${JSON.stringify(BUILT_ENTRY_URL)};\nconst [fileName, cacheRoot] = process.argv.slice(2);\nconst sourceText = readFileSync(fileName, 'utf8');\nconst session = openSemanticFile({ fileName, sourceText, hasBOM: false });\nconst index = buildEffectSummaryIndex({ project: session.project, activeSourceFile: session.sourceFile, cacheRootOverride: cacheRoot });\nconst names = ${JSON.stringify(probeFunctions)};\nconst summaries = Object.fromEntries(names.map((name) => {\n  const declaration = session.nodeAtOffset(sourceText.indexOf('function ' + name) + 'function '.length).parent;\n  const summary = index.get(declaration);\n  const opaque = summary === NO_EFFECT_SUMMARY ? 'NO_SUMMARY' : [...summary.opaqueParameterIndexes].sort().join(',');\n  const provenance = summary === NO_EFFECT_SUMMARY ? [] : [...(summary.opaqueProvenanceByParameter.get(0) ?? [])].toSorted();\n  return [name, { opaque, provenance }];\n}));\nconsole.log(JSON.stringify({ ...effectSummaryCacheStats(), summaries }));\ncloseSemanticBridge();\n`;
        writeFileSync(probePath, probeSource,);
        const first = await spawn(
          'node',
          [probePath, inputPath, cacheRoot,],
        );
        const second = await spawn(
          'node',
          [probePath, inputPath, cacheRoot,],
        );
        /**
         Cold-process counters and restored facts read from direct analysis.
         */
        const coldStats = JSON.parse(first.stdout.trim(),) as {
          readonly directSummaryBuildCount: number;
          readonly persistentSourceCacheHitCount: number;
          readonly summaries: Readonly<Record<string, {
            readonly opaque: string;
            readonly provenance: readonly string[];
          }>>;
        };
        /**
         Warm-process counters and restored facts read from persisted summaries.
         */
        const warmStats = JSON.parse(second.stdout.trim(),) as {
          readonly directSummaryBuildCount: number;
          readonly persistentSourceCacheHitCount: number;
          readonly summaries: Readonly<Record<string, {
            readonly opaque: string;
            readonly provenance: readonly string[];
          }>>;
        };
        expect(coldStats.directSummaryBuildCount > 0,).toBe(true,);
        expect(coldStats.persistentSourceCacheHitCount,).toBe(0,);
        expect(warmStats.directSummaryBuildCount,).toBe(0,);
        expect(warmStats.persistentSourceCacheHitCount > 0,).toBe(true,);
        /**
         Exact retention facts naming the member and call site for every shape.
         */
        const expectedFacts = new Map([
          ['identityMap', `stored into the result of map [${inputPath}:8]`,],
          ['wrappedMap', `stored into the result of map [${inputPath}:12]`,],
          ['sortedMap', `stored into the result of map [${inputPath}:18]`,],
          ['flatMapIdentity', `stored into the result of flatMap [${inputPath}:25]`,],
          ['nestedOwnedCaller', `stored into the result of map [${inputPath}:33]`,],
          ['nestedOwnedHelper', `stored into the result of map [${inputPath}:33]`,],
        ],);
        expectedFacts.forEach(function exactRestoredFacts(fact, functionName,): void {
          expect(coldStats.summaries[functionName]?.opaque,).toBe('0',);
          expect(warmStats.summaries[functionName]?.opaque,).toBe('0',);
          expect(coldStats.summaries[functionName]?.provenance,).toEqual([fact,],);
          expect(warmStats.summaries[functionName]?.provenance,).toEqual([fact,],);
        },);
      },
    },),
    it({
      name: 'rejects persisted element applications with invalid member or call-site identity',
      fn: async () => {
        using project = disposableProject();
        /**
         Persistent cache root separated from TypeScript input.
         */
        const cacheRoot = join(project.path, '.effect-cache',);
        /**
         Single source whose cold scan writes one element application.
         */
        const inputPath = join(project.path, 'input.ts',);
        const inputSource = `type Row = { label: string; };\nexport function identityMap(rows: Row[]): void {\n  void rows.map((row) => { return row; });\n}\n`;
        writeFileSync(
          join(project.path, 'tsconfig.json',),
          '{"compilerOptions":{"strict":true},"include":["input.ts"]}\n',
        );
        writeFileSync(inputPath, inputSource,);
        clearEffectSummaryCache();
        clearFinalEffectIndexCache();
        const firstSession = openSemanticFile({
          fileName: inputPath,
          sourceText: inputSource,
          hasBOM: false,
        },);
        buildEffectSummaryIndex({
          project: firstSession.project,
          activeSourceFile: firstSession.sourceFile,
          cacheRootOverride: cacheRoot,
        },);
        closeSemanticBridge();
        /**
         Relative persistent entries written by the cold scan.
         */
        const cacheEntries = readdirSync(cacheRoot, {
          recursive: true,
          encoding: 'utf8',
        },)
          .filter(function jsonEntry(entry,): boolean {
            return entry.endsWith('.json',);
          },);
        const [cacheEntry,] = cacheEntries;
        if (cacheEntry === undefined)
          throw new Error('Expected persistent summary cache entry.',);
        /**
         Exact persisted envelope carrying the new element-application fields.
         */
        const cacheEntryPath = join(cacheRoot, cacheEntry,);
        /**
         Parsed envelope whose new record is corrupted.
         */
        const cached = JSON.parse(readFileSync(cacheEntryPath, 'utf8',),) as {
          readonly payload: (readonly [string, { readonly elementApplications: readonly Record<string, unknown>[]; }])[];
        };
        /**
         Serialized summary carrying one element application.
         */
        const elementSummary = cached.payload
          .map(function summaryOf([, summary,],) {
            return summary;
          },)
          .find(function hasApplication(summary,): boolean {
            return summary.elementApplications.length > 0;
          },);
        if (elementSummary === undefined)
          throw new Error('Expected persisted element application.',);
        const application = elementSummary.elementApplications[0];
        if (application === undefined)
          throw new Error('Expected persisted element application record.',);
        expect(application['memberName'],).toBe('map',);
        expect(application['callSiteLocation'],).toBe(`${inputPath}:3`,);
        application['memberName'] = 1;
        application['callSiteLocation'] = 1;
        writeFileSync(cacheEntryPath, JSON.stringify(cached,),);
        clearEffectSummaryCache();
        clearFinalEffectIndexCache();
        const secondSession = openSemanticFile({
          fileName: inputPath,
          sourceText: inputSource,
          hasBOM: false,
        },);
        buildEffectSummaryIndex({
          project: secondSession.project,
          activeSourceFile: secondSession.sourceFile,
          cacheRootOverride: cacheRoot,
        },);
        /**
         Counters proving malformed element application became a miss.
         */
        const recoveredStats = effectSummaryCacheStats();
        expect(recoveredStats.directSummaryBuildCount > 0,).toBe(true,);
        expect(recoveredStats.persistentSourceCacheHitCount,).toBe(0,);
        closeSemanticBridge();
        clearEffectSummaryCache();
        clearFinalEffectIndexCache();
      },
    },),
  ],
},);
