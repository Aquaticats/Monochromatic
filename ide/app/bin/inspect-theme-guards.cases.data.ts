// Cases data for inspect-theme-guards.
/**
 The scheme value.
 */
export const scheme = 'live_color_scheme_repaints_source_overlays_tree_find_bar_and_divider';

/**
 The accent value.
 */
export const accent = 'accent_color_change_keeps_the_source_image_current';

/**
 The rows value.
 */
export const rows = 'selected_rows_use_the_ink_chosen_from_the_fill_with_measured_contrast';

/**
 The stale value.
 */
export const stale = 'the live source image differs from a cold render';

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
  // The markup notices a scheme flip; without it nothing asks native code to repaint the source image.
  {
    name: 'scheme-change-handler',
    file: 'ui/app.slint',
    before: '    changed dark-scheme => { root.theme-changed(); }\n',
    after: '',
    test: scheme,
    failure: stale
  },
  // Native code repaints when told; a handler that does nothing leaves the old pixels in place.
  {
    name: 'theme-repaint',
    file: 'src/native/render.rs',
    before: '            render(&active, &theme_state);\n',
    after: '',
    test: scheme,
    failure: stale
  },
  // Syntax ink variants follow the scheme only through this raster input.
  {
    name: 'syntax-scheme-input',
    file: 'src/native/render.rs',
    before: 'dark: window.get_dark_scheme(),',
    after: 'dark: true,',
    test: scheme,
    failure: 'light: keyword ink for this scheme is missing'
  },
  // Selected-text ink is chosen from the drawn fill; the palette's own ink is black in the dark scheme.
  {
    name: 'selected-ink-from-fill',
    file: 'src/native/render.rs',
    before: 'selected: legible_ink(\n            rgba(window.get_selection_fill().color()),\n            rgba(window.get_selected_foreground().color()),\n        ),',
    after: 'selected: rgba(window.get_selected_foreground().color()),',
    test: scheme,
    failure: 'dark: selected glyphs are not painted with the ink chosen from the selection fill'
  },
  // An ink that depends on the accent-tinted fill itself goes stale, because only a scheme flip repaints.
  // Selected rows take the same chosen ink; the palette's own, their fallback, is black in the dark scheme.
  {
    name: 'row-ink-from-fill',
    file: 'src/native/render.rs',
    before: '    window.set_selected_row_ink(brush(colors.selected));\n',
    after: '',
    test: rows,
    failure: 'selected row text is not drawn in the ink chosen from the selection fill'
  },
  // The hover and focus tint of a selected row moves its fill away from the ink, never toward it.
  {
    name: 'row-tint-away-from-ink',
    file: 'src/native/render.rs',
    before: 'let tint = if luminance(colors.selected) > 0.5 {',
    after: 'let tint = if luminance(colors.selected) < 0.5 {',
    test: rows,
    failure: 'tint lowered the contrast of the selected row'
  },
  {
    name: 'accent-dependent-ink',
    file: 'src/native/render.rs',
    before: 'selected: legible_ink(\n            rgba(window.get_selection_fill().color()),\n            rgba(window.get_selected_foreground().color()),\n        ),',
    after: 'selected: rgba(window.get_selection_fill().color()),',
    test: accent,
    failure: stale
  },
];
