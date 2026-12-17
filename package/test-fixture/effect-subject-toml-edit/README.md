# test-fixture-effect-subject-toml-edit

Source text that really imports `@monochromatic-dev/toml-edit-core`,
read by the `prefer-readonly-parameter-type` oxlint plugin's workspace-source test
(`package/oxlint-plugin/prefer-readonly-parameter-type/src/workspace-source-effect.unit.test.ts`).

`src/cargo/apply-plan.ts`, `src/cargo/deep-equal.ts`, `src/cargo/types.ts` and `src/types.ts`
began as verbatim copies of the retired TypeScript file-enforcer's
`package/file-enforcer/core/src/cargo/apply-plan.ts`,
`package/file-enforcer/core/src/cargo/deep-equal.ts`,
`package/file-enforcer/core/src/cargo/types.ts` and
`package/file-enforcer/core/src/types.ts`
at the source revision `e7b5130459^`,
the parent of the commit that removed the TypeScript file-enforcer
(`git show e7b5130459^:package/file-enforcer/core/src/types.ts` reads the originals).
Only documentation wording in `apply-plan.ts` and `cargo/types.ts` changed since the copy.
The test pins how the effect analysis resolves calls through live workspace source into `toml-edit-core`
without catalog entries,
so the subject must keep calling that package;
nothing here runs and nothing builds,
but `tsconfig.json` is load-bearing for that test:
it extends `@monochromatic-dev/config-typescript/dom`
and must keep `src/cargo/apply-plan.ts` inside the project,
so do not delete it or empty its include list.
