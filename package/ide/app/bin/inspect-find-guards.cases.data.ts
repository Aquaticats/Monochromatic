// Cases data for inspect-find-guards.
/**
 A guard: the edit that removes it and the test that must then fail.
 */
export type Guard = {
  readonly name: string;
  readonly file: string;
  readonly before: string;
  readonly after: string;
  readonly occurrence?: number;
  readonly integration?: string;
  readonly native?: boolean;
  readonly test: string;
  readonly failure: string;
};

/**
 The equality value.
 */
export const equality = 'assertion `left == right` failed';

/**
 The clear cell value.
 */
export const clearCell = 'find_clear_cell_is_48px_and_every_part_of_it_clears';

/**
 The clear edges value.
 */
export const clearEdges = 'find_clear_cell_ends_at_its_edges_and_hides_without_focus_or_text';

/**
 The cases value.
 */
export const cases: Guard[] = [
  // Reply identity: each component of the three-part tag is removed separately.
  {
    name: 'identity-file',
    file: 'src/find_worker.rs',
    before: 'return self.file == wanted.file',
    after: 'return true',
    test: 'reply_for_another_file_generation_is_rejected',
    failure: 'a reply for another file generation was accepted'
  },
  {
    name: 'identity-revision',
    file: 'src/find_worker.rs',
    before: '&& self.revision == wanted.revision',
    after: '&& true',
    test: 'reply_for_another_content_revision_is_rejected',
    failure: 'a reply for another content revision was accepted'
  },
  {
    name: 'identity-query',
    file: 'src/find_worker.rs',
    before: '&& self.query == wanted.query',
    after: '&& true',
    test: 'reply_for_another_query_is_rejected',
    failure: 'a reply for another query was accepted'
  },
  {
    name: 'cancel-wants-nothing',
    file: 'src/find_worker.rs',
    before: '        self.wanted = None;\n',
    after: '',
    test: 'reply_after_cancel_is_rejected',
    failure: 'a reply was accepted after cancellation'
  },
  // The same comparison through a real worker thread: latest request, reload, and navigation.
  {
    name: 'latest-request-wins',
    file: 'src/find_worker.rs',
    before: '&& self.query == wanted.query',
    after: '&& true',
    integration: 'find_worker',
    test: 'newest_request_wins_over_running_and_waiting_requests',
    failure: 'a reply for a superseded query was returned'
  },
  {
    name: 'reload-retag',
    file: 'src/find_worker.rs',
    before: '&& self.revision == wanted.revision',
    after: '&& true',
    integration: 'find_worker',
    test: 'reload_retags_requests_with_the_new_revision',
    failure: equality
  },
  {
    name: 'navigation-retag',
    file: 'src/find_worker.rs',
    before: 'return self.file == wanted.file',
    after: 'return true',
    integration: 'find_worker',
    test: 'navigation_retags_requests_with_the_new_file_generation',
    failure: 'a reply for the previous file was returned'
  },
  {
    name: 'navigable-query',
    file: 'src/find_worker.rs',
    before: '&& self.query == wanted.query',
    after: '&& true',
    integration: 'find_navigation',
    test: 'results_are_navigable_only_for_their_exact_identity',
    failure: 'matches from a superseded query were navigable'
  },
  // Painting validity: accepted results describe exactly one file generation and revision.
  {
    name: 'paint-file',
    file: 'src/find_navigation.rs',
    before: 'if self.identity.file == file && ',
    after: 'if ',
    integration: 'find_navigation',
    test: 'results_are_painted_only_for_their_file_generation_and_revision',
    failure: 'matches from another file generation were painted'
  },
  {
    name: 'paint-revision',
    file: 'src/find_navigation.rs',
    before: ' && self.identity.revision == revision {',
    after: ' {',
    integration: 'find_navigation',
    test: 'results_are_painted_only_for_their_file_generation_and_revision',
    failure: 'matches from another content revision were painted'
  },
  // Matching semantics and bounds.
  {
    name: 'empty-query',
    file: 'src/find.rs',
    before: 'if query.is_empty() {',
    after: 'if false {',
    occurrence: 0,
    integration: 'find',
    test: 'empty_query_matches_nothing',
    failure: equality
  },
  {
    name: 'literal-escape',
    file: 'src/find.rs',
    before: 'RegexBuilder::new(&escape(query))',
    after: 'RegexBuilder::new(query)',
    integration: 'find',
    test: 'regex_metacharacters_are_literal',
    failure: equality
  },
  {
    name: 'case-folding',
    file: 'src/find.rs',
    before: 'builder.case_insensitive(true);',
    after: 'builder.case_insensitive(false);',
    integration: 'find_reference',
    test: 'plain_matcher_differs_from_browser_reference_only_in_pinned_cases',
    failure: "the plain matcher's differences from the browser reference changed"
  },
  {
    name: 'match-limit',
    file: 'src/find.rs',
    before: 'if ranges.len() == limit {',
    after: 'if false {',
    integration: 'find',
    test: 'match_count_is_bounded_and_reports_truncation',
    failure: 'matches beyond the limit were retained'
  },
  {
    name: 'query-limit',
    file: 'src/find.rs',
    before: 'if length > MAX_FIND_QUERY_CHARS {',
    after: 'if false {',
    integration: 'find',
    test: 'query_length_is_bounded_with_a_diagnostic',
    failure: 'an over-long query was accepted'
  },
  {
    name: 'source-limit',
    file: 'src/find.rs',
    before: 'if bytes > source_bytes {',
    after: 'if false {',
    integration: 'find',
    test: 'source_size_is_bounded_with_a_diagnostic',
    failure: 'source above the bound was searched'
  },
  // Paint inputs.
  {
    name: 'active-excluded',
    file: 'src/find_paint.rs',
    before: 'if active == Some(*range) {',
    after: 'if false {',
    integration: 'find_paint',
    test: 'active_match_is_excluded_from_other_match_rectangles',
    failure: 'the active match was also drawn as an ordinary match'
  },
  {
    name: 'find-match-visual-rows',
    file: 'src/shaped_row.rs',
    before: 'y: self.top + self.visual_row_offset(row, scale),',
    after: 'y: self.top,',
    integration: 'wrap',
    test: 'range_yields_one_rectangle_per_visual_row',
    failure: 'has a rectangle at'
  },
  {
    name: 'frame-stamp',
    file: 'src/source_frame.rs',
    before: '\n            && (Arc::ptr_eq(&self.matches, &other.matches) || self.matches == other.matches)',
    after: '',
    integration: 'source_frame',
    test: 'find_matches_invalidate_and_equal_lists_reuse',
    failure: 'adding matches must invalidate the frame'
  },
  // Native bar: recompute triggers, focus, overlay interplay, and lifecycle.
  {
    name: 'reload-recompute',
    file: 'src/native/find/tick.rs',
    before: 'revision: state.document.revision(),',
    after: 'revision: 0,',
    native: true,
    test: 'native_find_recomputes_after_external_reload_and_follows_selection_correspondence',
    failure: 'matches were not recomputed for the reloaded revision'
  },
  {
    name: 'file-recompute',
    file: 'src/native/find/tick.rs',
    before: 'file: state.file_generation,',
    after: 'file: 1,',
    native: true,
    test: 'native_find_recomputes_for_a_switched_file_and_keeps_input_focus',
    failure: 'matches were not recomputed for the new file'
  },
  {
    name: 'seek-only-on-edit',
    file: 'src/native/find/tick.rs',
    before: 'if find.seek\n        && let Some(index)',
    after: 'if let Some(index)',
    native: true,
    test: 'native_find_recomputes_after_external_reload_and_follows_selection_correspondence',
    failure: 'the selection must follow the replaced region, not jump to a later match'
  },
  {
    name: 'closed-bar-stays-idle',
    file: 'src/native/find/tick.rs',
    before: 'if !find.open || !find.available {',
    after: 'if !find.available {',
    native: true,
    test: 'native_find_opens_types_steps_wraps_reveals_and_closes',
    failure: 'highlights returned after closing'
  },
  {
    name: 'empty-text-clears',
    file: 'src/native/find/tick.rs',
    before: 'if find.query.is_empty() {',
    after: 'if false {',
    native: true,
    test: 'native_find_reports_refused_text_and_clears_for_empty_text',
    failure: 'empty find text must show no count'
  },
  {
    name: 'closed-bar-edit',
    file: 'src/native/find/session.rs',
    before: 'if !find.open {',
    after: 'if false {',
    occurrence: 0,
    native: true,
    test: 'native_find_reports_refused_text_and_clears_for_empty_text',
    failure: 'an edit reached the closed find bar'
  },
  {
    name: 'closed-bar-dismiss',
    file: 'src/native/find/session.rs',
    before: 'if !find.open {',
    after: 'if false {',
    occurrence: 1,
    native: true,
    test: 'native_find_reports_refused_text_and_clears_for_empty_text',
    failure: 'dismissing a closed find bar moved keyboard focus'
  },
  {
    name: 'find-input-focus',
    file: 'src/native/navigation/open.rs',
    before: 'if window.get_find_has_focus() {',
    after: 'if false {',
    native: true,
    test: 'native_find_recomputes_for_a_switched_file_and_keeps_input_focus',
    failure: 'a file open moved keyboard focus out of the find input'
  },
  {
    name: 'no-file-ignored',
    file: 'src/native/find/session.rs',
    before: 'if !window.get_source_available() {',
    after: 'if false {',
    native: true,
    test: 'native_find_reports_refused_text_and_clears_for_empty_text',
    failure: 'Ctrl+F opened the find bar without a displayed file'
  },
  {
    name: 'search-overlay-modal',
    file: 'src/native/find/session.rs',
    before: 'if window.get_search_open() {',
    after: 'if false {',
    native: true,
    test: 'native_find_and_search_overlay_close_topmost_first',
    failure: 'Ctrl+F took keyboard focus from the modal search overlay'
  },
  // The find box's clear control: a 48px cell that is a click target everywhere, reports the edit,
  // and is shown only with text and keyboard focus.
  {
    name: 'clear-cell-size',
    file: 'ui/query-input.slint',
    before: 'private property <length> clear-size: 48px;',
    after: 'private property <length> clear-size: 16px;',
    native: true,
    test: clearCell,
    failure: 'below 48 by 48'
  },
  {
    name: 'clear-target-fills-cell',
    file: 'ui/query-input.slint',
    before: 'clear-touch := TouchArea {\n                    width: 100%;\n                    height: 100%;',
    after: 'clear-touch := TouchArea {\n                    x: 16px;\n                    y: 16px;\n                    width: 16px;\n                    height: 16px;',
    native: true,
    test: clearCell,
    failure: 'down the clear cell did not clear the find text'
  },
  {
    name: 'clear-reports-edit',
    file: 'ui/query-input.slint',
    before: '        root.edited("");\n',
    after: '',
    native: true,
    test: clearCell,
    failure: 'clearing did not update the find results'
  },
  {
    name: 'clear-needs-text',
    file: 'ui/query-input.slint',
    before: 'root.text != "" && root.enabled && input.has-focus;',
    after: 'root.enabled && input.has-focus;',
    native: true,
    test: clearEdges,
    failure: 'the clear control is shown for empty find text'
  },
  {
    name: 'clear-needs-focus',
    file: 'ui/query-input.slint',
    before: 'root.text != "" && root.enabled && input.has-focus;',
    after: 'root.text != "" && root.enabled;',
    native: true,
    test: clearEdges,
    failure: 'the clear control is shown without keyboard focus in the box'
  },
  // Through element handles, as assistive tools reach the box: setting the value runs find, and the
  // clear control is a button.
  {
    name: 'a11y-set-value-edits',
    file: 'ui/query-input.slint',
    before: '        root.text = value;\n        root.edited(value);\n',
    after: '        root.text = value;\n',
    native: true,
    test: 'find_box_and_clear_control_expose_role_label_value_and_actions',
    failure: "setting the find box's value did not run find"
  },
  {
    name: 'a11y-clear-role',
    file: 'ui/query-input.slint',
    before: '                accessible-role: button;',
    after: '                accessible-role: AccessibleRole.text;',
    native: true,
    test: 'find_box_and_clear_control_expose_role_label_value_and_actions',
    failure: "the find box's clear control is not a button"
  },
  // Answer of 2026-10-06: selected find text takes the ink chosen from the fill, passed through the find bar.
  {
    name: 'find-box-ink-passed',
    file: 'ui/app.slint',
    before: '                error-message: root.find-error;\n                selected-ink: root.selected-row-ink;\n',
    after: '                error-message: root.find-error;\n',
    native: true,
    test: 'find_box_selection_uses_the_ink_chosen_from_the_fill',
    failure: 'dark: selected find text is not drawn in light ink'
  },
  {
    name: 'find-bar-ink-passed',
    file: 'ui/find.slint',
    before: '                selected-ink: root.selected-ink;\n',
    after: '',
    native: true,
    test: 'find_box_selection_uses_the_ink_chosen_from_the_fill',
    failure: 'dark: selected find text is not drawn in light ink'
  },
  {
    name: 'escape-topmost',
    file: 'ui/app.slint',
    before: 'root.find-open && !root.search-open {',
    after: 'root.find-open {',
    native: true,
    test: 'native_find_and_search_overlay_close_topmost_first',
    failure: 'Escape did not close the topmost search overlay'
  },
];
