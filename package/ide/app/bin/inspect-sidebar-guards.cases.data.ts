// Cases data for inspect-sidebar-guards.
/**
 The drag value.
 */
export const drag = 'divider_drag_resizes_and_stops_at_both_bounds';

/**
 The resize value.
 */
export const resize = 'window_resize_shrinks_the_sidebar_and_restores_the_request';

/**
 The zone value.
 */
export const zone = 'divider_zone_takes_drags_on_five_columns_only';

/**
 The states value.
 */
export const states = 'divider_states_change_line_weight_and_ink';

/**
 The stored value.
 */
export const stored = 'root.sidebar-requested-width = clamp(width, root.sidebar-minimum-width, root.sidebar-maximum-width);';

/**
 A guard: the edit that removes it and the test that must then fail.
 */
export type Guard = {
  readonly name: string;
  readonly file: string;
  readonly before: string;
  readonly after: string;
  readonly test: string;
  readonly failure: string;
};

/**
 The cases value.
 */
export const cases: Guard[] = [
  // The stored request: drag and keys cannot keep a width that cannot be shown now.
  {
    name: 'drag-upper-bound',
    file: 'ui/app.slint',
    before: stored,
    after: 'root.sidebar-requested-width = max(width, root.sidebar-minimum-width);',
    test: drag,
    failure: 'a drag stored a width above the maximum'
  },
  {
    name: 'drag-lower-bound',
    file: 'ui/app.slint',
    before: stored,
    after: 'root.sidebar-requested-width = min(width, root.sidebar-maximum-width);',
    test: drag,
    failure: 'a drag stored a width below the minimum'
  },
  // Any held button reports movement; only the left button records a drag origin.
  {
    name: 'left-button-only',
    file: 'ui/divider.slint',
    before: '            if !self.pressed { return; }\n',
    after: '',
    test: 'divider_ignores_plain_clicks_and_other_buttons_and_keeps_keyboard_focus',
    failure: 'a right-button drag resized the sidebar'
  },
  // The layout clamp: the source cell keeps its minimum and is never the cell that shrinks first.
  {
    name: 'source-minimum',
    file: 'ui/app.slint',
    before: '            min-width: root.source-minimum-width;\n',
    after: '',
    test: resize,
    failure: 'the sidebar did not shrink to keep the source minimum'
  },
  // The file label and a diagnostic can both prefer more width than the window; the label is checked first.
  {
    name: 'source-preferred',
    file: 'ui/app.slint',
    before: '            preferred-width: root.source-minimum-width;\n',
    after: '',
    test: resize,
    failure: 'narrowed the sidebar'
  },
  {
    name: 'sidebar-minimum',
    file: 'ui/app.slint',
    before: 'min-width: root.project-visible ? root.sidebar-minimum-width : 0px;',
    after: 'min-width: 0px;',
    test: resize,
    failure: 'the sidebar shrank below its minimum'
  },
  {
    name: 'maximum-floor',
    file: 'ui/app.slint',
    before: 'max(root.sidebar-minimum-width,\n        root.width - root.divider-width - root.source-minimum-width)',
    after: '(root.width - root.divider-width - root.source-minimum-width)',
    test: resize,
    failure: 'the reported maximum fell below the minimum'
  },
  // The pointer zone is the line's column and two columns on each side: no wider and no narrower.
  {
    name: 'zone-not-wider',
    file: 'ui/divider.slint',
    before: 'out property <length> reach: 2px;',
    after: 'out property <length> reach: 3px;',
    test: zone,
    failure: 'outside the zone, resized the sidebar'
  },
  {
    name: 'zone-not-narrower',
    file: 'ui/divider.slint',
    before: 'out property <length> reach: 2px;',
    after: 'out property <length> reach: 1px;',
    test: zone,
    failure: 'did not start a drag'
  },
  // Keyboard focus on the 1px line is marked by a color of its own and by a handle.
  {
    name: 'focus-color',
    file: 'ui/divider.slint',
    before: 'background: root.keyboard-focus ? Palette.accent-background : Palette.foreground;',
    after: 'background: Palette.foreground;',
    test: states,
    failure: 'keyboard focus does not have a line color of its own'
  },
  {
    name: 'focus-handle',
    file: 'ui/divider.slint',
    before: '        visible: root.keyboard-focus;\n',
    after: '        visible: false;\n',
    test: states,
    failure: 'keyboard focus did not draw its handle'
  },
  // Through element handles: the divider slider's increment action, and tree rows reporting the open file.
  {
    name: 'a11y-divider-increment',
    file: 'ui/divider.slint',
    before: 'accessible-action-increment => { root.resize(root.value + root.step); }',
    after: 'accessible-action-increment => { }',
    test: 'divider_is_a_slider_with_value_bounds_step_actions_and_keys',
    failure: 'the increment action did not set the sidebar width'
  },
  {
    name: 'a11y-tree-row-selected',
    file: 'ui/tree.slint',
    before: 'accessible-item-selected: entry.selected;',
    after: 'accessible-item-selected: false;',
    test: 'tree_rows_report_role_name_position_and_the_open_file_as_selected',
    failure: 'does not report selected = true'
  },
  // Answer of 2026-10-06: the keyboard-focus handle is 96px tall.
  {
    name: 'focus-handle-96',
    file: 'ui/divider.slint',
    before: 'height: min(96px, parent.height);',
    after: 'height: min(48px, parent.height);',
    test: 'divider_states_change_line_weight_and_ink',
    failure: 'so it is shorter than 96px'
  },
  // Tree rows carry their names once; the hidden slot badge's shortcut moves into the row description.
  {
    name: 'a11y-tree-row-text-hidden',
    file: 'ui/tree.slint',
    before: '                    // The row carries the name; its text is not read a second time.\n                    accessible-role: none;\n',
    after: '',
    test: 'tree_rows_report_role_name_position_and_the_open_file_as_selected',
    failure: 'is named by 2 elements in its list'
  },
  {
    name: 'a11y-tree-badge-shortcut',
    file: 'ui/tree.slint',
    before: ': (entry.recency == "" ? "Source file" : "Source file, Ctrl+" + entry.recency);',
    after: ': "Source file";',
    test: 'tree_rows_report_role_name_position_and_the_open_file_as_selected',
    failure: 'does not name its shortcut'
  },
  // Without a project the pointer half takes no input over the source.
  {
    name: 'hidden-grip',
    file: 'ui/app.slint',
    before: '        visible: root.project-visible;\n        x: project-tree.width - self.reach;',
    after: '        x: project-tree.width - self.reach;',
    test: 'hidden_project_has_no_divider',
    failure: 'the first window pixel is not source without a project'
  },
  // Without a project there is no divider to focus.
  {
    name: 'hidden-divider',
    file: 'ui/app.slint',
    before: '            visible: root.project-visible;\n            min-width: root.project-visible ? root.divider-width : 0px;',
    after: '            min-width: root.project-visible ? root.divider-width : 0px;',
    test: 'hidden_project_has_no_divider',
    failure: 'reached the divider of a hidden project'
  },
];
