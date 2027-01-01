# test-fixture-effect-subject-toml-edit

Source text that really imports `@monochromatic-dev/toml-edit-core`,
read by the `prefer-readonly-parameter-type` oxlint plugin's workspace-source test
(`package/oxlint-plugin/prefer-readonly-parameter-type/src/workspace-source-effect.unit.test.ts`).

At source revision `e7b5130459^`,
the parent of the commit that removed the TypeScript file-enforcer,
the copied files were:

- `src/cargo/apply-plan.ts` from `package/file-enforcer/core/src/cargo/apply-plan.ts`;
- `src/cargo/deep-equal.ts` from `package/file-enforcer/core/src/cargo/deep-equal.ts`;
- `src/cargo/types.ts` from `package/file-enforcer/core/src/cargo/types.ts`;
- `src/types.ts` from `package/file-enforcer/core/src/types.ts`.

`git show e7b5130459^:package/file-enforcer/core/src/types.ts` reads the originals.
Only documentation wording in `apply-plan.ts` and `cargo/types.ts` changed since the copy.
The effect test pins how the effect analysis resolves calls through live workspace source into `toml-edit-core`
without catalog entries,
so the subject must keep calling that package.
`src/cargo/apply-plan.unit.test.ts` also runs the planner copy on its own;
nothing here builds,
but `tsconfig.json` is load-bearing for the effect-analysis test:
it extends `@monochromatic-dev/config-typescript/dom`
and must keep `src/cargo/apply-plan.ts` inside the project,
so do not delete it or empty its include list.
