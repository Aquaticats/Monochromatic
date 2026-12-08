/**
 Planted defects for the dependent-version invariants, spread into the list in `planted-controls.ts`.
 Each `from` must occur exactly once in its file.
 */
import type { Plant } from './planted-table.ts';

/**
 A nested key is rewritten, a subpath import is missed, and an escaped quote ends a string literal.
 */
export const dependentVersionPlants: readonly Plant[] = [
  {
    name: 'a nested version key is rewritten',
    file: 'package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_text.rs',
    edits: [{
      from: 'if depth == 1',
      to: 'if depth >= 1'
    }],
  },
  {
    name: 'a subpath import is missed',
    file: 'package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_imports.rs',
    edits: [{
      from: "(following == Some(&quote) || following == Some(&b'/'))",
      to: '(following == Some(&quote))'
    }],
  },
  {
    name: 'an escaped quote ends a string literal',
    file: 'package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_text.rs',
    edits: [{
      from: 'escaped = true;',
      to: 'escaped = false;'
    }],
  },
];
