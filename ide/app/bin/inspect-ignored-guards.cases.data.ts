// Cases data for inspect-ignored-guards.
/**
 The fields every guard has: the edit that removes it and the test that must then fail.
 */
export type GuardBase = {
  readonly name: string;
  readonly file: string;
  readonly before: string;
  readonly after: string;
  readonly test: string;
  readonly failure: string;
};

/**
 A guard whose test is a unit test of the window binary, run by nextest.
 */
export type NativeGuard = {
  readonly native: true;
  readonly lib?: undefined;
  readonly integration?: undefined;
} & GuardBase;

/**
 A guard whose test is a unit test of the library.
 */
export type LibraryGuard = {
  readonly native?: undefined;
  readonly lib: true;
  readonly integration?: undefined;
} & GuardBase;

/**
 A guard whose test is in one integration test file.
 */
export type IntegrationGuard = {
  readonly native?: undefined;
  readonly lib?: undefined;
  readonly integration: string;
} & GuardBase;

/**
 A guard: the edit that removes it and the one test that must then fail.
 */
export type Guard = NativeGuard | LibraryGuard | IntegrationGuard;

/**
 The equality value.
 */
export const equality = 'assertion `left == right` failed';

/**
 The matcher value.
 */
export const matcher = 'git_ignore::tests::';

/**
 The tree value.
 */
export const tree = 'file_tree_ignored';

/**
 The worker value.
 */
export const worker = 'directory_worker_ignored';

/**
 The rows value.
 */
export const rows = 'native::ignored_row_tests::';

/**
 The cases value.
 */
export const cases: Guard[] = [
  // The dimmed name: present, at 0.8, and on the name only.
  {
    name: 'dim-name',
    file: 'ui/tree.slint',
    before: 'opacity: entry.ignored ? root.ignored-opacity : 1;',
    after: 'opacity: 1;',
    native: true,
    test: `${rows  }ignored_names_are_drawn_at_eighty_percent_with_measured_contrast`,
    failure: 'is not the plain ink at 0.8 opacity over the fill'
  },
  {
    name: 'dim-opacity-value',
    file: 'ui/tree.slint',
    before: 'private property <float> ignored-opacity: 0.8;',
    after: 'private property <float> ignored-opacity: 0.6;',
    native: true,
    test: `${rows  }ignored_names_are_drawn_at_eighty_percent_with_measured_contrast`,
    failure: 'is not the plain ink at 0.8 opacity over the fill'
  },
  {
    name: 'dim-badge',
    file: 'ui/tree.slint',
    before: '                    // The arrow repeats the expanded state and the badge the shortcut in the description.\n',
    after: '                    opacity: entry.ignored ? 0.8 : 1;\n',
    native: true,
    test: `${rows  }ignored_names_are_drawn_at_eighty_percent_with_measured_contrast`,
    failure: 'of an ignored row is dimmed'
  },
  // The second channel: the accessible label, and the flag the model carries to it.
  {
    name: 'a11y-ignored-label',
    file: 'ui/tree.slint',
    before: 'accessible-label: entry.ignored ? entry.label + ", ignored by git" : entry.label;',
    after: 'accessible-label: entry.label;',
    native: true,
    test: `${rows  }ignored_rows_are_flagged_in_the_model_and_named_in_the_accessibility_tree`,
    failure: 'should be labelled'
  },
  {
    name: 'model-flag',
    file: 'src/native/navigation/present.rs',
    before: 'ignored: row.ignored,',
    after: 'ignored: false,',
    native: true,
    test: `${rows  }ignored_rows_are_flagged_in_the_model_and_named_in_the_accessibility_tree`,
    failure: equality
  },
  {
    name: 'row-flag',
    file: 'src/file_tree/rows.rs',
    before: 'ignored = answer.names.contains(&entry.name);',
    after: 'ignored = answer.names.is_empty() && false;',
    integration: tree,
    test: 'rows_are_marked_from_the_answer_of_their_own_directory',
    failure: equality
  },
  // The answer travels with its listing and is dropped with it.
  {
    name: 'stale-answer-dropped',
    file: 'src/file_tree/requests.rs',
    before: '        if !current {',
    after: '        if false && !current {',
    integration: tree,
    test: 'a_stale_reply_cannot_install_its_answer',
    failure: 'the superseded reply is reported as not applied'
  },
  {
    name: 'worker-answer',
    file: 'src/directory_worker.rs',
    before: 'Ok(entries) => matcher.evaluate(request.path(), entries),',
    after: 'Ok(_entries) => IgnoreAnswer::default(),',
    integration: worker,
    test: 'listed_rows_carry_what_the_rule_files_say',
    failure: 'file, anchored and directory patterns dim'
  },
  {
    name: 'worker-reply',
    file: 'src/directory_worker.rs',
    before: 'reply.result, reply.ignores)',
    after: 'reply.result, IgnoreAnswer::default())',
    integration: worker,
    test: 'listed_rows_carry_what_the_rule_files_say',
    failure: 'file, anchored and directory patterns dim'
  },
  // Refresh: stamps raise the flag, and an edited rule file is compiled again.
  {
    name: 'refresh-flag',
    file: 'src/file_tree/listing.rs',
    before: 'self.ignore_sources_changed = true;',
    after: 'self.ignore_sources_changed = false;',
    integration: tree,
    test: 'only_changed_rule_stamps_raise_the_reread_flag',
    failure: 'a different .gitignore stamp raises it'
  },
  {
    name: 'refresh-flag-reader',
    file: 'src/file_tree/listing.rs',
    before: 'self.ignore_sources_changed = true;',
    after: 'self.ignore_sources_changed = false;',
    integration: worker,
    test: 'a_changed_gitignore_changes_the_rows_and_raises_the_reread_flag',
    failure: 'the stamp of the root'
  },
  {
    name: 'refresh-recompile',
    file: 'src/git_ignore.rs',
    before: '&& found.stamp == stamp',
    after: '&& found.root == root',
    lib: true,
    test: `${matcher  }an_edited_rule_file_is_compiled_again_and_changes_the_stamps`,
    failure: equality
  },
  {
    name: 'refresh-recompile-reader',
    file: 'src/git_ignore.rs',
    before: '&& found.stamp == stamp',
    after: '&& found.root == root',
    integration: worker,
    test: 'a_changed_gitignore_changes_the_rows_and_raises_the_reread_flag',
    failure: 'the root listing follows the new rules at once'
  },
  {
    name: 'refresh-recompile-window',
    file: 'src/git_ignore.rs',
    before: '&& found.stamp == stamp',
    after: '&& found.root == root',
    native: true,
    test: `${rows  }a_changed_gitignore_dims_and_undims_rows_while_the_window_runs`,
    failure: 'did not reach the expected state'
  },
  // Git's rules: nested files, negation across files, ignored directories, the work tree's top, exclude files.
  {
    name: 'nested-gitignore',
    file: 'src/git_ignore.rs',
    before: 'levels.reverse();',
    after: 'levels.reverse();\n        levels.truncate(1);',
    lib: true,
    test: `${matcher  }nested_gitignore_applies_below_its_folder_and_overrides_above`,
    failure: 'the nested pattern applies'
  },
  {
    name: 'negation-across-files',
    file: 'src/git_ignore.rs',
    before: 'Match::Whitelist(_) => return false,',
    after: 'Match::Whitelist(_) => {}',
    lib: true,
    test: `${matcher  }nested_gitignore_applies_below_its_folder_and_overrides_above`,
    failure: 'the nested negation un-ignores keep.tmp'
  },
  {
    name: 'ignored-directory-contents',
    file: 'src/git_ignore.rs',
    before: 'if decide(rules.into_iter(), level, true) {',
    after: 'if false && decide(rules.into_iter(), level, true) {',
    lib: true,
    test: `${matcher  }a_file_below_an_ignored_directory_cannot_be_re_included`,
    failure: 'the negation of build/keep.txt does not help'
  },
  {
    name: 'work-tree-top',
    file: 'src/git_ignore.rs',
    before: 'if candidate == repository.top {',
    after: 'if true {',
    lib: true,
    test: `${matcher  }rules_apply_from_the_top_of_the_work_tree_and_stop_at_a_nested_repository`,
    failure: 'the project folder is below the work tree'
  },
  {
    name: 'exclude-file',
    file: 'src/git_ignore.rs',
    before: 'repository.common_dir.join("info").join("exclude")',
    after: 'repository.common_dir.join("info").join("excluded")',
    lib: true,
    test: `${matcher  }exclude_file_and_global_file_apply_below_gitignore`,
    failure: 'exclude and global rules apply'
  },
  {
    name: 'global-file',
    file: 'src/git_ignore.rs',
    before: 'let global_file = self.global(Instant::now());',
    after: 'let global_file: Option<PathBuf> = None;',
    lib: true,
    test: `${matcher  }exclude_file_and_global_file_apply_below_gitignore`,
    failure: 'exclude and global rules apply'
  },
  {
    name: 'entry-bound',
    file: 'src/git_ignore.rs',
    before: 'if entries.len() > MAX_ENTRIES {',
    after: 'if entries.len() > MAX_ENTRIES * 100 {',
    lib: true,
    test: `${matcher  }a_directory_over_the_entry_bound_dims_nothing`,
    failure: 'answer.names.is_empty()'
  },
  // A tracked file that matches a pattern: the index is not read, so it is ignored (the documented difference).
  {
    name: 'pattern-decides',
    file: 'src/git_ignore.rs',
    before: 'Match::Ignore(_) => return true,',
    after: 'Match::Ignore(_) => return false,',
    lib: true,
    test: `${matcher  }a_file_that_matches_a_pattern_is_ignored_whether_or_not_git_tracks_it`,
    failure: equality
  },
  // The watch: a rule file edited in place reports its folder, and no other file's edit does.
  {
    name: 'rule-file-notifies',
    file: 'src/change_watch/record.rs',
    before: '&& is_ignore_rule_file(path)',
    after: '&& false',
    integration: 'change_watch',
    test: 'entries::an_ignore_rule_file_edited_in_place_reports_its_folder_and_other_files_do_not',
    failure: 'an in-place edit of .gitignore was not reported'
  },
  {
    name: 'exclude-file-notifies',
    file: 'src/change_watch/record.rs',
    before: '&& named(info, "info")',
    after: '&& named(info, "infos")',
    integration: 'change_watch',
    test: 'entries::an_ignore_rule_file_edited_in_place_reports_its_folder_and_other_files_do_not',
    failure: 'an in-place edit of info/exclude was not reported'
  },
  {
    name: 'ordinary-edit-silent',
    file: 'src/change_watch/record.rs',
    before: 'if named(Some(path), ".gitignore") {',
    after: 'if true {',
    integration: 'change_watch',
    test: 'entries::an_ignore_rule_file_edited_in_place_reports_its_folder_and_other_files_do_not',
    failure: 'a content edit of an ordinary file reported its folder'
  },
  // Not a git repository: nothing is dimmed, in the matcher, the reader and the window.
  {
    name: 'no-work-tree',
    file: 'src/git_ignore/repository.rs',
    before: '\n    return None;\n}',
    after: '\n    return Some(Repository {\n        top: directory.to_path_buf(),\n        common_dir: directory.join(".git"),\n    });\n}',
    lib: true,
    test: `${matcher  }outside_a_work_tree_nothing_is_ignored`,
    failure: equality
  },
  {
    name: 'no-work-tree-reader',
    file: 'src/git_ignore/repository.rs',
    before: '\n    return None;\n}',
    after: '\n    return Some(Repository {\n        top: directory.to_path_buf(),\n        common_dir: directory.join(".git"),\n    });\n}',
    integration: worker,
    test: 'outside_a_git_work_tree_nothing_is_dimmed',
    failure: 'session.dimmed().is_empty()'
  },
  {
    name: 'no-work-tree-window',
    file: 'src/git_ignore/repository.rs',
    before: '\n    return None;\n}',
    after: '\n    return Some(Repository {\n        top: directory.to_path_buf(),\n        common_dir: directory.join(".git"),\n    });\n}',
    native: true,
    test: `${rows  }outside_a_work_tree_no_row_is_flagged_or_named_ignored`,
    failure: 'is flagged'
  },
];
