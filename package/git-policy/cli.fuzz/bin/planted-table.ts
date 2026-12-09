/**
 Defects the planted-control run applies, one per invariant family.
 */
import { dependentVersionPlants } from './planted-dependent-version.ts';
import { markdownPlants } from './planted-markdown.ts';

/**
 The package folder of the crate that declares every file this table edits: the file is named by the crate
 that declares it and by the module its own name carries, never by the folder it stands in.
 */
const WRAPPER_CRATE = 'package/git-policy/cli';

/**
 One defect: its name, the crate that declares the file it edits and that file's own name, and the edits, each of which
 must match exactly once in that file.

 The file is named by its crate and by its own name rather than by the folder it stands in: the wrapper's split moves the
 folder of every source file it names and keeps each file's name, and this table is read outside the crate it edits.
 */
export type Plant = {
  readonly name: string;
  /**
   The package folder of the crate that declares the file.
   */
  readonly crate: string;
  /**
   The file's own name without `.rs`, which the crate's source folder carries once: the module's name too, unless a
   `#[path]` attribute renames the module.
   */
  readonly module: string;
  readonly edits: readonly {
    readonly from: string;
    readonly to: string;
  }[];
};

/**
 Defects with observable behavior, one per invariant family.
 Each `from` must occur exactly once so a control cannot silently stop applying.
 Removing a flag from a mutation list alone changes nothing, because unlisted flags already
 require configuration; the first plant therefore also lists the flag as presentation.
 */
export const plants: readonly Plant[] = [
  {
    name: 'PID file text keeps trailing whitespace before the pid prefix is read',
    crate: WRAPPER_CRATE,
    module: 'index_lock_evidence',
    edits: [{
      from: 'let trimmed: &str = crate::foundation::js_text::trim_javascript_end(text);',
      to: 'let trimmed: &str = text;'
    }],
  },
  {
    name: 'start ticks past the safe integers are accepted',
    crate: WRAPPER_CRATE,
    module: 'process_start',
    edits: [{
      from: 'if ticks > crate::foundation::json_record::MAX_SAFE_INTEGER {',
      to: 'if ticks > i64::MAX {'
    }],
  },
  {
    name: 'branch -d is treated as a presentation letter',
    crate: WRAPPER_CRATE,
    module: 'config_loading',
    edits: [
      {
        from: 'b"cCdDfmMut"',
        to: 'b"cCDfmMut"'
      },
      {
        from: 'b"vqrai"',
        to: 'b"vqraid"'
      },
    ],
  },
  {
    name: 'a bare git skips configuration',
    crate: WRAPPER_CRATE,
    module: 'config_loading',
    edits: [{
      from: 'if layout.outcome == GlobalOutcome::NoCommand {\n        return ConfigLoading::Required;',
      to: 'if layout.outcome == GlobalOutcome::NoCommand {\n        return ConfigLoading::Skip;',
    }],
  },
  {
    name: 'a separated global value is not consumed',
    crate: WRAPPER_CRATE,
    module: 'global_arguments',
    // `is_value = true;` alone occurs twice in this file: here in `global_scan`, where the value a separated option takes
    // must not be read as a command, and in `directory_changes`, which skips a `-C` value. The `continue;` beside it is
    // what makes the plant unique, and it was measured on 2026-11-29: planted in `directory_changes` instead, every
    // generator control still passes, which is why the needle names this site.
    edits: [{
      from: 'is_value = true;\n            continue;',
      to: 'is_value = false;\n            continue;'
    }],
  },
  {
    name: 'warn is read as error',
    crate: WRAPPER_CRATE,
    module: 'names_of_the_built_in_policies',
    edits: [{
      from: 'if name == "warn" {\n        return Some(Severity::Warn);',
      to: 'if name == "warn" {\n        return Some(Severity::Error);',
    }],
  },
  {
    name: 'the landing section is rejected as unknown',
    crate: WRAPPER_CRATE,
    module: 'config_parse',
    edits: [{
      from: 'key == "hooks" || key == "indexLock" || key == "landing"',
      to: 'key == "hooks" || key == "indexLock"',
    }],
  },
  {
    name: 'a control spelling is removed anywhere in a region read without a table',
    crate: WRAPPER_CRATE,
    module: 'wrapper_invocation',
    edits: [{
      from: 'break;',
      to: 'continue;'
    }],
  },
  {
    name: 'keep-going is removed without being recorded',
    crate: WRAPPER_CRATE,
    module: 'wrapper_controls',
    edits: [{
      from: 'ControlMeaning::KeepGoing => controls.keep_going = true,',
      to: 'ControlMeaning::KeepGoing => controls.keep_going = false,',
    }],
  },
  {
    name: 'a publishing push skips the manual-push gate',
    crate: WRAPPER_CRATE,
    module: 'wrapped_command',
    edits: [{
      from: 'if any_policy_applies(&gate_request, gated.as_slice()) {',
      to: 'if false {',
    }],
  },
  {
    name: 'object content past its declared size is accepted',
    crate: WRAPPER_CRATE,
    module: 'candidate_batch',
    edits: [{
      from: String.raw`if terminator[0] != b'\n' {`,
      to: 'if false {'
    }],
  },
  {
    name: 'an object reply for another object is accepted',
    crate: WRAPPER_CRATE,
    module: 'candidate_batch',
    edits: [{
      from: 'if requested.is_some() && requested.as_ref() != Some(&object) {',
      to: 'if false {',
    }],
  },
  {
    name: 'a path whose index records changed is left out of the staged delta',
    crate: WRAPPER_CRATE,
    module: 'candidate_stage',
    edits: [{
      from: 'if later != Some(*records) {',
      to: 'if later.is_none() {'
    }],
  },
  {
    name: 'a rules file named with .. is accepted',
    crate: WRAPPER_CRATE,
    module: 'config_rules_file',
    edits: [{
      from: 'if component == "." || component == ".." {',
      to: 'if component == "." {',
    }],
  },
  {
    name: 'an owner token naming PID 0 is accepted',
    crate: WRAPPER_CRATE,
    module: 'worktree_copy_owner',
    edits: [{
      from: 'if pid < 1 {',
      to: 'if false {',
    }],
  },
  {
    name: 'a claim naming PID 0 is accepted',
    crate: WRAPPER_CRATE,
    module: 'single_owner_claim_record',
    edits: [{
      from: 'if pid <= 0 {',
      to: 'if pid < 0 {',
    }],
  },
  {
    name: 'the start time is read from the field before it',
    crate: WRAPPER_CRATE,
    module: 'process_identity',
    edits: [{
      from: 'const LINUX_START_FIELD_INDEX: usize = 19;',
      to: 'const LINUX_START_FIELD_INDEX: usize = 18;'
    }],
  },
  {
    name: 'extra final line feeds are kept',
    crate: WRAPPER_CRATE,
    module: 'policy_final_newline',
    edits: [{
      from: 'if content_end + 1 == bytes.len() {',
      to: 'if content_end < bytes.len() {',
    }],
  },
  ...dependentVersionPlants,
  ...markdownPlants,
];
