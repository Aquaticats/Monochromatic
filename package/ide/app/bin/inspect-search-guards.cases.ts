// cases for inspect-search-guards.
/**
 The fields every search guard has.
 */
export type GuardBase = {
  readonly name: string;
  readonly native?: boolean;
  readonly integration?: string;
  readonly test: string;
};
/**
 A guard that removes one anchored piece of source.
 */
export type ReplaceGuard = {
  readonly file: string;
  readonly before: string;
  readonly after: string;
  readonly occurrence?: number;
  readonly alter?: undefined;
  readonly control?: undefined;
  readonly failure: string;
} & GuardBase;
/**
 A guard whose removal is a function of the file text, for source that no single anchor describes.
 */
export type AlterGuard = {
  readonly file: string;
  readonly alter: (text: string) => string;
  readonly control?: undefined;
  readonly failure: string;
} & GuardBase;
/**
 A lifecycle control: the unmodified test runs and nothing is removed.
 */
export type ControlGuard = {
  readonly control: true;
  readonly failure?: undefined;
} & GuardBase;
/**
 A search guard: a replacement, a computed alteration, or a control.
 */
export type Guard = ReplaceGuard | AlterGuard | ControlGuard;
/**
 The cases value.
 */
export const cases: Guard[] = [
  {
    name: 'reply-generation',
    file: 'src/search_worker.rs',
    before: 'if current.generation == self.generation {',
    after: 'if true {',
    test: 'unread_reply_identity_must_equal_the_current_generation',
    failure: 'a stale reply crossed the current generation boundary'
  },
  {
    name: 'result-count-limit',
    file: 'src/search_collect.rs',
    before: 'if hits.len() == maximum {',
    after: 'if false {',
    integration: 'search_worker',
    test: 'both_result_streams_stop_at_their_approved_caps',
    failure: 'assertion `left == right` failed'
  },
  {
    name: 'record-limit',
    file: 'src/search_io.rs',
    before: 'if bytes.len() > MAX_SEARCH_RECORD {',
    after: 'if false {',
    test: 'exact_record_limit_has_an_observed_boundary',
    failure: 'record(&mut rejected'
  },
  {
    name: 'scope-containment',
    file: 'src/search_worker/request.rs',
    before: 'workspace.resolve(selected)?',
    after: 'fs::canonicalize(workspace.root().join(selected))?',
    integration: 'search_scope',
    test: 'invalid_scope_is_an_error_and_a_later_valid_scope_recovers',
    failure: 'result.results.paths.is_err()'
  },
  {
    name: 'eof-cancellation',
    file: 'src/search_process.rs',
    alter: function alterText(text: string): string {
      /**
       The start value.
       */
      const start = text.indexOf('        let waited = tokio::select! {');
      /**
       The end value.
       */
      const end = text.indexOf(
        '        if let Some(status) = waited {',
        start
      );
      if ((start === (-1)) || (end < start)) throw new Error('EOF wait cancellation boundary is absent');
      return `${text.slice(
        0,
        start
      )  }        let waited = Some(child.wait().await);\n${
       text.slice(end)}`;
    },
    test: 'cancellation_after_stdout_eof_still_reaps_the_running_child',
    failure: 'EOF must retain cancellation during process wait'
  },
  // Whole-model replacement recreates Slint's repeated rows; this is a lifecycle control, not a custom guard.
  {
    name: 'model-replacement-click',
    native: true,
    test: 'replacement_query_cancels_a_held_result_click',
    control: true
  },
  {
    name: 'pending-open-focus',
    file: 'src/native/navigation/open.rs',
    before: 'if !window.get_search_open() {',
    after: 'if true {',
    occurrence: 1,
    native: true,
    test: 'pending_file_open_does_not_steal_search_input_focus',
    failure: 'asynchronous source install stole query focus'
  },
  // The search box's clear control reports the emptied query, so the results are removed with it.
  {
    name: 'clear-reports-edit',
    file: 'ui/query-input.slint',
    before: '        root.edited("");\n',
    after: '',
    native: true,
    test: 'search_clear_cell_is_48px_clears_the_query_and_results_and_keeps_focus',
    failure: 'clearing the query left search results'
  },
  // Through element handles: the clear control's default action clears, and result rows report selection.
  {
    name: 'a11y-clear-default-action',
    file: 'ui/query-input.slint',
    before: 'accessible-action-default => { root.clear(); }',
    after: '',
    native: true,
    test: 'search_box_and_clear_control_expose_role_label_value_and_actions',
    failure: "the clear control's default action did not clear the search box"
  },
  {
    name: 'a11y-result-selected',
    file: 'ui/search.slint',
    before: 'accessible-item-selected: selected;',
    after: 'accessible-item-selected: false;',
    native: true,
    test: 'search_results_report_role_name_position_and_the_selected_result',
    failure: 'does not report selected = true'
  },
  // Answers of 2026-10-06. Selected box text takes the ink chosen from the fill, which the panel passes on.
  {
    name: 'box-selected-ink',
    file: 'ui/query-input.slint',
    before: 'selection-foreground-color: root.enabled ? root.selected-ink',
    after: 'selection-foreground-color: root.enabled ? Palette.accent-foreground',
    native: true,
    test: 'search_box_selection_uses_the_ink_chosen_from_the_fill_in_both_schemes',
    failure: 'dark: selected text is not drawn in light ink'
  },
  {
    name: 'search-box-ink-passed',
    file: 'ui/search.slint',
    before: '                selected-ink: root.selected-ink;\n                accessible-description: root.result-detail;\n',
    after: '                accessible-description: root.result-detail;\n',
    native: true,
    test: 'search_box_selection_uses_the_ink_chosen_from_the_fill_in_both_schemes',
    failure: 'dark: selected text is not drawn in light ink'
  },
  // The clear plate covers the whole 48px cell, and its boundary is translucent, so the box's border shows through.
  {
    name: 'plate-whole-cell',
    file: 'ui/query-input.slint',
    before: '                    width: 100%;\n                    height: 100%;\n                    border-radius: 4px;\n',
    after: '                    width: 32px;\n                    height: 32px;\n                    border-radius: 4px;\n',
    native: true,
    test: 'search_clear_control_marks_hover_and_press_by_fill_and_boundary',
    failure: 'hover did not fill the whole cell with a plate and a one-pixel boundary'
  },
  {
    name: 'plate-translucent',
    file: 'ui/query-input.slint',
    before: 'border-color: Palette.foreground.with-alpha(clear-touch.pressed ? 0.8 : 0.5);',
    after: 'border-color: Palette.foreground;',
    native: true,
    test: 'search_clear_control_marks_hover_and_press_by_fill_and_boundary',
    failure: "under hover the box's border does not show through the plate's boundary"
  },
  // Result rows carry their names once, and the query box describes the result count.
  {
    name: 'a11y-result-text-hidden',
    file: 'ui/search.slint',
    before: '                        // The row carries its path and detail as name and description; its texts are not read again.\n                        accessible-role: none;\n',
    after: '',
    native: true,
    test: 'search_results_report_role_name_position_and_the_selected_result',
    failure: 'is named by 2 elements in its list'
  },
  {
    name: 'a11y-search-count',
    file: 'ui/search.slint',
    before: '                accessible-description: root.result-detail;\n',
    after: '',
    native: true,
    test: 'search_box_description_counts_the_results',
    failure: "after setting the query the search box's description is not the expected count text"
  },
  {
    name: 'same-file-focus',
    file: 'src/native/navigation/open.rs',
    before: 'if !window.get_search_open() {',
    after: 'if true {',
    occurrence: 0,
    native: true,
    test: 'pending_file_open_does_not_steal_search_input_focus',
    failure: 'same-file request stole query focus'
  },
];
