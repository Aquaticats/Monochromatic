/**
 Planted defects for the dependent-version invariants, spread into the list in `planted-controls.ts`.
 Each `from` must occur exactly once in its file.
 */
import type { Plant } from './planted-table.ts';

/**
 The package folder of the crate that declares every file this table edits: the file is named by the crate
 that declares it and by the module its own name carries, never by the folder it stands in.
 */
const DEPENDENT_VERSION_CRATE = 'package/dependent-version-bump-check/core-rust';

/**
 A nested key is rewritten, a subpath import is missed, and an escaped quote ends a string literal.
 */
export const dependentVersionPlants: readonly Plant[] = [
  {
    name: 'a nested version key is rewritten',
    crate: DEPENDENT_VERSION_CRATE,
    module: 'dependent_version_text',
    edits: [{
      from: 'if depth == 1',
      to: 'if depth >= 1'
    }],
  },
  {
    name: 'a subpath import is missed',
    crate: DEPENDENT_VERSION_CRATE,
    module: 'dependent_version_imports',
    edits: [{
      from: "(following == Some(&quote) || following == Some(&b'/'))",
      to: '(following == Some(&quote))'
    }],
  },
  {
    name: 'an escaped quote ends a string literal',
    crate: DEPENDENT_VERSION_CRATE,
    module: 'dependent_version_text',
    edits: [{
      from: 'escaped = true;',
      to: 'escaped = false;'
    }],
  },
];
