/**
 Planted defects for the Markdown policy's invariants, spread into the list in `planted-controls.ts`.
 Each `from` must occur exactly once in its file.
 */
import type { Plant } from './planted-table.ts';

/**
 The package folder of the crate that declares every file this table edits: the file is named by the crate
 that declares it and by the module its own name carries, never by the folder it stands in.
 */
const WRAPPER_CRATE = 'package/git-policy/cli';

/**
 Linter output, event path and configuration defects, one per invariant.
 */
export const markdownPlants: readonly Plant[] = [
  {
    name: 'a linter finding of another severity is accepted',
    crate: WRAPPER_CRATE,
    module: 'markdown_linter_output',
    edits: [{
      from: 'if finding.severity != Severity::Warn {',
      to: 'if false && finding.severity != Severity::Warn {',
    }],
  },
  {
    name: 'an empty fixed source for a file that is not empty is used',
    crate: WRAPPER_CRATE,
    module: 'markdown_linter_output',
    edits: [{
      from: 'if run.fixed.is_empty() && !input.is_empty() {',
      to: 'if run.fixed.is_empty() && input.is_empty() {',
    }],
  },
  {
    name: 'a finding of a rule whose name only ends like the selected one is used',
    crate: WRAPPER_CRATE,
    module: 'markdown_linter_output',
    edits: [{
      from: 'if code.strip_prefix("markdown/") == Some(markdown_rule_name(*rule)) {',
      to: 'if code.ends_with(markdown_rule_name(*rule)) {',
    }],
  },
  {
    name: 'the last label of a finding gives its position',
    crate: WRAPPER_CRATE,
    module: 'markdown_linter_output',
    edits: [{
      from: 'let Some(label) = finding.labels.first() else {',
      to: 'let Some(label) = finding.labels.last() else {',
    }],
  },
  {
    name: 'a name that is not UTF-8 keeps no exact bytes',
    crate: WRAPPER_CRATE,
    module: 'repository_path_in_an_event',
    edits: [{
      from: 'exact: Some(bytes.to_vec()),',
      to: 'exact: None,'
    }],
  },
  {
    name: 'base64 fills the padding of a two-byte group',
    crate: WRAPPER_CRATE,
    module: 'repository_path_in_an_event',
    edits: [{
      from: 'if group.len() > 2 {',
      to: 'if group.len() > 1 {'
    }],
  },
  {
    name: 'only the first exclude pattern reaches the linter configuration',
    crate: WRAPPER_CRATE,
    module: 'markdown_linter_config',
    edits: [{
      from: 'for pattern in exclude {',
      to: 'for pattern in exclude.iter().take(1) {'
    }],
  },
];
