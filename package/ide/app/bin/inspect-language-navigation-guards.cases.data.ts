// Cases data for inspect-language-navigation-guards.
/**
 A guard: the edit that removes it and the test that must then fail.
 */
export type Guard = {
  readonly name: string;
  readonly file: string;
  readonly before: string;
  readonly after: string;
  readonly occurrence?: number;
  readonly test: string;
  readonly failure: string;
};

/**
 The equality value.
 */
export const equality = 'assertion `left == right` failed';

/**
 The cases value.
 */
export const cases: Guard[] = [
  // The window's own reply checks, on fabricated replies.
  {
    name: 'reply-request',
    file: 'src/native/language/guard.rs',
    before: 'if pending.number != Some(reply.request) || pending.action.kind() != reply.kind {',
    after: 'if false {',
    test: 'native::language::guard_tests::reply_to_another_request_is_not_applied',
    failure: 'a reply to an earlier request was applied'
  },
  {
    name: 'reply-text',
    file: 'src/native/language/guard.rs',
    before: 'if reply.stamp != displayed || pending.stamp != displayed {',
    after: 'if false {',
    test: 'native::language::guard_tests::reply_about_text_no_longer_displayed_is_not_applied',
    failure: 'a reply for the previous revision was applied after a reload'
  },
  // Storing and handing out snapshots only for the displayed text is guarded in inspect-annotation-guards.ts,
  // which owns the shared store. Here: the poll repaints what it stored, the popup clears the virtual rows of
  // its line, and a virtual row is over no source character.
  {
    name: 'repaint-on-accept',
    file: 'src/native/language/poll.rs',
    before: '    if repaint {\n        render(window, source);\n    }',
    after: '    if false {\n        render(window, source);\n    }',
    test: 'native::language::annotation_wiring_tests::server_hints_and_diagnostics_are_painted_by_the_poll_that_stored_them',
    failure: 'accepted hints and diagnostics were stored but never painted'
  },
  {
    name: 'popup-clears-rows',
    file: 'src/native/rows.rs',
    before: '    let top = map.block_top(line);\n    return (top, map.code_bottom(line) - top);',
    after: '    let top = map.code_top(line);\n    return (top, map.code_bottom(line) - top);',
    test: 'native::language::annotation_wiring_tests::hover_popup_above_a_line_does_not_cover_its_virtual_rows',
    failure: 'the hover covers the virtual rows of its line'
  },
  {
    name: 'rows-are-no-character',
    file: 'src/native/language/pointer.rs',
    before: '    if place.in_block {\n        return None;\n    }\n',
    after: '',
    test: 'native::language::annotation_wiring_tests::resting_and_control_click_on_virtual_rows_ask_nothing',
    failure: 'resting on a hint row asked for hover'
  },
  // Through the window and the scripted server.
  {
    name: 'cancel-overtaken',
    file: 'src/native/language/poll.rs',
    before: '        Some(pending) => pending.stamp != displayed,\n        None => false,\n    };\n    let dropped',
    after: '        Some(_pending) => false,\n        None => false,\n    };\n    let dropped',
    test: 'native::language::state_tests::hover_answer_overtaken_by_a_reload_is_not_shown',
    failure: equality
  },
  {
    name: 'pointer-under-list',
    file: 'src/native/language/outcome.rs',
    before: 'if pending.action == Action::PointerHover\n        && matches!(',
    after: 'if false\n        && matches!(',
    test: 'native::language::hover_tests::pointer_hover_answer_never_replaces_the_location_list',
    failure: 'a pointer hover answer replaced the location list'
  },
  {
    name: 'surface-text-changed',
    file: 'src/native/language/surface.rs',
    before: 'if now.stamp != opened.stamp {',
    after: 'if false {',
    test: 'native::language::hover_tests::hover_is_dismissed_when_the_file_reloads',
    failure: 'the reload did not dismiss the hover'
  },
  {
    name: 'later-open-drops-target',
    file: 'src/native/navigation/open.rs',
    before: '    source.borrow_mut().pending_jump = None;\n    if source.borrow().file_path.as_ref() == Some(&path) {',
    after: '    if source.borrow().file_path.as_ref() == Some(&path) {',
    test: 'native::language::definition_tests::a_later_open_drops_a_waiting_definition_target',
    failure: 'a dropped definition target moved the caret in another file'
  },
  {
    name: 'outside-no-history',
    file: 'src/native/navigation/open.rs',
    before: '    if outside {\n        // A file outside the project has no tree row',
    after: '    if false {\n        // A file outside the project has no tree row',
    test: 'native::language::definition_tests::outside_project_definition_opens_marked_without_tree_reveal_or_history',
    failure: 'the outside file entered the history'
  },
  // Through element handles: location rows report which one is selected.
  {
    name: 'a11y-location-selected',
    file: 'ui/references.slint',
    before: 'accessible-item-selected: selected;',
    after: 'accessible-item-selected: false;',
    test: 'native::accessible_list_tests::location_list_reports_role_name_position_and_the_selected_location',
    failure: 'does not report selected = true'
  },
  // Location rows and the list title are read once: the list and its rows carry the names.
  {
    name: 'a11y-location-text-hidden',
    file: 'ui/references.slint',
    before: '                        // The row carries its label and detail as name and description; its texts are not read again.\n                        accessible-role: none;\n',
    after: '',
    test: 'native::accessible_list_tests::location_list_reports_role_name_position_and_the_selected_location',
    failure: 'is named by 2 elements in its list'
  },
  {
    name: 'a11y-location-title-hidden',
    file: 'ui/references.slint',
    before: '            // The list carries the title as its name; the text is not read a second time.\n            accessible-role: none;\n',
    after: '',
    test: 'native::accessible_list_tests::location_list_reports_role_name_position_and_the_selected_location',
    failure: "the location list's title is read besides the list's own name"
  },
  // The production launch policy refuses rather than running unconfined; the refusal must reach the user.
  {
    name: 'launch-refused-explained',
    file: 'src/native/language/message.rs',
    before: '        ServerState::LaunchRefused {\n            reason,\n        } => Some(format!(\n            "{server} was not started, so {wanted} is not available for this file: {reason}."\n        )),',
    after: '        ServerState::LaunchRefused {\n            reason: _,\n        } => None,',
    test: 'native::language::state_tests::refused_launch_is_explained_with_its_reason',
    failure: 'the refused launch was not explained'
  },
  // A resting pointer says once for each file why hover is unavailable, only when the support itself is the cause.
  {
    name: 'pointer-explains-support-problem',
    file: 'src/native/language/outcome.rs',
    before: '&& message::states_support_problem(&pending.outcomes, &language.status);',
    after: '&& false;',
    test: 'native::language::hover_tests::resting_pointer_explains_a_missing_server_once_for_each_file',
    failure: 'the resting pointer did not explain the missing server'
  },
  {
    name: 'pointer-explains-once',
    file: 'src/native/language/outcome.rs',
    before: 'language.explained = Some(pending.stamp.file);',
    after: 'language.explained = None;',
    test: 'native::language::hover_tests::resting_pointer_explains_a_missing_server_once_for_each_file',
    failure: 'the same file was explained twice'
  },
];
