/**
 Regression cases for applying a Cargo manifest plan.
 *
 * @module
 */

import {
  describe,
  expect,
  it,
} from '../../../../test-harness/core/src/index.ts';
import {
  parseTomlEdit,
  tomlHas,
} from '@monochromatic-dev/toml-edit-core/ts';

import { applyCargoPlan, } from './apply-plan.ts';
import type { CargoManifestPlan, } from './types.ts';

/** Manifest text with a package table and no workspace table. */
const PACKAGE_CONTENT = '[package]\nname = "x"\n';

await describe({
  name: applyCargoPlan.name,
  children: [
    it({
      name: 'does not append an absent block whose table an enforcement creates',
      fn: async () => {
        /** Enforcement that creates the table the block targets. */
        const plan: CargoManifestPlan = {
          enforcements: [{
            guardPath: ['package',],
            path: ['workspace', 'members',],
            value: [],
          },],
          blocks: [{
            absentPath: ['workspace',],
            text: '[workspace]\n',
          },],
        };
        /** Manifest text after applying the plan. */
        const result = applyCargoPlan({
          content: PACKAGE_CONTENT,
          plan,
        },);
        /** Parsed result, which must remain valid TOML. */
        const parsed = parseTomlEdit({ source: result, },);
        expect(tomlHas({ edit: parsed, path: ['workspace', 'members',], },),).toBe(true,);
        expect(result,).not.toContain('[workspace]',);
      },
    },),
    it({
      name: 'still appends an absent block when no enforcement creates its table',
      fn: async () => {
        /** Plan whose block targets a table neither tree contains. */
        const plan: CargoManifestPlan = {
          enforcements: [],
          blocks: [{
            absentPath: ['workspace',],
            text: '[workspace]\n',
          },],
        };
        /** Manifest text after applying the plan. */
        const result = applyCargoPlan({
          content: PACKAGE_CONTENT,
          plan,
        },);
        /** Parsed result, which must remain valid TOML. */
        const parsed = parseTomlEdit({ source: result, },);
        expect(tomlHas({ edit: parsed, path: ['workspace',], },),).toBe(true,);
        expect(result,).toContain('[workspace]',);
      },
    },),
  ],
},);
