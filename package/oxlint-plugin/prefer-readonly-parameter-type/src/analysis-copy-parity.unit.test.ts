import {
  fixtureConfigPath,
  fixtureSourceRoot,
  type OxlintRuleDiagnostic,
  resolveFixtureTarget,
  runOxlintFixture,
} from '@monochromatic-dev/oxlint-plugin-test-support/ts';
import {
  readdirSync,
  readFileSync,
} from 'node:fs';
import { resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/** Fixture source root. */
const FIXTURES = fixtureSourceRoot({
  fixturePackageName: 'oxlint-no-restricted-syntax',
},);

/** Fixture config enabling the semantic readonly-effect rules. */
const READONLY_FIXTURE_CONFIG = fixtureConfigPath({
  fixturePackageName: 'oxlint-no-restricted-syntax',
  fileName: '.oxlintrc.readonly.fixture.json',
},);

/**
 Runs all preference rules against one fixture source.
 
 @param fixturePath - Relative fixture path under fixture source root.
 
 @returns diagnostics reported for that fixture.
 */
async function lintFixture(fixturePath: string,): Promise<readonly OxlintRuleDiagnostic[]> {
  return runOxlintFixture({
    codePrefix: 'prefer-readonly-parameter-type(',
    configFlag: '-c',
    fixtureConfig: READONLY_FIXTURE_CONFIG,
    target: resolveFixtureTarget({
      fixtureSourceRoot: FIXTURES,
      fixturePath,
    },),
    threads: 1,
  },);
}

/**
 Removes action guidance when a test asserts only classification claim.
 
 @param message - Complete public diagnostic message.
 
 @returns preference claim through classification reason.
 
 @example
 ```ts
 preferenceClaim('Parameter "x" can be deeply readonly: `x` is writable. Guidance.');
 ```
 */
function preferenceClaim(message: string,): string {
  /**
   Start of preference predicate in diagnostic message.
   */
  const preferenceAt = message.indexOf(' can be deeply readonly:',);
  if (preferenceAt === (-1))
    return message;
  /**
   Separator after classification reason and before action guidance.
   */
  const guidanceAt = message.indexOf('. ', preferenceAt,);
  return guidanceAt === (-1) ? message : message.slice(0, guidanceAt + 1,);
}

await describe({
  name: 'readonly analysis copied helpers',
  concurrency: 1,
  children: [
    it({
      name: 'treats a shorthand returned closure like an explicit returned closure',
      fn: async () => {
        /** Diagnostics for both closure return forms in the fixture. */
        const diagnostics = await lintFixture('readonly-shorthand-return-invalid.ts',);
        expect(diagnostics,).toEqual([],);
      },
    },),
    it({
      name: 'classifies mutable and readonly index members with the same array and object parity',
      fn: async () => {
        /** Diagnostics for mutable and readonly indexed fixtures. */
        const diagnostics = await lintFixture('readonly-index-classification-invalid.ts',);
        /** Diagnostic claims sorted for order-independent comparison. */
        const claims = diagnostics
          .map(function claim(diagnostic,): string {
            return preferenceClaim(diagnostic.message,);
          },)
          .toSorted();
        expect(claims,).toEqual([
          'Parameter "mutableArrayValues" can be deeply readonly: parameter type uses mutable `Array`.',
          'Parameter "mutableIndexMutableValues" can be deeply readonly: `[string]` is writable.',
          'Parameter "mutableIndexValues" can be deeply readonly: `[string]` is writable.',
          'Parameter "readonlyArrayMutableValues" can be deeply readonly: `[number].label` is writable.',
        ],);
      },
    },),
    it({
      name: 'keeps a readonly offer when a shorthand argument holds a primitive call result',
      fn: async () => {
        /** Diagnostics for a primitive call result passed through shorthand. */
        const diagnostics = await lintFixture('readonly-shorthand-primitive-offer.ts',);
        expect(diagnostics
          .map(function claim(diagnostic,): string {
            return preferenceClaim(diagnostic.message,);
          },),)
          .toEqual([
            'Parameter "primitiveShorthandConfig" can be deeply readonly: `label` is writable; `labels` is writable.',
          ],);
      },
    },),
    it({
      name: 'names an unresolved call cause even when the same capture is also returned',
      fn: async () => {
        /** Diagnostics for one capture handed to an unresolved method and returned. */
        const diagnostics = await lintFixture('readonly-captured-provenance-invalid.ts',);
        expect(diagnostics.map(function code(diagnostic,): string {
          return diagnostic.code;
        },),)
          .toEqual([
            'prefer-readonly-parameter-type(no-opaque-parameter-effects)',
            'prefer-readonly-parameter-type(no-opaque-parameter-effects)',
          ],);
        expect(diagnostics[0]?.message,)
          .toContain('The function input named "capturedConfig" is exposed to these unresolved calls: registry.register',);
        expect(diagnostics[1]?.message,)
          .toContain('The function input named "registry" is the receiver of these unresolved method calls: registry.register',);
        expect(diagnostics.some(function retentionMention(diagnostic,): boolean {
          return diagnostic.message.includes('handed back',);
        },),)
          .toBe(false,);
      },
    },),
  ],
},);

/** Source folder owning the readonly analysis helpers. */
const HELPER_SOURCE_FOLDER = resolve(import.meta.dirname, 'prefer-readonly-parameter-types',);

/** Expected single owner file for each shared analysis helper. */
const OWNER_BY_HELPER = {
  classifyIndexMember: 'readonly-index-classification.ts',
  indexOwnerMembers: 'owner-member-lookup.ts',
  isDefaultLibraryDeclaration: 'default-library-declaration.ts',
  isDefaultLibrarySourceFile: 'default-library-declaration.ts',
  isOwnershipMarkerDeclaration: 'ownership-marker-declaration.ts',
  markOpaqueWithProvenance: 'effect-uncertainty-provenance.ts',
  nearestPnpmLockfile: 'pnpm-lockfile-discovery.ts',
  oxlintOffset: 'semantic-location.ts',
  parameterBindingNames: 'parameter-diagnostic-subject.ts',
  propertyValueNodes: 'object-literal-property-values.ts',
  recordCaptureOpacity: 'effect-unresolved-capture.ts',
  writtenDirectlyInBody: 'effect-enclosing-callable.ts',
} as const;

/** Old copied helper names that must no longer be declared anywhere. */
const RETIRED_COPY_NAMES = [
  'classifyArrayValue',
  'collectName',
  'defaultLibraryDeclaration',
  'inspectActual',
  'markCaptured',
  'markerDeclaration',
  'opaqueReceiverOrigin',
  'ownerChannels',
  'propertyValue',
  'returnBelongsToCallable',
] as const;

/**
 Prefixes that begin a helper declaration in TypeScript source.
 */
const DECLARATION_PREFIXES = [
  'function ',
  'const ',
  'let ',
  'var ',
] as const;

/**
 Characters that continue an identifier after a helper name.
 */
const IDENTIFIER_CONTINUATION_CHARACTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_$';

/**
 Reports whether one source text declares a helper under the supplied name.
 
 @param name - Helper identifier to find.
 
 @param text - Full source text of one product module.
 
 @returns whether a function, const, let, or var declaration binds the name.
 */
function declaresHelper({
  name,
  text,
}: {
  readonly name: string;
  readonly text: string;
},): boolean {
  return DECLARATION_PREFIXES
    .some(function prefixDeclares(prefix,): boolean {
      /**
       Declaration prefix plus helper name searched in module text.
       */
      const marker = `${prefix}${name}`;
      for (
        /**
         Start offset of current candidate declaration.
         */
        let index = text.indexOf(marker,);
        index !== (-1);
        index = text.indexOf(marker, index + marker.length,)
      ) {
        /**
         Character immediately after helper name, empty at end of file.
         */
        const nextCharacter = text.charAt(index + marker.length,);
        if (!IDENTIFIER_CONTINUATION_CHARACTERS.includes(nextCharacter,))
          return true;
      }
      return false;
    },);
}

await describe({
  name: 'analysis helper single ownership',
  concurrency: 1,
  children: [
    it({
      name: 'declares each shared analysis helper in one owning source file',
      fn: async () => {
        /** Product source files, excluding unit tests. */
        const sourceFiles = readdirSync(HELPER_SOURCE_FOLDER,)
          .filter(function productSource(fileName,): boolean {
            return fileName.endsWith('.ts',) && (!fileName.includes('.test.',));
          },)
          .toSorted();
        /** Source text keyed by product module name. */
        const sourceByFile = new Map(sourceFiles.map(function readSource(fileName,): [string, string] {
          return [fileName, readFileSync(resolve(HELPER_SOURCE_FOLDER, fileName,), 'utf8',),];
        },),);
        /** Owner file for each declared helper name. */
        const declarationsByHelper = new Map<string, string[]>();
        for (const helperName of Object.keys(OWNER_BY_HELPER,)) {
          /** Files declaring this helper name. */
          const owners = [...sourceByFile]
            .filter(function declaresOwnedHelper([, source,],): boolean {
              return declaresHelper({ name: helperName, text: source, },);
            },)
            .map(function ownerFile([fileName,],): string {
              return fileName;
            },);
          declarationsByHelper.set(helperName, owners,);
        }
        for (const [helperName, expectedOwner,] of Object.entries(OWNER_BY_HELPER,)) {
          expect(declarationsByHelper.get(helperName,) ?? [],)
            .toEqual([expectedOwner,],);
        }
        /** Duplicate declarations of retired names across product modules. */
        const retiredDeclarations = [...sourceByFile]
          .flatMap(function retiredNames([fileName, source,],): string[] {
            return RETIRED_COPY_NAMES
              .filter(function declared(name,): boolean {
                return declaresHelper({ name, text: source, },);
              },)
              .map(function label(name,): string {
                return `${fileName}:${name}`;
              },);
          },);
        expect(retiredDeclarations,).toEqual([],);
      },
    },),
  ],
},);
