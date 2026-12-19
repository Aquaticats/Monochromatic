import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  SemanticBridgeError,
  semanticEvidenceWarning,
} from '../dist/final/node/index.mjs';

/** Source outside every configured TypeScript project, like a standalone script excluded by its tsconfig. */
const FILE = '/repo/package/example/standalone.ts';

await describe({
  name: semanticEvidenceWarning.name,
  children: [
    it({
      name: 'reports project-not-found on one line without a stack trace',
      fn: async () => {
        const warning = semanticEvidenceWarning({
          fileName: FILE,
          error: new SemanticBridgeError({
            reason: 'project-not-found',
            message: `TypeScript found no configured project for ${FILE}.`,
          },),
        },);
        expect(warning,).toBe(
          `semantic evidence unavailable for ${FILE}: project-not-found: SemanticBridgeError: TypeScript found no configured project for ${FILE}.`,
        );
        expect(warning.split('\n',).length,).toBe(1,);
      },
    },),
    it({
      name: 'keeps the stack trace for another bridge failure',
      fn: async () => {
        const warning = semanticEvidenceWarning({
          fileName: FILE,
          error: new SemanticBridgeError({
            reason: 'api-unavailable',
            message: 'TypeScript API stopped.',
          },),
        },);
        expect(warning,).toContain('api-unavailable: SemanticBridgeError: TypeScript API stopped.');
        expect(warning,).toContain('\n    at ');
      },
    },),
  ],
},);
