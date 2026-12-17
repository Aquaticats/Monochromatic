#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- Each case changes one shared fixture or records into one results list in order, so the cases run one after another. */
// Observe committed source-view reading regressions failing after guard removal in a disposable package copy.
import { spawnProcess } from './async-child-process.ts';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  join,
  relative,
  sep
} from 'node:path';
import { containerBounds } from './container-bounds.ts';
import { gpuArguments } from './gpu-arguments.ts';
import { ranOneTest } from './nextest-run-summary.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;

/**
 The bound of every container this script starts: the shared computed share of the host, or the caller's IDE_CONTAINER_* values.
 */
const containerLimits = containerBounds();

/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Guard scratch root must exclude group and other permissions: ${  privateRoot}`);
if (!process.env
  .usage_cache) throw new Error('Provide the disposable Cargo target-cache directory');
/**
 The cache value.
 */
const cache = (await realpath(process.env
  .usage_cache));
if ((!cache.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cache))
  .isDirectory())) throw new Error(`Target cache must be a disposable directory below ${  privateRoot}`);
/**
 A private Cargo home copy keeps disposable builds off the shared volume's package-cache lock.
 */
let cargoHome = 'ide-cargo';
if (process.env
  .usage_cargo) {
  cargoHome = (await realpath(process.env
    .usage_cargo));
  if ((!cargoHome.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cargoHome))
    .isDirectory())) throw new Error(`Cargo home copy must be a disposable directory below ${  privateRoot}`);
}
/**
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-source-guard-'
)));
/**
 The source value.
 */
const source = join(
  artifact,
  'package'
);
/**
 The origin value.
 */
const origin = process.cwd();
(await cp(
  origin,
  source,
  {
    recursive: true,
    filter: function filterPath(path) { return ![
      'target',
      '.git',
      'node_modules'
    ].includes(relative(
      origin,
      path
    )
      .split(sep)[0]
      ?? ''); }
  }
));
(await mkdir(
  join(
    source,
    'target'
  ),
  { recursive: true }
));
console.log(`SOURCE_GUARD_ARTIFACT=${  artifact}`);

/**
 One text replacement that a guard makes in a file of the disposable copy.
 */
type Edit = {
  readonly file: string;
  readonly before: string;
  readonly after: string;
  readonly occurrence?: number | undefined;
};

/**
 A guard: the edits that remove it and the native, library, or integration test that must then fail.
 */
type Guard = {
  readonly name: string;
  readonly also?: readonly Edit[];
  readonly native?: boolean;
  readonly lib?: boolean;
  readonly integration?: string;
  readonly test: string;
  // Every message the test may fail with once the guard is removed; one list entry per assertion that can fire first.
  readonly failure: string | readonly string[];
} & Edit;

/**
 A container run recorded in `results.json` and echoed as one JSON line.
 */
type RunResult = {
  readonly name: string;
  readonly phase: string;
  readonly test: string;
  readonly status: number | null;
  readonly accepted: boolean;
};

/**
 `text` with one occurrence of `before` replaced by `after`.





 @returns the edited text

 @throws when `before` occurs fewer than `occurrence` + 1 times
 
 @param text - source of the file to mutate
 
 @param before - anchor that the guard exists to protect; absence means the guard moved with its code
 
 @param after - replacement that removes the guard
 
 @param occurrence - zero-based match to replace, for anchors that repeat
 */
function replaceOne({
  text,
  before,
  after,
  occurrence = 0
}: {
  readonly text: string;
  readonly before: string;
  readonly after: string;
  readonly occurrence?: number | undefined;
}): string {
  /**
   The offset value.
   */
  let offset = 0;
  /**
   The start value.
   */
  let start = -1;
  for (let index = 0; index <= occurrence; index++) {
    start = text.indexOf(
      before,
      offset
    );
    if (start < 0) throw new Error(`Mutation source anchor is absent: ${  before}`);
    offset = start + before.length;
  }
  return text.slice(
    0,
    start
  ) + after
    + text.slice(start + before.length);
}
/**
 The equality value.
 */
const equality = 'assertion `left == right` failed';
/**
 The cases value.
 */
const cases: Guard[] = [
  // A line past the raster limit is painted in a clip that follows the view, in a raster within the limit.
  {
    name: 'clip-chosen',
    file: 'src/shaped_text/limit.rs',
    before: 'if bottom - first_top <= cap {',
    after: 'if true {',
    native: true,
    test: 'a_line_past_the_raster_limit_is_painted_in_a_clip_that_follows_the_view',
    failure: 'tile texture pixels'
  },
  {
    name: 'clip-edges',
    file: 'src/native/viewport.rs',
    before: 'Some(clip) => (first_top + clip.top, first_top + clip.bottom),',
    after: 'Some(_) => (first_top, current.row_map.block_top(end)),',
    native: true,
    test: 'a_line_past_the_raster_limit_is_painted_in_a_clip_that_follows_the_view',
    failure: 'does not hold the view'
  },
  {
    name: 'clip-gutter',
    file: 'src/native/rows.rs',
    before: 'if view.viewport.clip.is_some() && (top + CODE_ROW <= band.0 || top >= band.1) {',
    after: 'if false {',
    native: true,
    test: 'a_line_past_the_raster_limit_is_painted_in_a_clip_that_follows_the_view',
    failure: 'the gutter lists'
  },
  // The stacked code tile: each texture is within the bin count Vello accepts and the device's side, abuts the next, is
  // placed by its own top, and is drawn into textures that a tile of the same shape keeps.
  {
    name: 'stack-bin-rule',
    file: 'src/shaped_text/limit.rs',
    before: 'let by_bins = (MAX_BINS / bins_across).max(1) * BIN_SIDE;',
    after: 'let by_bins = (MAX_BINS * 2 / bins_across).max(1) * BIN_SIDE;',
    integration: 'tile_vello_limit',
    test: 'no_accepted_texture_covers_more_bins_than_vello_counts_before_it_warns',
    failure: 'covers'
  },
  {
    name: 'clip-texture-side',
    file: 'src/shaped_text/limit.rs',
    before: 'return side.min(by_bins).min(by_bytes);',
    after: 'return by_bins.min(by_bytes);',
    integration: 'raster_limit',
    test: 'the_texture_size_of_the_device_bounds_each_texture_of_the_stack',
    failure: equality
  },
  {
    name: 'stack-own-top',
    file: 'src/tile_scene.rs',
    before: '    let shift = rows.start as f32;\n    let size =',
    after: '    let shift = 0.0_f32;\n    let size =',
    native: true,
    test: 'a_tile_drawn_across_textures_equals_the_tile_in_one_texture',
    failure: 'differs from the one texture'
  },
  {
    name: 'stack-band-cut',
    file: 'src/tile_scene/encode.rs',
    before: 'let band_top = top.clamp(0.0, height);',
    after: 'let band_top = *top;',
    native: true,
    test: 'a_tile_drawn_across_textures_equals_the_tile_in_one_texture',
    failure: 'min > max'
  },
  {
    name: 'stack-slices-abut',
    file: 'src/native/gpu_tile/source.rs',
    before: '            top += held.target.height;',
    after: '            top += 0;',
    native: true,
    test: 'the_window_shows_a_stacked_tile_as_the_one_texture_shows_it',
    failure: 'differs from the one texture'
  },
  {
    name: 'stack-textures-reused',
    file: 'src/native/gpu_tile/source.rs',
    before: '        if self.tile.len() != stack.textures.len() {\n            return false;',
    after: '        if true {\n            return false;',
    native: true,
    test: 'a_tile_of_the_same_shape_reuses_its_textures_and_the_list_of_images',
    failure: 'made new textures'
  },
  {
    name: 'window-texture-limit-told',
    file: 'src/native/gpu_tile/types.rs',
    before: '            window.set_texture_limit(i32::try_from(limit).unwrap_or(i32::MAX));',
    after: '            let _ = limit;',
    native: true,
    test: 'the_window_is_never_larger_than_the_devices_texture_side',
    failure: equality
  },
  {
    name: 'window-max-width',
    file: 'ui/app.slint',
    before: 'max-width: root.texture-limit * 1phx;',
    after: 'max-width: 100000phx;',
    native: true,
    test: 'the_window_is_never_larger_than_the_devices_texture_side',
    failure: 'max-width'
  },
  {
    name: 'window-max-height',
    file: 'ui/app.slint',
    before: 'max-height: root.texture-limit * 1phx;',
    after: 'max-height: 100000phx;',
    native: true,
    test: 'the_window_is_never_larger_than_the_devices_texture_side',
    failure: 'max-height'
  },
  {
    name: 'clip-origin',
    file: 'src/shaped_text.rs',
    before: 'Some(clip) => (first_top + clip.top, clip.bottom - clip.top),',
    after: 'Some(clip) => (first_top, clip.bottom - clip.top),',
    integration: 'wrap_rows',
    test: 'a_clipped_tile_holds_the_pixels_of_its_band',
    failure: equality
  },
  {
    name: 'clip-rebase',
    file: 'src/shaped_text/view.rs',
    before: 'skip = clip.top;',
    after: 'skip = 0.0;',
    integration: 'wrap_rows',
    test: 'a_clipped_tile_holds_the_pixels_of_its_band',
    failure: equality
  },
  {
    name: 'clip-rounding',
    file: 'src/shaped_text/limit.rs',
    before: '            cut = top + allowed;\n',
    after: '',
    native: true,
    test: 'a_clip_stays_within_the_raster_limit_for_every_window_size',
    failure: 'passes the limit'
  },
  // Tall window: the shaper cuts a frame to the raster limit, the tile names its clip, a refused tile keeps the picture, and
  // the clip is centered on the view and keeps the last row of the text.
  {
    name: 'frame-fit',
    file: 'src/shaped_text/limit.rs',
    before: '    if fitted == viewport.clip {',
    after: '    if true {',
    integration: 'raster_limit',
    test: 'a_frame_taller_than_its_map_held_is_cut_to_the_limit_and_painted',
    failure: 'past the limit'
  },
  {
    name: 'tile-stamp-names-its-clip',
    file: 'src/native/tile_build/job.rs',
    before: '        job.stamp.with_clip(bounds.clip)',
    after: '        job.stamp',
    native: true,
    test: 'a_tile_cut_by_the_shaper_is_stamped_with_the_clip_it_was_cut_to',
    failure: 'does not name the clip it was cut to'
  },
  // The tile is a texture: blanking it after a refusal hands the GPU an empty scene of the shown tile's size.
  {
    name: 'refused-tile-keeps-image',
    file: 'src/native/render.rs',
    before: '                current.frame_stamp = None;\n                drop(current);\n',
    after: '                current.frame_stamp = None;\n                if let Some(view) = current.shaped.as_ref() {\n                    current.gpu.submit_tile(window, ide_app::tile_scene::TileStack {\n                        textures: vec![ide_app::tile_scene::TileScene {\n                            scene: vello::Scene::new(),\n                            width: view.width,\n                            height: view.height,\n                        }],\n                        width: view.width,\n                        height: view.height,\n                    });\n                }\n                drop(current);\n',
    native: true,
    test: 'a_refused_tile_keeps_the_text_on_screen_and_names_the_failure',
    failure: 'a refused tile blanked the source'
  },
  {
    name: 'failed-job-freed',
    file: 'src/native/tile.rs',
    before: '                current.tile_job = None;\n                #[cfg(debug_assertions)]\n                current.worker_failures.push(message.clone());',
    after: '                #[cfg(debug_assertions)]\n                current.worker_failures.push(message.clone());',
    native: true,
    test: 'a_failed_worker_reply_frees_its_job_and_names_the_failure',
    failure: 'the failed job is still held'
  },
  {
    name: 'clip-centered-on-view',
    file: 'src/shaped_text/limit.rs',
    before: 'let middle = (band.0 + band.1) / 2.0;',
    after: 'let middle = (from + to) / 2.0;',
    native: true,
    test: 'no_window_size_or_scale_makes_a_raster_past_the_limit',
    failure: 'the raster does not hold the view'
  },
  {
    name: 'clip-keeps-last-row',
    file: 'src/shaped_text/limit.rs',
    before: '        if to >= bottom - 0.5 {',
    after: '        if false {',
    native: true,
    test: 'no_window_size_or_scale_makes_a_raster_past_the_limit',
    failure: 'the raster does not hold the view'
  },
  {
    name: 'tall-window-edge',
    file: 'src/native/viewport.rs',
    before: '    return (RECENTER_EDGE_VIEWS * height).min(room);',
    after: '    return RECENTER_EDGE_VIEWS * height + 0.0 * room;',
    native: true,
    test: 'a_tall_window_over_wrapped_text_finishes_the_measurement_pass',
    failure: 'the measurement pass did not finish'
  },
  {
    name: 'wrapped-tile-holds',
    file: 'src/native/viewport.rs',
    before: 'if shown.width == width && holds(current, shown, view, height) {',
    after: 'if false && holds(current, shown, view, height) {',
    native: true,
    test: 'scrolling_inside_a_built_tile_of_a_wrapped_file_does_no_source_work',
    failure: 'the source tile worker did not finish the re-center'
  },
  // Tab correction: the passes a line gets fall with its length, so the characters shaped stay near a budget.
  {
    name: 'tab-budget',
    file: 'src/tab_layout.rs',
    before: 'for _ in 0..passes_for(projection.text.len()) {',
    after: 'for _ in 0..TAB_PASSES {',
    lib: true,
    test: 'tab_layout::tests::a_long_tabbed_line_shapes_no_more_passes_than_its_length_allows',
    failure: 'more than the'
  },
  {
    name: 'tab-budget-formula',
    file: 'src/tab_layout.rs',
    before: 'return (TAB_BUDGET / length.max(1)).clamp(TAB_MIN_PASSES, TAB_PASSES);',
    after: 'return TAB_PASSES;',
    lib: true,
    test: 'tab_layout::tests::passes_fall_with_the_length_of_the_line',
    failure: equality
  },
  // A very long line: its caret stops come from a rope, so the lookups of the walk scan chunks, not the whole line.
  {
    name: 'long-line-stops',
    file: 'src/text_projection.rs',
    before: 'let slice = if source.len() <= FLAT_LINE_BYTES {',
    after: 'let slice = if true {',
    lib: true,
    test: 'text_projection::tests::the_work_of_finding_stops_grows_with_the_line_not_its_square',
    failure: 'the lookups scanned'
  },
  // Tab stops: the half-space rule, the unusable-advance guard, and the scale conversion of corrections.
  {
    name: 'tab-half-space',
    file: 'src/tab_stop.rs',
    before: 'if distance < space / 2.0 {',
    after: 'if false {',
    integration: 'tab_stop',
    test: 'tab_narrower_than_half_a_space_uses_the_following_stop',
    failure: 'a sliver tab was kept instead of the next stop'
  },
  {
    name: 'tab-unusable-space',
    file: 'src/tab_stop.rs',
    before: 'if !usable {',
    after: 'if false {',
    integration: 'tab_stop',
    test: 'unusable_space_advance_keeps_one_space_width',
    failure: equality
  },
  {
    name: 'tab-scale',
    file: 'src/tab_layout.rs',
    before: 'spacings.push((*byte, extra / scale));',
    after: 'spacings.push((*byte, extra));',
    integration: 'tab_geometry',
    test: 'tab_geometry_is_the_same_at_every_scale',
    failure: 'at scale 1'
  },
  {
    name: 'tab-leading-shortcut',
    file: 'src/tab_layout.rs',
    before: 'if *byte != ordinal {',
    after: 'if false {',
    integration: 'tab_geometry',
    test: 'tabs_end_on_multiples_of_two_measured_space_advances',
    failure: 'the tab ends at'
  },
  // Reading geometry: hits never split a grapheme, and a selected terminator is marked.
  {
    name: 'grapheme-snap',
    file: 'src/shaped_row.rs',
    before: 'return self.source_start + self.snapped(proposed, x, row);',
    after: 'return self.source_start + proposed;',
    integration: 'reading_boundaries',
    test: 'every_pixel_hits_the_nearest_grapheme_boundary',
    failure: 'hit inside a grapheme'
  },
  {
    name: 'terminator-mark',
    file: 'src/shaped_text/view.rs',
    before: 'if start <= row_end && end > row_end {',
    after: 'if false {',
    integration: 'reading_boundaries',
    test: 'selected_terminators_are_copied_and_marked',
    failure: 'terminator mark'
  },
  // Vertical movement: the remembered column belongs to one caret position, and the text ends stop the caret.
  {
    name: 'stale-column',
    file: 'src/vertical_motion.rs',
    before: '        && column.head == head\n',
    after: '        && true\n',
    integration: 'vertical_motion',
    test: 'stale_preferred_column_is_ignored',
    failure: 'a column remembered for another caret position moved the caret'
  },
  {
    name: 'first-line-stop',
    file: 'src/vertical_motion.rs',
    before: 'if rows < 0 && first_row {',
    after: 'if false {',
    integration: 'vertical_motion',
    test: 'first_and_last_line_stop_at_the_ends_of_text',
    failure: equality
  },
  {
    name: 'last-line-stop',
    file: 'src/vertical_motion.rs',
    before: 'if rows > 0 && last_row {',
    after: 'if false {',
    integration: 'vertical_motion',
    test: 'first_and_last_line_stop_at_the_ends_of_text',
    failure: 'a last line without terminator ends at the end of text'
  },
  // Word units stay on their line.
  {
    name: 'word-stays-on-line',
    file: 'src/caret_motion.rs',
    before: 'while start > first && class_at',
    after: 'while start > 0 && class_at',
    integration: 'caret_motion',
    test: 'word_range_prefers_a_word_and_stays_on_its_line',
    failure: 'leading blanks stay on their own line'
  },
  // Click counting: interval, row, distance, and the restart after a triple click.
  {
    name: 'click-interval',
    file: 'src/pointer_selection.rs',
    before: '&& at.saturating_duration_since(previous.at) <= CLICK_INTERVAL',
    after: '&& true',
    integration: 'pointer_selection',
    test: 'slow_or_distant_presses_are_single_clicks',
    failure: 'a pause longer than the interval must start over'
  },
  {
    name: 'click-row',
    file: 'src/pointer_selection.rs',
    before: '&& previous.row == row',
    after: '&& true',
    integration: 'pointer_selection',
    test: 'slow_or_distant_presses_are_single_clicks',
    failure: 'a press on another row must start over'
  },
  {
    name: 'click-slop',
    file: 'src/pointer_selection.rs',
    before: '&& (previous.x - x).abs() <= CLICK_SLOP',
    after: '&& true',
    integration: 'pointer_selection',
    test: 'slow_or_distant_presses_are_single_clicks',
    failure: 'a press farther away than the slop must start over'
  },
  {
    name: 'click-restart',
    file: 'src/pointer_selection.rs',
    before: '&& previous.count < 3',
    after: '&& true',
    integration: 'pointer_selection',
    test: 'quick_presses_cycle_through_character_word_and_line',
    failure: equality
  },
  {
    name: 'drag-keeps-unit',
    file: 'src/pointer_selection.rs',
    before: 'return (origin.1, start);',
    after: 'return (origin.0, start);',
    integration: 'pointer_selection',
    test: 'drag_extends_by_whole_units_and_keeps_the_pressed_unit',
    failure: 'dragging left must keep the pressed word and take the whole earlier word'
  },
  // Selection ink: the white-first rule and the translucent-fill fallback.
  {
    name: 'ink-white-first',
    file: 'src/selection_ink.rs',
    before: 'if contrast(WHITE, background) >= WHITE_MINIMUM {',
    after: 'if contrast(WHITE, background) >= contrast(BLACK, background) {',
    integration: 'selection_ink',
    test: 'dark_scheme_selection_ink_is_light_on_the_fluent_selection_background',
    failure: 'dark-scheme selected text stayed dark on the selection background'
  },
  {
    name: 'ink-translucent',
    file: 'src/selection_ink.rs',
    before: 'if background[3] != 255 {',
    after: 'if false {',
    integration: 'selection_ink',
    test: 'translucent_selection_background_keeps_the_palette_ink',
    failure: equality
  },
  // Native bindings: key filters, the column reset, caret room, drag selection, and focus stops.
  {
    name: 'alt-is-not-a-caret-key',
    file: 'src/native/caret_keys.rs',
    before: '        if alt {\n            return;\n        }',
    after: '',
    native: true,
    test: 'horizontal_keys_move_by_grapheme_word_line_and_document_and_extend_with_shift',
    failure: 'Alt combinations are not caret keys'
  },
  {
    name: 'control-vertical-unbound',
    file: 'src/native/caret_keys.rs',
    before: '            && !control\n',
    after: '',
    native: true,
    test: 'horizontal_keys_move_by_grapheme_word_line_and_document_and_extend_with_shift',
    failure: 'Ctrl+Down and Ctrl+PageDown are unbound'
  },
  {
    name: 'horizontal-resets-column',
    file: 'src/native/caret_keys.rs',
    before: '            column = None;\n',
    after: '',
    native: true,
    test: 'vertical_keys_keep_a_preferred_column_and_extend_with_shift',
    failure: 'Down after Home must stay in column zero'
  },
  {
    name: 'selection-collapse-left',
    file: 'src/native/caret_keys.rs',
    before: 'if !shift && start != end && motion == Motion::Left {',
    after: 'if false {',
    native: true,
    test: 'horizontal_keys_move_by_grapheme_word_line_and_document_and_extend_with_shift',
    failure: 'Left collapses a selection to its start'
  },
  {
    name: 'selection-collapse-right',
    file: 'src/native/caret_keys.rs',
    before: '} else if !shift && start != end && motion == Motion::Right {',
    after: '} else if false {',
    native: true,
    test: 'horizontal_keys_move_by_grapheme_word_line_and_document_and_extend_with_shift',
    failure: 'Right collapses a selection to its end'
  },
  {
    name: 'page-keys-move-view',
    file: 'src/native/caret_keys.rs',
    before: '                scrolled = down_pixels;\n',
    after: '',
    native: true,
    test: 'page_keys_move_by_the_visible_height_and_keep_the_caret_in_view',
    failure: 'PageDown must move the view by the same whole lines'
  },
  {
    name: 'shift-click-ends-count',
    file: 'src/native/input.rs',
    before: '            pressed.clicks.reset();\n',
    after: '',
    native: true,
    test: 'shift_click_extends_the_selection_from_its_anchor',
    failure: 'a plain click after Shift+click must be a single click'
  },
  {
    name: 'caret-follow',
    file: 'src/native/caret_keys.rs',
    before: '        follow(&window, &state, scrolled);',
    after: '        render(&window, &state);',
    native: true,
    test: 'view_follows_the_caret_with_the_smallest_scroll',
    failure: 'one line past the bottom edge must scroll by the missing part of that line only'
  },
  // Soft wrap: the caret room at the right edge of the wrapped text, and visual rows in hits and selected ink.
  {
    name: 'caret-room',
    file: 'src/native/viewport.rs',
    before: 'pub(super) const CARET_ROOM: f32 = 2.0;',
    after: 'pub(super) const CARET_ROOM: f32 = 0.0;',
    native: true,
    test: 'the_caret_after_a_full_row_stays_inside_the_view',
    failure: 'the caret after a full row is cut by the view edge'
  },
  {
    name: 'hit-visual-row',
    file: 'src/shaped_row.rs',
    before: 'return self.hit_physical(x * scale, y * scale);',
    after: 'return self.hit_physical(x * scale, 0.0);',
    integration: 'wrap',
    test: 'hit_probes_the_visual_row_under_the_point',
    failure: 'lower row hit'
  },
  {
    name: 'click-visual-row',
    file: 'src/native/input.rs',
    before: 'let hit = candidate.hit_at(x, within, view.viewport.scale);',
    after: 'let hit = candidate.hit_at(x, 0.0, view.viewport.scale);',
    native: true,
    test: 'a_click_on_a_continuation_row_places_the_caret_in_that_row',
    failure: 'placed the caret at'
  },
  {
    name: 'selected-ink-visual-row',
    file: 'src/tile_scene.rs',
    before: 'if let Some(index) = row.visual_row_holding(rectangle.y, factor) {',
    after: 'if let Some(index) = row.visual_row_holding(rectangle.y, factor).filter(|first| return *first == 0) {',
    integration: 'wrap_rows',
    test: 'selected_ink_reaches_continuation_rows',
    failure: 'has selected ink'
  },
  // Soft wrap: the gutter, the measured rows, and the worker that measures them.
  {
    name: 'gutter-number-on-first-row-only',
    file: 'src/native/rows.rs',
    before: 'numbers.push(if visual == 0 {',
    after: 'numbers.push(if true {',
    native: true,
    test: 'the_gutter_numbers_first_rows_and_marks_continuation_rows',
    failure: 'continuation rows exist'
  },
  {
    name: 'pass-take-limit',
    file: 'src/native/tile.rs',
    before: 'worker.take_pass(TAKE_LIMIT)',
    after: 'worker.take_pass(usize::MAX)',
    native: true,
    test: 'opening_fifty_thousand_lines_never_blocks_the_window_thread',
    failure: 'past the bound of'
  },
  {
    name: 'view-kept-still-across-wrapped-rows',
    file: 'src/native/rows.rs',
    before: 'return (next.code_top(line) + within).max(0.0);',
    after: 'return offset;',
    native: true,
    test: 'rows_above_the_view_changing_height_move_no_visible_pixel',
    failure: 'the line at the top of the view moved on screen'
  },
  {
    name: 'rebreak-in-place',
    file: 'src/shaped_text/pass.rs',
    before: '&& self.rebreak(&mut stale, request.scale, width)',
    after: '&& false',
    integration: 'wrap_rows',
    test: 'a_new_width_breaks_kept_rows_again_without_shaping',
    failure: 'no line may be shaped again'
  },
  {
    name: 'pass-again-after-new-width',
    file: 'src/native/tile.rs',
    before: '    if current.shown.width != bounds.width {\n        current.pass_posted = None;\n    }',
    after: '    if false {\n        current.pass_posted = None;\n    }',
    native: true,
    test: 'a_measurement_applied_before_the_tile_of_a_new_width_leaves_no_stale_heights',
    failure: 'keep a stale height'
  },
  {
    name: 'tile-heights-merged',
    file: 'src/native/tile.rs',
    before: 'rows::absorb(&mut current, built.measured.iter().copied())',
    after: 'false',
    native: true,
    test: 'a_recenter_while_the_pass_runs_is_built_on_the_worker',
    failure: 'the worker\'s tile was discarded'
  },
  {
    name: 'mouse-drag-selects',
    file: 'ui/app.slint',
    before: '                    mouse-drag-pan-enabled: false;\n',
    after: '',
    native: true,
    test: 'drag_selects_text_by_characters_and_by_words_without_panning',
    failure: equality
  },
  {
    name: 'left-button-only',
    file: 'ui/app.slint',
    before: '                            if !self.pressed { return; }\n',
    after: '',
    native: true,
    test: 'drag_selects_text_by_characters_and_by_words_without_panning',
    failure: 'a drag with the middle button changed the selection'
  },
  {
    name: 'observer-scope-not-a-stop',
    file: 'ui/app.slint',
    before: '        focus-on-tab-navigation: false;\n',
    after: '',
    native: true,
    test: 'tab_cycles_tree_divider_and_source_while_find_is_closed',
    failure: 'Tab must cycle tree, divider, and source only'
  },
  {
    name: 'find-scope-not-a-stop',
    file: 'ui/find.slint',
    before: '        focus-on-tab-navigation: false;\n',
    after: '',
    native: true,
    test: 'tab_visits_tree_source_and_open_find_bar_in_reading_order',
    failure: 'Tab order with an open find bar'
  },
  {
    name: 'back-tab-leaves-source',
    file: 'ui/app.slint',
    before: ' || event.text == Key.Backtab',
    after: '',
    native: true,
    test: 'tab_cycles_tree_divider_and_source_while_find_is_closed',
    failure: 'the dedicated back-tab key did not leave the source view'
  },
  // Overscan tile: a view still inside the tile must not reach render, so it spends no tile, row, or image.
  {
    name: 'overscan-early-return',
    file: 'src/native/viewport.rs',
    before: '        if changed {\n            render(&window, &state);\n        } else {',
    after: '        if true {\n            render(&window, &state);\n        } else {',
    native: true,
    test: 'scrolling_inside_the_overscan_tile_does_no_source_work',
    failure: 'scrolling inside the overscan tile must not enter render'
  },
  // Scroll re-center: a reader's re-center that the worker should build must not reach the window thread's shaping and painting.
  {
    name: 'recenter-on-window-thread',
    file: 'src/native/viewport.rs',
    before: '        if current.shown.width == current.width {\n            current.scroll_wanted',
    after: '        if false {\n            current.scroll_wanted',
    native: true,
    test: 'leaving_the_overscan_tile_re_centers_on_the_worker_thread',
    failure: 'the window thread paints no tile for a scroll re-center'
  },
  // A new wrap width: the window thread paints the tile for it within a counted allowance; what does not fit goes to the worker.
  {
    name: 'resize-on-window-thread',
    file: 'src/native/viewport.rs',
    before: '            current.rewrap = true;',
    after: '            current.scroll_wanted = Some(tile::requested(current));',
    native: true,
    test: 'the_first_frame_after_a_new_width_is_wrapped_to_it',
    failure: 'the displayed tile is not for the new width'
  },
  {
    name: 'drawn-frame-after-resize',
    file: 'src/native/viewport.rs',
    before: '            current.rewrap = true;',
    after: '            current.scroll_wanted = Some(tile::requested(current));',
    native: true,
    test: 'a_frame_drawn_right_after_a_resize_event_is_wrapped_to_the_new_width',
    failure: 'rows of the drawn frame run to its right edge'
  },
  {
    name: 'rewrap-view-past-cap',
    file: 'src/native/rewrap.rs',
    before: 'if requested.count > REWRAP_LINES {',
    after: 'if false {',
    also: [
      {
        file: 'src/native/rewrap.rs',
        before: '                lines: REWRAP_LINES,',
        after: '                lines: usize::MAX,'
      },
      {
        file: 'src/native/rewrap.rs',
        before: 'return columns * rows * 4 <= REWRAP_RASTER_BYTES;',
        after: 'return true;'
      }
    ],
    native: true,
    test: 'a_view_taller_than_the_clip_cap_is_left_to_the_worker',
    failure: 'brought in lines for a view past the cap'
  },
  {
    name: 'rewrap-lines-bound',
    file: 'src/native/rewrap.rs',
    before: 'if requested.count > REWRAP_LINES {',
    after: 'if false {',
    also: [{
      file: 'src/native/rewrap.rs',
      before: '                lines: REWRAP_LINES,',
      after: '                lines: usize::MAX,'
    }],
    native: true,
    test: 'a_view_with_more_lines_than_the_allowance_is_left_to_the_worker',
    failure: 'was not left to the worker'
  },
  {
    name: 'rewrap-work-budget',
    file: 'src/shaped_text/pass.rs',
    before: '&& !limit.spend(line_work(document, row))',
    after: '&& !limit.spend(0)',
    native: true,
    test: 'lines_over_the_work_allowance_are_left_to_the_worker',
    failure: 'was not left to the worker'
  },
  {
    name: 'rewrap-tab-passes',
    file: 'src/shaped_text/pass.rs',
    before: '1 + passes_for(length)',
    after: '1',
    native: true,
    test: 'tabbed_lines_are_charged_for_their_corrective_passes_and_left_to_the_worker',
    failure: 'was not left to the worker'
  },
  {
    name: 'rewrap-raster-bound',
    file: 'src/native/rewrap.rs',
    before: 'return columns * rows * 4 <= REWRAP_RASTER_BYTES;',
    after: 'return true;',
    native: true,
    test: 'a_tile_with_a_huge_raster_is_left_to_the_worker',
    failure: 'was not left to the worker'
  },
  // Soft wrap keys: Home and End by visual row, Up and Down and paging by visual row, and the side of a wrap offset.
  {
    name: 'home-row-start',
    file: 'src/line_boundary.rs',
    before: 'return downstream(rows[row].start);',
    after: 'return downstream(line_start);',
    integration: 'wrap_keys',
    test: 'home_goes_to_the_row_start_then_the_first_non_blank',
    failure: 'inside the last row'
  },
  {
    name: 'home-continuation-start',
    file: 'src/line_boundary.rs',
    before: 'if head > rows[row].start {',
    after: 'if true {',
    integration: 'wrap_keys',
    test: 'home_goes_to_the_row_start_then_the_first_non_blank',
    failure: 'at a continuation row start: the first non-blank'
  },
  {
    name: 'home-first-row-toggle',
    file: 'src/line_boundary.rs',
    before: 'Some(indent) if indent < head => downstream(indent),',
    after: 'Some(indent) if false => downstream(indent),',
    integration: 'wrap_keys',
    test: 'home_goes_to_the_row_start_then_the_first_non_blank',
    failure: 'an end of the first row, past the first non-blank'
  },
  {
    name: 'end-trailing-blanks',
    file: 'src/line_boundary.rs',
    before: String.raw`if text.char(index) != ' ' && text.char(index) != '\t' {`,
    after: 'if true {',
    integration: 'wrap_keys',
    test: 'end_goes_to_the_row_end_then_the_line_end',
    failure: 'before the two trailing blanks of the first row'
  },
  {
    name: 'end-upper-row-side',
    file: 'src/line_boundary.rs',
    before: 'affinity: if row < last {',
    after: 'affinity: if false {',
    integration: 'wrap_keys',
    test: 'end_goes_to_the_row_end_then_the_line_end',
    failure: 'the end of the upper row is drawn on it'
  },
  {
    name: 'end-from-row-end',
    file: 'src/line_boundary.rs',
    before: 'if head == rows[row].end && row < last {',
    after: 'if false {',
    integration: 'wrap_keys',
    test: 'end_goes_to_the_row_end_then_the_line_end',
    failure: 'from the end of an upper row to the line end'
  },
  {
    name: 'end-blank-row-whole',
    file: 'src/line_boundary.rs',
    before: 'if starts_row {',
    after: 'if false {',
    integration: 'wrap_keys',
    test: 'end_goes_to_the_row_end_then_the_line_end',
    failure: 'a row of blanks only keeps its whole end'
  },
  {
    name: 'vertical-wrapped-rows',
    file: 'src/vertical_motion.rs',
    before: 'let current = shaper.wrapped_row(document, line, scale, width);',
    after: 'let current = shaper.row(document, line, scale);',
    integration: 'wrap_keys',
    test: 'down_and_up_visit_every_visual_row',
    failure: 'Down 1'
  },
  {
    name: 'vertical-remembered-side',
    file: 'src/vertical_motion.rs',
    before: '        && column.affinity == affinity\n',
    after: '        && true\n',
    integration: 'wrap_keys',
    test: 'a_remembered_column_belongs_to_one_side_of_a_wrap_offset',
    failure: 'moved a caret at the end of the upper row'
  },
  {
    name: 'page-counts-rows',
    file: 'src/row_map.rs',
    before: 'if row >= self.rows_of(line) {',
    after: 'if true {',
    integration: 'wrap_rows',
    test: 'a_page_step_counts_visual_rows_with_the_blocks_above_their_first_rows',
    failure: 'the first row of line 3 carries its 26 px block'
  },
  {
    name: 'select-keeps-side',
    file: 'src/document.rs',
    before: '            affinity: position.affinity,\n        };',
    after: '            affinity: ReadingAffinity::Downstream,\n        };',
    integration: 'document',
    test: 'the_side_of_a_wrap_offset_is_kept_by_selection_and_by_a_reload_that_leaves_the_head',
    failure: 'a selection keeps the side it names'
  },
  {
    name: 'reload-resets-side',
    file: 'src/document.rs',
    before: 'if mapped.head != position.head {',
    after: 'if false {',
    integration: 'document',
    test: 'the_side_of_a_wrap_offset_is_kept_by_selection_and_by_a_reload_that_leaves_the_head',
    failure: 'a head that moved takes the default side'
  },
  {
    name: 'empty-tail-not-a-row',
    file: 'src/shaped_row.rs',
    before: 'return self.layout.len() - usize::from(self.has_empty_tail());',
    after: 'return self.layout.len();',
    integration: 'wrap_keys',
    test: 'a_hanging_blank_at_the_end_of_the_text_leaves_no_empty_row',
    failure: 'no counted row is empty'
  },
  {
    name: 'indent-scale',
    file: 'src/shaped_text/layout.rs',
    before: 'let space = self.space_advance(request.scale) / request.scale;',
    after: 'let space = self.space_advance(request.scale);',
    integration: 'wrap',
    test: 'continuation_row_starts_at_the_indent',
    failure: 'scale 2: the continuation row starts at'
  },
  {
    name: 'rebreak-indent-scale',
    file: 'src/shaped_text/pass.rs',
    before: 'let space = self.space_advance(scale) / scale;',
    after: 'let space = self.space_advance(scale);',
    integration: 'wrap_rows',
    test: 'a_new_width_breaks_kept_rows_like_a_fresh_shaping_at_scale_two',
    failure: 'broken again like a fresh shaping'
  },
  // Soft wrap keys and pointer in the window.
  {
    name: 'key-end-follows-rows',
    file: 'src/native/caret_keys.rs',
    before: '        return Some(Edge::End);\n',
    after: '        return None;\n',
    native: true,
    test: 'home_and_end_follow_the_visual_rows',
    failure: 'End goes before the blanks that end the first row'
  },
  {
    name: 'page-by-visual-rows',
    file: 'src/native/caret_keys.rs',
    before: '(up as isize, down as isize)',
    after: '(up as isize, 1)',
    native: true,
    test: 'page_keys_move_by_visual_rows_and_keep_the_caret_in_view',
    failure: 'moves the caret by'
  },
  {
    name: 'word-keys-by-offset',
    file: 'src/native/caret_keys.rs',
    before: 'modified = Some(Motion::WordRight);',
    after: 'modified = Some(Motion::Right);',
    native: true,
    test: 'word_motion_crosses_a_wrap_offset_by_document_offset',
    failure: 'Ctrl+Right from'
  },
  {
    name: 'click-keeps-side',
    file: 'src/native/input.rs',
    before: '        position.affinity = if position.head == hit {\n            side\n        } else {',
    after: '        position.affinity = if false {\n            side\n        } else {',
    native: true,
    test: 'a_click_at_a_wrap_offset_keeps_the_side_that_was_clicked',
    failure: "right of the upper row's last glyph the caret is on the upper row"
  },
  {
    name: 'click-counts-visual-rows',
    file: 'src/native/input.rs',
    before: 'let row = line + current.row_map.line_rows().extra_before(line) + visual;',
    after: 'let row = line;',
    native: true,
    test: 'quick_presses_on_two_rows_of_one_line_are_not_a_double_click',
    failure: 'a second press on the next row of the line is a single click'
  },
  {
    name: 'drag-visual-row',
    file: 'src/native/input.rs',
    before: 'let hit = candidate.hit_at(x, within, view.viewport.scale);',
    after: 'let hit = candidate.hit_at(x, 0.0, view.viewport.scale);',
    native: true,
    test: 'a_drag_selects_across_visual_rows',
    failure: 'the drag reaches the third row'
  },
  {
    name: 'triple-click-whole-line',
    file: 'src/pointer_selection.rs',
    before: 'return line_range(text, position);',
    after: 'return word_range(text, position);',
    native: true,
    test: 'double_and_triple_clicks_work_on_wrapped_lines',
    failure: 'the triple click takes the whole line'
  },
  {
    name: 'view-follows-visual-row',
    file: 'src/native/viewport.rs',
    before: 'return row.caret_at(position, affinity, view.viewport.scale).row;',
    after: 'return 0;',
    native: true,
    test: 'the_view_follows_the_caret_through_every_visual_row',
    failure: 'left the caret row out of view'
  },
  {
    name: 'reveal-measures-its-line',
    file: 'src/native/viewport.rs',
    before: '    if down > 0 && has_wrap_width(current.width) {',
    after: '    if false {',
    native: true,
    test: 'revealing_a_late_row_of_an_unmeasured_last_line_puts_it_in_view',
    failure: 'the revealed range is outside the view'
  },
  // Minimap: the viewport box follows the scroll, a press centers its row, a drag scrolls with the box, and the wheel
  // over it reaches the view.
  {
    name: 'minimap-box-share',
    file: 'ui/app.slint',
    before: 'max(0px, root.minimap-track - root.minimap-box-height) * clamp(-scroll.content-y / root.minimap-range, 0, 1)',
    after: 'max(0px, root.minimap-track - root.minimap-box-height) * 0',
    native: true,
    test: 'the_box_matches_the_geometry_at_every_offset',
    failure: 'box top'
  },
  {
    name: 'minimap-slide-share',
    file: 'ui/app.slint',
    before: 'root.minimap-track) * clamp(-scroll.content-y / root.minimap-range, 0, 1)',
    after: 'root.minimap-track) * 0',
    native: true,
    test: 'the_box_matches_the_geometry_at_every_offset',
    failure: 'the picture\'s slide'
  },
  {
    name: 'minimap-drag-ratio',
    file: 'src/minimap/geometry.rs',
    before: 'return (start_offset + (y - start_y) * range / room).clamp(0.0, range);',
    after: 'return (start_offset + (y - start_y)).clamp(0.0, range);',
    integration: 'minimap',
    test: 'dragging_the_box_moves_it_with_the_pointer',
    failure: 'put the box at'
  },
  {
    name: 'minimap-position-clamp',
    file: 'src/minimap/geometry.rs',
    before: 'return ((y.clamp(0.0, track) + self.slide(offset)) / self.scale()).min(self.content);',
    after: 'return ((y + self.slide(offset)) / self.scale()).min(self.content);',
    integration: 'minimap',
    test: 'positions_outside_the_range_are_clamped_at_both_ends',
    failure: equality
  },
  // Minimap picture: a Vello scene of the window's own shaped lines drawn by the one renderer in chunks of at most 512 rows,
  // with the marks of the markup, a row cache that shapes only the lines that changed, and a slice that fits the device.
  {
    name: 'minimap-renders-glyphs',
    file: 'src/minimap/scene.rs',
    before: 'Ok(drawn) => items.extend(drawn),',
    after: 'Ok(_) => {}',
    native: true,
    test: 'the_minimap_of_a_tall_window_is_a_picture_of_glyphs_not_blocks',
    failure: 'inked rows'
  },
  {
    name: 'minimap-glyph-inks',
    file: 'src/minimap/scene.rs',
    before: 'Ok(drawn) => items.extend(drawn),',
    after: 'Ok(_) => {}',
    integration: 'minimap_scene',
    test: 'a_slice_draws_the_glyphs_of_its_lines_in_the_palette_inks',
    failure: 'a run for every line at least'
  },
  {
    name: 'minimap-fills-selection',
    file: 'src/minimap/fills.rs',
    before: '        fill(&mut items, cell, 0, fills.selection);',
    after: '        let _ = (cell, fills.selection);',
    native: true,
    test: 'the_minimap_of_a_selection_is_the_average_of_the_windows_pixels',
    failure: 'a selection at scale 1'
  },
  {
    name: 'minimap-fills-joined',
    file: 'src/minimap/fills.rs',
    before: '    for cell in joined(selected) {',
    after: '    for cell in selected {',
    integration: 'minimap_scene',
    test: 'the_selection_and_the_matches_are_marks_under_the_glyphs',
    failure: 'one mark for each of the two lines'
  },
  {
    name: 'minimap-fills-match',
    file: 'src/minimap/fills.rs',
    before: '        fill(&mut items, cell, 0, faded(fills.foreground, MATCH_FILL));',
    after: '        let _ = MATCH_FILL;',
    native: true,
    test: 'the_minimap_of_find_matches_is_the_average_of_the_windows_pixels',
    failure: 'find matches at scale 1'
  },
  {
    name: 'minimap-fills-boundary',
    file: 'src/minimap/fills.rs',
    before: '        fill(\n            &mut items,\n            cell,\n            width.max(1),\n            faded(fills.foreground, MATCH_BOUNDARY),\n        );',
    after: '        let _ = (width, MATCH_BOUNDARY);',
    native: true,
    test: 'the_minimap_of_find_matches_is_the_average_of_the_windows_pixels',
    failure: 'find matches at scale 1'
  },
  {
    name: 'minimap-frame-winding',
    file: 'src/tile_scene/encode.rs',
    before: '                    frame.move_to((inner.x0, inner.y0));\n                    frame.line_to((inner.x0, inner.y1));\n                    frame.line_to((inner.x1, inner.y1));\n                    frame.line_to((inner.x1, inner.y0));',
    after: '                    frame.move_to((inner.x0, inner.y0));\n                    frame.line_to((inner.x1, inner.y0));\n                    frame.line_to((inner.x1, inner.y1));\n                    frame.line_to((inner.x0, inner.y1));',
    also: [{
      file: 'src/tile_scene/encode.rs',
      before: '                    scene.fill(Fill::NonZero, Affine::IDENTITY, brush(*ink), None, &frame);',
      after: '                    scene.fill(Fill::EvenOdd, Affine::IDENTITY, brush(*ink), None, &frame);'
    }],
    native: true,
    test: 'a_frame_scaled_down_keeps_the_coverage_of_its_edges',
    failure: 'edge alpha'
  },
  {
    name: 'minimap-line-key-text',
    file: 'src/minimap/line_cache.rs',
    before: '        digest.bytes(chunk.as_bytes());',
    after: '        let _ = chunk;',
    integration: 'minimap_scene',
    test: 'an_edit_shapes_only_the_lines_it_changes',
    failure: equality
  },
  {
    name: 'minimap-line-key-text-reload',
    file: 'src/minimap/line_cache.rs',
    before: '        digest.bytes(chunk.as_bytes());',
    after: '        let _ = chunk;',
    native: true,
    test: 'an_external_edit_of_fifty_thousand_lines_shapes_only_the_line_it_touches',
    failure: 'the first pictures shaped'
  },
  {
    name: 'minimap-line-key-styles',
    file: 'src/minimap/line_cache.rs',
    before: '        styles: styles_digest(styles, start, start + slice.len_chars()),',
    after: '        styles: 0,',
    integration: 'minimap_scene',
    test: 'new_syntax_classes_shape_only_the_lines_they_reach',
    failure: 'one class changed on one line'
  },
  {
    name: 'minimap-line-key-wrap',
    file: 'src/minimap/line_cache.rs',
    before: '        wrap: wrap.map_or(0, f32::to_bits),',
    after: '        wrap: 0,',
    integration: 'minimap_scene',
    test: 'an_edit_shapes_only_the_lines_it_changes',
    failure: 'another wrap width shapes every line again'
  },
  {
    name: 'minimap-line-key-scale',
    file: 'src/minimap/line_cache.rs',
    before: '        scale: scale.to_bits(),',
    after: '        scale: 0,',
    integration: 'minimap_scene',
    test: 'an_edit_shapes_only_the_lines_it_changes',
    failure: 'another scale shapes every line again'
  },
  {
    name: 'minimap-work-budget',
    file: 'src/minimap/shape.rs',
    before: '                if cost > left {',
    after: '                if false {',
    integration: 'minimap_scene',
    test: 'a_line_the_budget_cannot_pay_for_is_drawn_blank',
    failure: 'attempt to subtract with overflow'
  },
  {
    name: 'minimap-cancel',
    file: 'src/minimap/shape.rs',
    before: '        if line % 32 == 0 && cancelled.is_cancelled() {',
    after: '        if false {',
    integration: 'minimap_scene',
    test: 'a_cancelled_build_answers_nothing',
    failure: 'build(&mut shaper'
  },
  {
    name: 'minimap-bands-uncapped',
    file: 'src/native/minimap/request.rs',
    before: '        BAND,\n        usize::MAX,\n        current.minimap.heading,',
    after: '        BAND,\n        1,\n        current.minimap.heading,',
    native: true,
    test: 'a_picture_taller_than_the_device_limit_covers_the_whole_track',
    failure: 'the picture is'
  },
  {
    name: 'minimap-texture-limit-key',
    file: 'src/native/minimap/request.rs',
    before: '        texture_limit: ide_app::shaped_text::texture_dimension(),\n',
    after: '        texture_limit: 0,\n',
    native: true,
    test: 'textures_that_stack_show_the_picture_one_texture_shows',
    failure: 'the picture cut for the lowered texture limit did not arrive'
  },
  {
    name: 'minimap-texture-runs',
    file: 'src/minimap/plan.rs',
    before: '        if index > start && rows + u64::from(*height) > most {',
    after: '        if false {',
    integration: 'minimap_scene',
    test: 'chunks_are_grouped_into_textures_that_fit_the_limit',
    failure: equality
  },
  {
    name: 'minimap-texture-top',
    file: 'src/native/gpu_tile/slice.rs',
    before: '                top: (top + start) as f32,',
    after: '                top: top as f32,',
    native: true,
    test: 'textures_that_stack_show_the_picture_one_texture_shows',
    failure: 'the composited column'
  },
  {
    name: 'minimap-slices-in-place',
    file: 'src/native/gpu_tile/types.rs',
    before: '    let Some(list) = shown.as_any().downcast_ref::<VecModel<Slice>>() else {',
    after: '    let Some(list) = shown.as_any().downcast_ref::<VecModel<Slice>>().filter(|_| false) else {',
    native: true,
    test: 'a_picture_of_the_same_shape_changes_the_rows_of_the_list_and_never_replaces_it',
    failure: 'the window was given a new list of textures'
  },
  {
    name: 'minimap-picture-waits-for-frame',
    file: 'src/native/minimap/picture.rs',
    before: '    state\n        .borrow()\n        .minimap\n        .redraw\n',
    after: '    ask_for_a_frame(window);\n    state\n        .borrow()\n        .minimap\n        .redraw\n',
    native: true,
    test: 'a_picture_that_a_frame_draws_asks_for_no_frame_of_its_own',
    failure: 'a frame was asked for at the hand-over'
  },
  {
    name: 'minimap-picture-asks-when-idle',
    file: 'src/native/minimap/picture.rs',
    before: '            if !gpu.minimap_waiting() {\n                return;\n            }\n',
    after: '            if true {\n                return;\n            }\n',
    native: true,
    test: 'a_picture_that_no_frame_draws_asks_for_a_frame',
    failure: 'an idle window did not ask for a frame'
  },
  {
    name: 'tile-left-for-next-step',
    file: 'src/native/tile/wait.rs',
    before: '        Some(at) => STEP_WAIT.checked_sub(at.elapsed()),',
    after: '        Some(_) => None,',
    native: true,
    test: 'a_tile_that_finishes_between_two_steps_is_left_for_the_next_step',
    failure: 'the poll took a tile although the next scroll step was due'
  },
  {
    name: 'tile-taken-by-the-step',
    file: 'src/native/viewport.rs',
    before: '            tile::poll(&window, &state);\n',
    after: '',
    native: true,
    test: 'a_tile_that_finishes_between_two_steps_is_left_for_the_next_step',
    failure: 'no scroll step took the finished tile'
  },
  {
    name: 'tile-taken-by-the-poll-when-idle',
    file: 'src/native/tile/wait.rs',
    before: '        Some(at) => STEP_WAIT.checked_sub(at.elapsed()),',
    after: '        Some(_) => Some(STEP_WAIT),',
    native: true,
    test: 'a_tile_that_finishes_with_no_step_due_is_taken_by_the_poll',
    failure: 'did not finish the re-center'
  },
  {
    name: 'tile-wakes-when-the-wait-ends',
    file: 'src/native/tile/wait.rs',
    before: '    wake_when_wait_ends(window, state, left);\n',
    after: '',
    native: true,
    test: 'a_tile_left_for_a_step_that_never_comes_is_taken_when_the_wait_ends',
    failure: 'set no wake-up for the end of the wait'
  },
  {
    name: 'tile-wake-cancelled-by-the-poll',
    file: 'src/native/tile.rs',
    before: '        current.tile_wake.stop();\n',
    after: '',
    native: true,
    test: 'a_scroll_step_that_takes_a_tile_cancels_the_wake_up_for_the_end_of_the_wait',
    failure: 'the wake-up stays set after a step took the tile'
  },
  {
    name: 'tile-wake-covers-whole-milliseconds',
    file: 'src/native/tile/wait.rs',
    before: 'left.as_micros().div_ceil(1000)',
    after: '(left.as_micros() / 1000)',
    native: true,
    test: 'a_wake_up_is_set_for_a_whole_number_of_milliseconds_that_covers_the_wait',
    failure: 'is not the whole milliseconds that cover it'
  },
  {
    name: 'minimap-most-bands',
    file: 'src/minimap/plan.rs',
    before: '    return ((f64::from(limit) / rows).floor() as usize).max(1);',
    after: '    return ((f64::from(limit) / rows).ceil() as usize).max(1);',
    integration: 'minimap_scene',
    test: 'the_most_bands_fit_the_texture_limit_and_one_more_does_not',
    failure: 'pass the limit'
  },
  {
    name: 'minimap-chunk-rows',
    file: 'src/minimap/plan.rs',
    before: '        let end = (start + CHUNK_ROWS as usize).min(rows.end);',
    after: '        let end = rows.end;',
    integration: 'minimap_scene',
    test: 'a_tall_slice_is_cut_into_chunks_of_at_most_the_chunk_rows',
    failure: equality
  },
  // Measured on 2026-10-23: the test passes at chunks of up to 4096 rows (the renderer holds that many of the densest
  // text since selected rows are drawn once) and fails from 5120 rows, so the removed run takes a chunk as tall as the
  // widest slice.
  {
    name: 'minimap-chunk-size',
    file: 'src/minimap/plan.rs',
    before: 'pub const CHUNK_ROWS: u32 = 512;',
    after: 'pub const CHUNK_ROWS: u32 = 8192;',
    native: true,
    test: 'the_densest_chunks_are_not_blank',
    failure: 'nearly blank'
  },
  // Measured on 2026-10-23: two chunks drawn as one render keep their ink at 512 rows each and lose it at 4096 rows each
  // (8192 rows in one render), so this test is what keeps a margin of two inside the buffers.
  {
    name: 'minimap-chunk-margin',
    file: 'src/minimap/plan.rs',
    before: 'pub const CHUNK_ROWS: u32 = 512;',
    after: 'pub const CHUNK_ROWS: u32 = 4096;',
    native: true,
    test: 'the_chunk_size_leaves_a_factor_of_two_inside_what_one_render_holds',
    failure: 'one render of 8192 rows drew'
  },
  {
    name: 'minimap-chunk-cut',
    file: 'src/minimap/chunks.rs',
    before: '            if unit.reach.1 >= *low && unit.reach.0 <= *high {',
    after: '            if true {',
    integration: 'minimap_scene',
    test: 'the_cut_keeps_every_item_and_a_line_on_a_seam_in_both_chunks',
    failure: 'the cut keeps too much'
  },
  {
    name: 'minimap-chunk-copy-row',
    file: 'src/native/gpu_tile/slice.rs',
    before: '                row += chunk.height;',
    after: '                row += 0 * chunk.height;',
    native: true,
    test: 'a_picture_taller_than_the_device_limit_covers_the_whole_track',
    failure: 'is blank'
  },
  {
    name: 'minimap-slice-top',
    file: 'src/minimap/scene.rs',
    before: '        top: rows.start as u32,',
    after: '        top: 0,',
    integration: 'minimap_scene',
    test: 'a_long_text_shapes_only_the_lines_near_its_window',
    failure: equality
  },
  {
    name: 'minimap-window-key-selection',
    file: 'src/native/minimap/request.rs',
    before: '        selection,\n        find,\n',
    after: '        selection: {\n            let _ = selection;\n            None\n        },\n        find,\n',
    native: true,
    test: 'the_minimap_of_a_selection_is_the_average_of_the_windows_pixels',
    failure: 'the minimap picture did not follow the change'
  },
  {
    name: 'minimap-text-x',
    file: 'src/minimap/horizontal.rs',
    before: '    return (x / width).clamp(0.0, 1.0) * span;',
    after: '    return (x / width) * span;',
    integration: 'minimap',
    test: 'a_position_across_the_minimap_is_the_same_share_of_the_texts_width',
    failure: equality
  },
  {
    name: 'minimap-press-column',
    file: 'src/native/minimap/aim.rs',
    before: '    let across = text_x(\n        press.x,',
    after: '    let across = text_x(\n        0.0,',
    native: true,
    test: 'a_press_across_the_minimap_puts_the_caret_in_the_same_share_of_the_text',
    failure: 'do not grow across the minimap'
  },
  {
    name: 'minimap-press-centers',
    file: 'src/native/minimap/aim.rs',
    before: '.centered(top + CODE_ROW / 2.0)',
    after: '.centered(top)',
    native: true,
    test: 'a_press_outside_the_box_jumps_to_the_row_and_the_keyboard_still_works',
    failure: 'the pressed row is centered'
  },
  {
    name: 'minimap-press-caret',
    file: 'src/native/minimap/aim.rs',
    before: '    current.document.select(position);\n',
    after: '',
    native: true,
    test: 'a_press_outside_the_box_jumps_to_the_row_and_the_keyboard_still_works',
    failure: 'the caret is on the pressed row'
  },
  {
    name: 'minimap-shift-anchor',
    file: 'src/native/minimap/aim.rs',
    before: '    if !press.shift {\n        position.anchor = hit;\n    }\n',
    after: '    position.anchor = hit;\n',
    native: true,
    test: 'a_press_outside_the_box_jumps_to_the_row_and_the_keyboard_still_works',
    failure: 'a Shift press keeps the anchor'
  },
  {
    name: 'minimap-drag-scrolls',
    file: 'src/native/minimap/pointer.rs',
    before: '        scroll_to(&active, &drag_state, offset);\n',
    after: '        let _ = offset;\n',
    native: true,
    test: 'dragging_the_box_scrolls_continuously_and_release_ends_it',
    failure: 'step 1'
  },
  {
    name: 'minimap-release-ends-drag',
    file: 'src/native/minimap/pointer.rs',
    before: '        release_state.borrow_mut().minimap.drag = None;\n',
    after: '        let _ = &release_state;\n',
    native: true,
    test: 'dragging_the_box_scrolls_continuously_and_release_ends_it',
    failure: 'after the release the pointer moves nothing'
  },
  {
    name: 'minimap-wheel-reaches-view',
    file: 'ui/minimap.slint',
    before: '        moved => {\n            if !self.pressed { return; }\n            root.drag(self.mouse-y);\n        }\n',
    after: '        moved => {\n            if !self.pressed { return; }\n            root.drag(self.mouse-y);\n        }\n        scroll-event(event) => { return EventResult.accept; }\n',
    native: true,
    test: 'the_wheel_over_the_minimap_scrolls_like_the_wheel_over_the_text',
    failure: 'the wheel over the minimap scrolled by the same amount'
  },
  // Minimap worker boundary: the picture is valid for the text and never for the scroll offset, it is built on the
  // worker, and a stale picture is never shown.
  {
    name: 'minimap-built-on-worker',
    file: 'src/native/minimap_worker.rs',
    before: '.name(THREAD_NAME.to_string())',
    after: '.name("window".to_string())',
    native: true,
    test: 'the_picture_is_built_on_the_worker_and_stays_inside_its_bounds',
    failure: 'a picture was built off the worker'
  },
  {
    name: 'minimap-follows-measurement',
    file: 'src/native/minimap/pace.rs',
    before: '    if !steady {\n        return Plan::Wait(DEBOUNCE);',
    after: '    if true {\n        return Plan::Wait(DEBOUNCE);',
    native: true,
    test: 'each_kind_of_change_has_its_own_pace',
    failure: 'after the slide period are posted at once'
  },
  {
    name: 'minimap-resize-keeps-wait',
    file: 'src/native/minimap/pace.rs',
    before: '    if waiting {\n        return Plan::Keep;\n    }',
    after: '    if false {\n        return Plan::Keep;\n    }',
    native: true,
    test: 'each_kind_of_change_has_its_own_pace',
    failure: 'a wait that is already running is kept'
  },
  {
    name: 'minimap-throttle-period',
    file: 'src/native/minimap/pace.rs',
    before: '    if since >= period {\n        return Plan::Post;\n    }',
    after: '    if false {\n        return Plan::Post;\n    }',
    native: true,
    test: 'each_kind_of_change_has_its_own_pace',
    failure: 'overflow when subtracting durations'
  },
  {
    name: 'minimap-slide-period',
    file: 'src/native/minimap/pace.rs',
    before: '    let period = if scrolling { SLIDE } else { THROTTLE };',
    after: '    let period = THROTTLE;',
    native: true,
    test: 'each_kind_of_change_has_its_own_pace',
    failure: 'other bands inside the period'
  },
  {
    name: 'minimap-key-has-bands',
    file: 'src/native/minimap/request.rs',
    before: '        window: (bands.start, bands.end),',
    after: '        window: (0, 0),',
    native: true,
    test: 'a_scroll_posts_a_request_only_when_it_names_other_bands',
    failure: 'the picture of the scrolled bands did not arrive'
  },
  {
    name: 'minimap-scroll-notes-bands',
    file: 'src/native/viewport.rs',
    before: '            super::minimap::note(&window, &state);',
    after: '            let _ = &window;',
    native: true,
    test: 'a_scroll_posts_a_request_only_when_it_names_other_bands',
    failure: 'the picture of the scrolled bands did not arrive'
  },
  {
    name: 'minimap-slide-offset',
    file: 'src/minimap/geometry.rs',
    before: '        return overhang * (offset / range).clamp(0.0, 1.0);',
    after: '        return overhang * 0.0 * (offset / range).clamp(0.0, 1.0);',
    integration: 'minimap',
    test: 'a_long_text_keeps_the_scale_and_its_picture_slides_past_the_track',
    failure: 'slide(geometry.max_offset())'
  },
  {
    name: 'minimap-window-margin',
    file: 'src/minimap/geometry.rs',
    before: '            (((from - behind as f32 * step) / step).floor().max(0.0) as usize).min(total - 1);',
    after: '            ((from / step).floor().max(0.0) as usize).min(total - 1);',
    integration: 'minimap',
    test: 'the_bands_to_keep_surround_the_part_of_the_picture_in_view',
    failure: 'after the part in view'
  },
  // A fling outruns a picture that holds one band beyond the track: the window holds more bands on the side the view heads toward.
  {
    name: 'minimap-lead-down',
    file: 'src/minimap/plan.rs',
    before: '            Self::Down { .. } => (1, LEAD),',
    after: '            Self::Down { .. } => (1, 1),',
    integration: 'minimap',
    test: 'the_window_of_a_fling_reaches_ahead_on_the_side_it_heads_toward',
    failure: 'heading down holds the lead after the track'
  },
  {
    name: 'minimap-lead-up',
    file: 'src/minimap/plan.rs',
    before: '            Self::Up { .. } => (LEAD, 1),',
    after: '            Self::Up { .. } => (1, 1),',
    integration: 'minimap',
    test: 'the_window_of_a_fling_reaches_ahead_on_the_side_it_heads_toward',
    failure: 'heading up holds the lead before the track'
  },
  {
    name: 'minimap-heading-needs-a-band',
    file: 'src/minimap/plan.rs',
    before: '        if moved.abs() < step {\n            return self;\n        }',
    after: '        if false {\n            return self;\n        }',
    integration: 'minimap',
    test: 'a_heading_follows_the_track_by_whole_bands',
    failure: 'less than a band changes nothing'
  },
  {
    name: 'minimap-heading-followed',
    file: 'src/native/minimap/request.rs',
    before: '    follow(window, &mut current);\n',
    after: '',
    native: true,
    test: 'a_fling_is_given_a_picture_that_reaches_the_bands_it_is_heading_toward',
    failure: 'a fling down is not heading down'
  },
  {
    name: 'minimap-window-has-heading',
    file: 'src/native/minimap/request.rs',
    before: '        usize::MAX,\n        current.minimap.heading,',
    after: '        usize::MAX,\n        Heading::Still { at: 0.0 },',
    native: true,
    test: 'a_fling_is_given_a_picture_that_reaches_the_bands_it_is_heading_toward',
    failure: 'the picture of the scrolled bands did not arrive'
  },
  {
    name: 'minimap-stale-text',
    file: 'src/native/minimap/picture.rs',
    before: '&& reply.key.stamp == displayed(&current);',
    after: '&& true;',
    native: true,
    test: 'a_stale_picture_is_dropped_and_a_current_one_is_shown',
    failure: 'a stale picture was set'
  },
  {
    name: 'minimap-older-request',
    file: 'src/native/minimap/picture.rs',
    before: 'let fresh = reply.id >= current.minimap.shown_id &&',
    after: 'let fresh = true &&',
    native: true,
    test: 'a_stale_picture_is_dropped_and_a_current_one_is_shown',
    failure: 'a stale picture was set'
  },
  // Markdown: the palette entries, the injection of fenced languages, and the ink and face of each markup role.
  {
    name: 'markup-scope-heading',
    file: 'src/syntax.rs',
    before: '    "markup.heading",\n    "markup.bold",',
    after: '    "markup.headings",\n    "markup.bold",',
    integration: 'syntax_markdown',
    test: 'atx_headings_are_painted_as_headings',
    failure: 'expected markup.heading on'
  },
  {
    name: 'markup-raw-block-unpainted',
    file: 'src/syntax.rs',
    before: '    "markup.raw.inline",\n',
    after: '    "markup.raw",\n',
    integration: 'syntax_markdown',
    test: 'fenced_code_has_no_block_color',
    failure: 'a fenced block is painted with a block color'
  },
  {
    name: 'fence-language-injection',
    file: 'src/syntax_loader.rs',
    before: 'return self.helix.language_for_marker(marker);',
    after: 'return None;',
    integration: 'syntax_markdown',
    test: 'fenced_code_is_painted_in_its_own_language',
    failure: 'expected keyword on'
  },
  {
    name: 'markup-heading-ink',
    file: 'src/code_colors.rs',
    before: 'role == 12 || role == HEADING_ROLE || role == LINK_ROLE',
    after: 'role == 12 || role == LINK_ROLE',
    integration: 'syntax_markdown_faces',
    test: 'markdown_roles_are_painted_in_their_hue_in_both_schemes',
    failure: 'runs are not the hue'
  },
  {
    name: 'markup-weight-push',
    file: 'src/shaped_text/layout.rs',
    before: 'if face.weight_offset != 0.0 {',
    after: 'if false {',
    integration: 'syntax_markdown_faces',
    test: 'heavy_roles_shape_in_a_heavier_instance_of_the_roman_face',
    failure: 'makes one heavier run'
  },
  {
    name: 'markup-italic-push',
    file: 'src/shaped_text/layout.rs',
    before: 'if face.italic {',
    after: 'if false {',
    integration: 'syntax_markdown_faces',
    test: 'italic_roles_use_the_real_italic_face',
    failure: 'role 16: '
  },
  {
    name: 'markup-strike-weight',
    file: 'src/source_style.rs',
    before: 'weight_offset: -100.0,',
    after: 'weight_offset: 0.0,',
    integration: 'syntax_markdown_faces',
    test: 'struck_text_is_lighter_than_the_source_weight',
    failure: 'faces: '
  },
  // Hints of an answer: a hint that stands on a line the answer did not ask about is not part of the answer, or the
  // same hints are added to that line again with every answer (the block of line 96 of a test file four rows, then
  // eight, then twelve, in the code view and in the minimap).
  {
    name: 'hints-asked-lines',
    file: 'src/annotation/blocks.rs',
    before: '            if !asked.contains(&line) {',
    after: '            if false && !asked.contains(&line) {',
    integration: 'annotation',
    test: 'hints_outside_the_asked_lines_are_not_part_of_an_answer',
    failure: 'an answer that repeated the hint of an unasked line added it again'
  },
  {
    name: 'hints-asked-lines-window',
    file: 'src/annotation/blocks.rs',
    before: '            if !asked.contains(&line) {',
    after: '            if false && !asked.contains(&line) {',
    native: true,
    test: 'an_answer_for_other_lines_adds_no_hint_to_a_line_it_did_not_ask_about',
    failure: 'an answer for lines 2 and 3 added hints to line 0'
  },
  // A press on the minimap is mapped again through the layout that follows it, once for each change, while nothing
  // else has moved the view: without the press remembered, the share of the scroll range kept, or the mapping run
  // after the new layout is installed, the first press on a far place stays where the incomplete layout put it;
  // without one of the rules that forget it (the view placed elsewhere, a scroll step not yet reported, the caret
  // moved, another text, another view size), a layout change takes the view away from what the reader did since.
  {
    name: 'minimap-aim-remembered',
    file: 'src/native/minimap/pointer.rs',
    before: '    aim::remember(&mut current, press, share, (offset, (width, height)));',
    after: '    let _ = (&press, share);',
    native: true,
    test: 'a_press_is_aimed_again_when_the_layout_changes',
    failure: 'the view is at the place the same press gives in the new layout'
  },
  {
    name: 'minimap-aim-share',
    file: 'src/native/minimap/aim.rs',
    before: '    return (offset / range).clamp(0.0, 1.0);',
    after: '    return 0.0;',
    native: true,
    test: 'a_press_is_aimed_again_when_the_layout_changes',
    failure: 'the view is at the place the same press gives in the new layout'
  },
  {
    name: 'minimap-aim-after-install',
    file: 'src/native/rows.rs',
    before: '    let kept = aim_again(current, scale, (offset, width, height)).unwrap_or(still);',
    after: '    let _ = aim_again;\n    let kept = still;',
    native: true,
    test: 'a_second_layout_change_aims_the_press_again_until_something_else_happens',
    failure: 'the second change aims it again'
  },
  {
    name: 'minimap-aim-placed-away',
    file: 'src/native/minimap/aim.rs',
    before: '        && aim.left.offset != offset',
    after: '        && false',
    native: true,
    test: 'a_layout_change_after_a_wheel_step_keeps_the_view_still',
    failure: 'the view is kept still across the new rows, not aimed at the press'
  },
  {
    name: 'minimap-aim-place-forgets',
    file: 'src/native/viewport.rs',
    before: '    forget_unless(current, offset);',
    after: '    let _ = forget_unless;',
    native: true,
    test: 'a_layout_change_after_a_wheel_step_keeps_the_view_still',
    failure: 'the view is kept still across the new rows, not aimed at the press'
  },
  {
    name: 'minimap-aim-unreported-step',
    file: 'src/native/minimap/aim.rs',
    before: '    if now.offset != aim.left.offset\n        || now.caret != aim.left.caret',
    after: '    if false\n        || now.caret != aim.left.caret',
    native: true,
    test: 'a_layout_change_during_an_unreported_scroll_step_keeps_the_view_still',
    failure: 'the view stays where the step put it'
  },
  {
    name: 'minimap-aim-caret',
    file: 'src/native/minimap/aim.rs',
    before: '        || now.caret != aim.left.caret',
    after: '        || false',
    native: true,
    test: 'a_layout_change_after_a_key_keeps_the_view_still',
    failure: 'the view is kept still across the new rows, not aimed at the press'
  },
  {
    name: 'minimap-aim-text',
    file: 'src/native/minimap/aim.rs',
    before: '        || now.text != aim.left.text',
    after: '        || false',
    native: true,
    test: 'a_layout_change_after_a_reload_keeps_the_view_still',
    failure: 'the view is kept still across the new rows, not aimed at the press'
  },
  {
    name: 'minimap-aim-view',
    file: 'src/native/minimap/aim.rs',
    before: '        || now.view != aim.left.view',
    after: '        || false',
    native: true,
    test: 'a_layout_change_after_a_resize_keeps_the_view_still',
    failure: 'the view is kept still across the new rows, not aimed at the press'
  },
  {
    name: 'minimap-aim-drag-start',
    file: 'src/native/minimap/aim.rs',
    before: '        drag.start_offset = wanted;',
    after: '        let _ = (&drag, wanted);',
    native: true,
    test: 'a_drag_follows_the_aimed_press_and_then_the_live_layout',
    failure: 'the drag moves the box from the aimed place, with the live layout'
  },
  // A view whose hint request would ask only lines that stored answers of the same text revision asked about sends no
  // request. The rules: the skip itself; a stored answer adds its lines (and nothing else does: a request that is
  // pending or failed never reaches the store); the lines of one revision belong to that revision only (an answer for
  // another revision starts afresh, and a query for another revision is never covered); answers that touch or overlap
  // cover their union; a range is covered only when one joined range holds all of it, ends included; an empty range
  // is never covered; opening the file in the worker again forgets what was asked.
  {
    name: 'hint-skip-covered',
    file: 'src/native/language/sync.rs',
    before: '    if covered {',
    after: '    if false && covered {',
    native: true,
    test: 'a_view_inside_the_answered_lines_sends_no_request',
    failure: 'a view whose request asks only answered lines sent a request'
  },
  {
    name: 'hint-skip-noted',
    file: 'src/annotation/blocks.rs',
    before: '        self.answered.note(snapshot.stamp, asked.clone());',
    after: '        let _ = &self.answered;',
    integration: 'annotation',
    test: 'the_lines_a_stored_answer_asked_about_are_covered',
    failure: 'the asked lines are not covered'
  },
  {
    name: 'hint-skip-revision-reset',
    file: 'src/annotation/coverage.rs',
    before: '            self.ranges.clear();\n            self.stamp = Some(stamp);',
    after: '            self.stamp = Some(stamp);',
    integration: 'annotation',
    test: 'covered_lines_belong_to_one_text_revision',
    failure: 'an answer for the next revision kept the lines the earlier revision had covered'
  },
  {
    name: 'hint-skip-edit',
    file: 'src/annotation/coverage.rs',
    before: '            self.ranges.clear();\n            self.stamp = Some(stamp);',
    after: '            self.stamp = Some(stamp);',
    native: true,
    test: 'an_edit_forgets_the_lines_the_earlier_revision_asked_about',
    failure: 'the scripted server did not receive the expected hint request'
  },
  {
    name: 'hint-skip-revision-query',
    file: 'src/annotation/coverage.rs',
    before: '        if self.stamp != Some(stamp) || lines.is_empty() {',
    after: '        if lines.is_empty() {',
    integration: 'annotation',
    test: 'covered_lines_belong_to_one_text_revision',
    failure: 'lines asked in one revision were covered in the next, before any answer for it'
  },
  {
    name: 'hint-skip-empty-range',
    file: 'src/annotation/coverage.rs',
    before: '        if self.stamp != Some(stamp) || lines.is_empty() {',
    after: '        if self.stamp != Some(stamp) {',
    integration: 'annotation',
    test: 'the_lines_a_stored_answer_asked_about_are_covered',
    failure: 'an empty range was covered'
  },
  {
    name: 'hint-skip-ends',
    file: 'src/annotation/coverage.rs',
    before: '            if range.start <= lines.start && lines.end <= range.end {',
    after: '            if range.start <= lines.start && lines.end < range.end {',
    integration: 'annotation',
    test: 'the_lines_a_stored_answer_asked_about_are_covered',
    failure: 'the asked lines are not covered'
  },
  {
    name: 'hint-skip-touching',
    file: 'src/annotation/coverage.rs',
    before: '                Some(last) if range.start <= last.end =>',
    after: '                Some(last) if range.start < last.end =>',
    integration: 'annotation',
    test: 'answers_that_overlap_or_touch_cover_their_union_but_not_a_gap',
    failure: 'three overlapping answers do not cover the lines together'
  },
  // A request recorded as covering its lines when it is sent, instead of when its answer is stored, makes a pending
  // or failed request count.
  {
    name: 'hint-skip-pending',
    file: 'src/native/language/sync.rs',
    before: '        language.hints.sent = Some((stamp, wanted));\n    }\n    return Ok(());',
    after: '        language.hints.sent = Some((stamp, wanted));\n        let text = source.borrow().document.text().clone();\n        let at = text.line_to_char(first);\n        let hint = ide_app::language::hints::InlayHint { position: at, label: String::from(": T"), kind: None, padding_left: false, padding_right: false, server: ide_app::language::identity::ServerIdentity { name: String::new(), instance: 0 } };\n        let _ = source.borrow_mut().annotations.accept_hints(stamp, &text, std::sync::Arc::new(ide_app::language::hints::HintsSnapshot { stamp, first_line: first, last_line: last, hints: vec![hint] }));\n    }\n    return Ok(());',
    native: true,
    test: 'a_pending_request_does_not_cover_its_lines',
    failure: 'the scripted server did not receive the expected hint request'
  },
  {
    name: 'hint-skip-failed',
    file: 'src/native/language/sync.rs',
    before: '        language.hints.sent = Some((stamp, wanted));\n    }\n    return Ok(());',
    after: '        language.hints.sent = Some((stamp, wanted));\n        let text = source.borrow().document.text().clone();\n        let at = text.line_to_char(first);\n        let hint = ide_app::language::hints::InlayHint { position: at, label: String::from(": T"), kind: None, padding_left: false, padding_right: false, server: ide_app::language::identity::ServerIdentity { name: String::new(), instance: 0 } };\n        let _ = source.borrow_mut().annotations.accept_hints(stamp, &text, std::sync::Arc::new(ide_app::language::hints::HintsSnapshot { stamp, first_line: first, last_line: last, hints: vec![hint] }));\n    }\n    return Ok(());',
    native: true,
    test: 'a_failed_request_does_not_cover_its_lines',
    failure: 'the scripted server did not receive the expected hint request'
  },
  // An answer that put no hint on its lines covers nothing, and takes those lines out of what earlier answers covered:
  // a server still loading the project answers with none, and the lines must be asked again.
  {
    name: 'hint-skip-empty-answer',
    file: 'src/annotation/blocks.rs',
    before: '        if inside > 0 {',
    after: '        if true {',
    integration: 'annotation',
    test: 'an_answer_with_no_hint_on_its_lines_covers_nothing',
    failure: 'an answer with no hint covered the lines it asked about'
  },
  {
    name: 'hint-skip-empty-answer-window',
    file: 'src/annotation/blocks.rs',
    before: '        if inside > 0 {',
    after: '        if true {',
    native: true,
    test: 'an_empty_answer_covers_nothing_so_the_same_lines_are_asked_again',
    failure: 'the scripted server did not receive the expected hint request'
  },
  {
    name: 'hint-skip-empty-uncover',
    file: 'src/annotation/blocks.rs',
    before: '            self.answered.uncover(asked.clone());',
    after: '            let _ = &self.answered;',
    integration: 'annotation',
    test: 'an_empty_answer_uncovers_the_lines_it_replaced',
    failure: 'lines an empty answer replaced stayed covered'
  },
  {
    name: 'hint-skip-uncover-left',
    file: 'src/annotation/coverage.rs',
    before: '            if range.start < lines.start {',
    after: '            if false {',
    integration: 'annotation',
    test: 'an_empty_answer_uncovers_the_lines_it_replaced',
    failure: 'answered_covers(SHOWN, 35..40)'
  },
  {
    name: 'hint-skip-uncover-right',
    file: 'src/annotation/coverage.rs',
    before: '            if lines.end < range.end {',
    after: '            if false {',
    integration: 'annotation',
    test: 'an_empty_answer_uncovers_the_lines_it_replaced',
    failure: 'answered_covers(SHOWN, 50..60)'
  },
  {
    name: 'hint-skip-uncover-apart',
    file: 'src/annotation/coverage.rs',
    before: '            if range.end <= lines.start || lines.end <= range.start {',
    after: '            if false {',
    integration: 'annotation',
    test: 'an_empty_answer_leaves_answers_apart_from_its_lines_covered',
    failure: 'an empty answer made the lines before its own covered'
  },
  {
    name: 'hint-skip-reopen',
    file: 'src/native/language/sync.rs',
    before: '    stored.annotations.forget_answered();',
    after: '    let _ = &mut stored;',
    native: true,
    test: 'opening_the_file_again_forgets_the_lines_asked_about',
    failure: 'the scripted server did not receive the expected hint request'
  },
  // New textures for the code tile, and the slices that show them, are made when the tile is handed over, not inside the
  // frame that draws it: a slice list the window is given inside a frame is not shown by that frame, and an idle window
  // draws no other, so the code column stayed blank beside the new rows.
  {
    name: 'tile-slices-prepared',
    file: 'src/native/gpu_tile/source.rs',
    before: '        if Self::oversize(stack, limit) || self.tile_textures_fit(stack) {',
    after: '        if true {',
    native: true,
    test: 'a_tile_of_another_size_gives_the_window_its_slices_before_any_frame',
    failure: 'the window holds the slices of the earlier tile after the press'
  },
  {
    name: 'tile-slices-prepared-skipped',
    file: 'src/native/gpu_tile/source.rs',
    before: '        if Self::oversize(stack, limit) || self.tile_textures_fit(stack) {',
    after: '        if true {',
    native: true,
    test: 'a_press_whose_request_is_skipped_gives_the_window_the_slices_of_its_tile',
    failure: 'the window still holds the slices of the tile before the press'
  },
  {
    name: 'tile-slices-replaced',
    file: 'src/native/gpu_tile/source.rs',
    before: '        self.replace_tile_textures(&device, stack, &mut outcome);',
    after: '        let _ = &mut outcome;',
    native: true,
    test: 'a_tile_of_another_size_gives_the_window_its_slices_before_any_frame',
    failure: 'the window holds the slices of the earlier tile after the press'
  },
  {
    name: 'tile-slices-applied',
    file: 'src/native/gpu_tile.rs',
    before: '        outcome.apply(window);',
    after: '        let _ = (outcome, window);',
    native: true,
    test: 'a_tile_of_another_size_gives_the_window_its_slices_before_any_frame',
    failure: 'the start drew no tile'
  },
  {
    name: 'tile-slices-applied-skipped',
    file: 'src/native/gpu_tile.rs',
    before: '        outcome.apply(window);',
    after: '        let _ = (outcome, window);',
    native: true,
    test: 'a_press_whose_request_is_skipped_gives_the_window_the_slices_of_its_tile',
    failure: 'the window still holds the slices of the tile before the press'
  },
  // The cause is the toolkit's frame discipline (src/native/repeater_frame_tests.rs): the frame that holds a change of
  // the slice list made inside it draws no row of a reset list and the old rows of a replaced one. These cases hand the
  // tile over inside the frame again, and the test counts the pixels the very next frame draws of it.
  {
    name: 'tile-slices-prepared-drawn',
    file: 'src/native/gpu_tile/source.rs',
    before: '        if Self::oversize(stack, limit) || self.tile_textures_fit(stack) {',
    after: '        if true {',
    native: true,
    test: 'the_frame_that_follows_a_hand_over_shows_the_tile_whatever_the_number_of_textures',
    failure: 'pixels of the tile and the next frame'
  },
  {
    name: 'tile-slices-applied-drawn',
    file: 'src/native/gpu_tile.rs',
    before: '        outcome.apply(window);',
    after: '        let _ = (outcome, window);',
    native: true,
    test: 'the_frame_that_follows_a_hand_over_shows_the_tile_whatever_the_number_of_textures',
    failure: 'so the test counts nothing'
  },
  // The very first tile of a window is handed over before the window's device is held, so its textures and slices are
  // made inside the first frame; that frame does not show a slice list it was given, so the notifier gives the window
  // the slices and asks for the next frame.
  {
    name: 'first-tile-slices-applied',
    file: 'src/native/gpu_tile.rs',
    before: '            outcome.apply(&active);',
    after: '            let _ = (&outcome, &active);',
    native: true,
    test: 'the_first_tile_of_a_window_gets_its_slices_in_the_first_frame_and_asks_for_the_next',
    failure: 'the first frame did not give the window the slices of the tile it drew'
  },
  {
    name: 'first-tile-frame-asked',
    file: 'src/native/gpu_tile.rs',
    before: '                active.window().request_redraw();',
    after: '                let _ = &active;',
    native: true,
    test: 'the_first_tile_of_a_window_gets_its_slices_in_the_first_frame_and_asks_for_the_next',
    failure: 'asked for no frame to show them'
  },
  {
    name: 'first-tile-frame-asked-control',
    file: 'src/native/gpu_tile.rs',
    before: '                active.window().request_redraw();',
    after: '                let _ = &active;',
    native: true,
    test: 'a_frame_that_makes_no_slices_in_it_asks_for_no_frame',
    failure: 'the first frame asked for no frame, so the test cannot tell'
  },
  {
    name: 'first-tile-replaced-noted',
    file: 'src/native/gpu_tile.rs',
    before: '            let replaced = outcome.tile.is_some();',
    after: '            let replaced = false;',
    native: true,
    test: 'the_first_tile_of_a_window_gets_its_slices_in_the_first_frame_and_asks_for_the_next',
    failure: 'asked for no frame to show them'
  },
  // The minimap's picture gets its textures and slices when it is handed over, for the same reason: the list of a new file
  // is a new one, and the frame that sets a new list does not show it.
  {
    name: 'minimap-slices-prepared',
    file: 'src/native/gpu_tile/slice.rs',
    before: '        if self.stack_fits(shape.width, &shape.sizes) {',
    after: '        if true {',
    native: true,
    test: 'the_first_picture_of_a_file_gives_the_window_its_slices_before_any_frame',
    failure: 'the window holds no slices of the first picture after its hand-over'
  },
  {
    name: 'minimap-slices-prepared-shape',
    file: 'src/native/gpu_tile/slice.rs',
    before: '        if self.stack_fits(shape.width, &shape.sizes) {',
    after: '        if true {',
    native: true,
    test: 'a_picture_of_another_shape_gives_the_window_its_slices_before_any_frame',
    failure: 'the window holds the slices of the earlier picture after the hand-over'
  },
  {
    name: 'minimap-slices-same-shape',
    file: 'src/native/gpu_tile/slice.rs',
    before: '        if self.stack_fits(shape.width, &shape.sizes) {',
    after: '        if false {',
    native: true,
    test: 'a_picture_of_another_shape_gives_the_window_its_slices_before_any_frame',
    failure: 'a picture of the same shape replaced the slices of the window outside a frame'
  },
  {
    name: 'minimap-slices-made',
    file: 'src/native/gpu_tile/slice.rs',
    before: '        if self.stack_textures(&device, (shape.width, &shape.sizes), &mut outcome) {',
    after: '        if false {',
    native: true,
    test: 'the_first_picture_of_a_file_gives_the_window_its_slices_before_any_frame',
    failure: 'the window holds no slices of the first picture after its hand-over'
  },
  {
    name: 'minimap-slices-applied',
    file: 'src/native/gpu_tile.rs',
    before: '        outcome.apply(window);',
    after: '        let _ = (outcome, window);',
    occurrence: 1,
    native: true,
    test: 'the_first_picture_of_a_file_gives_the_window_its_slices_before_any_frame',
    failure: 'the window holds no slices of the first picture after its hand-over'
  },
  {
    name: 'minimap-slices-applied-shape',
    file: 'src/native/gpu_tile.rs',
    before: '        outcome.apply(window);',
    after: '        let _ = (outcome, window);',
    occurrence: 1,
    native: true,
    test: 'a_picture_of_another_shape_gives_the_window_its_slices_before_any_frame',
    failure: 'the window holds the slices of the earlier picture after the hand-over'
  },
  // The same frame-discipline cases for the picture: handed over inside the frame again, the next frame draws less of it
  // than the frame after: the textures are made at the hand-over, and the slices the window gets in the frame are not drawn by it.
  {
    name: 'minimap-slices-prepared-drawn',
    file: 'src/native/gpu_tile/slice.rs',
    before: '        if self.stack_fits(shape.width, &shape.sizes) {',
    after: '        if true {',
    native: true,
    test: 'the_frame_that_follows_a_picture_shows_it_whatever_the_number_of_textures',
    failure: 'the frame that followed the hand-over drew'
  },
  {
    name: 'minimap-slices-applied-drawn',
    file: 'src/native/gpu_tile.rs',
    before: '        outcome.apply(window);',
    after: '        let _ = (outcome, window);',
    occurrence: 1,
    native: true,
    test: 'the_frame_that_follows_a_picture_shows_it_whatever_the_number_of_textures',
    failure: 'the frame that followed the hand-over drew'
  },
  // A wheel turn faster than the tile worker (src/native/wheel_tests.rs). The toolkit eases any wheel distance in 180 ms;
  // the view is drawn at the nearest offset the displayed tile holds until the tile for the real offset lands, and one
  // tile is asked for at the end of the ease and none for the steps on the way.
  {
    name: 'hold-clamp',
    file: 'ui/app.slint',
    before: '        : max(root.reach-least, min(root.reach-most, root.real-offset));',
    after: '        : root.real-offset;',
    native: true,
    test: 'the_view_is_drawn_at_the_tile_edge_until_the_tile_for_the_real_offset_lands',
    failure: 'the view is drawn at the last offset the displayed tile holds'
  },
  {
    name: 'hold-clamp-frames',
    file: 'ui/app.slint',
    before: '        : max(root.reach-least, min(root.reach-most, root.real-offset));',
    after: '        : root.real-offset;',
    native: true,
    test: 'no_frame_of_a_far_ease_is_blank',
    failure: 'the ease outran the tile, so frames were held'
  },
  {
    name: 'hold-group',
    file: 'ui/app.slint',
    before: '                        y: root.hold-shift;',
    after: '                        y: 0px;',
    native: true,
    test: 'the_view_is_drawn_at_the_tile_edge_until_the_tile_for_the_real_offset_lands',
    failure: 'the held view shows rows of the displayed tile, not a blank code area'
  },
  {
    name: 'hold-group-frames',
    file: 'ui/app.slint',
    before: '                        y: root.hold-shift;',
    after: '                        y: 0px;',
    native: true,
    test: 'no_frame_of_a_far_ease_is_blank',
    failure: 'frames of the ease showed no text'
  },
  {
    name: 'hold-pointer-press',
    file: 'ui/app.slint',
    before: '        return (pointer-y - root.hold-shift) / 1px;',
    after: '        return pointer-y / 1px;',
    native: true,
    test: 'a_press_on_a_held_view_lands_on_the_row_drawn_under_it',
    failure: 'a press on a held view lands on the row drawn under the pointer'
  },
  {
    name: 'hold-pointer-drag',
    file: 'ui/app.slint',
    before: '        return (pointer-y - root.hold-shift) / 1px;',
    after: '        return pointer-y / 1px;',
    native: true,
    test: 'a_drag_on_a_held_view_reaches_the_row_drawn_under_the_pointer',
    failure: 'a drag on a held view spans the rows drawn under its two ends'
  },
  {
    name: 'hold-reach-set',
    file: 'src/native/render/present.rs',
    before: '    window.set_hold_bottom(hold_bottom);',
    after: '    let _ = hold_bottom;',
    native: true,
    test: 'the_view_is_drawn_at_the_tile_edge_until_the_tile_for_the_real_offset_lands',
    failure: 'the reach of the tile ends within three view heights of the view'
  },
  {
    name: 'wheel-flicked-bound',
    file: 'src/native/viewport.rs',
    before: '            wheel::flicked(&window, &flick_state);',
    after: '            let _ = (&window, &flick_state);',
    native: true,
    test: 'a_far_wheel_turn_asks_for_one_tile_at_its_end',
    failure: 'the window follows the ease to its end'
  },
  {
    name: 'wheel-request-end',
    file: 'src/native/wheel.rs',
    before: '        request_window(&mut current, dest, wrap, height);',
    after: '        let _ = (&wrap, dest);',
    native: true,
    test: 'a_far_wheel_turn_asks_for_one_tile_at_its_end',
    failure: 'the tile of the end'
  },
  {
    name: 'wheel-steps-ask-nothing',
    file: 'src/native/viewport.rs',
    before: '    if wheel::following(current, offset) {',
    after: '    if false && wheel::following(current, offset) {',
    native: true,
    test: 'a_far_wheel_turn_asks_for_one_tile_at_its_end',
    failure: 'the tile of the end landed while the ease still ran'
  },
  {
    name: 'wheel-end-tile-accepted',
    file: 'src/native/tile.rs',
    before: '            || wheel::holds_end(current, built.bounds, height))',
    after: '            || false)',
    native: true,
    test: 'a_far_wheel_turn_asks_for_one_tile_at_its_end',
    failure: 'the tile of the end landed while the ease still ran'
  },
  {
    name: 'wheel-placement-releases',
    file: 'src/native/viewport.rs',
    before: '    wheel::release(current);',
    after: '    let _ = &current;',
    native: true,
    test: 'a_placement_ends_the_followed_ease',
    failure: 'a placement releases the ease the window followed'
  },
  {
    name: 'wheel-rows-refit',
    file: 'src/native/rows.rs',
    before: '        wheel::refit(current, width, height);',
    after: '        let _ = (width, height);',
    native: true,
    test: 'rows_that_arrive_during_a_followed_ease_move_the_tile_asked_for_with_them',
    failure: 'the tile asked for starts where the new map puts the line one view height above the end'
  },
  {
    name: 'wheel-near-turn-unfollowed',
    file: 'src/native/wheel.rs',
    before: '    let aimed = if covered { followed } else { steady };',
    after: '    let aimed = steady;',
    native: true,
    test: 'a_near_wheel_turn_asks_for_no_tile_and_a_turn_past_the_tile_for_one',
    failure: 'a turn the tile holds is not followed'
  },
  // A resting pointer while the view scrolls under it (src/native/language/pointer_scroll_tests.rs). The toolkit sends
  // no pointer event for text that moves under a still pointer, so the request names the character found again from the
  // pointer's place in the view when the rest is over, and a view that is still moving is not a rest.
  {
    name: 'hover-resolve-at-due',
    file: 'src/native/language/rest_step.rs',
    before: '    let resolved = pointer::character_at(&source.borrow(), spot.below_top + offset, spot.x);',
    after: '    let resolved = pointer::character_at(&source.borrow(), spot.below_top + spot.offset, spot.x);',
    native: true,
    test: 'resting_pointer_names_the_row_under_it_after_a_scroll',
    failure: 'hover for the row under the pointer'
  },
  {
    name: 'hover-resolve-at-due-far',
    file: 'src/native/language/rest_step.rs',
    before: '    let resolved = pointer::character_at(&source.borrow(), spot.below_top + offset, spot.x);',
    after: '    let resolved = pointer::character_at(&source.borrow(), spot.below_top + spot.offset, spot.x);',
    native: true,
    test: 'resting_pointer_names_the_row_under_it_after_a_far_jump',
    failure: 'hover for the row under the pointer'
  },
  {
    name: 'hover-spot-from-top',
    file: 'src/native/language/actions.rs',
    before: '            below_top: y - offset,',
    after: '            below_top: y,',
    native: true,
    test: 'pointer_moved_during_the_hold_names_the_settled_row',
    failure: 'hover for the row under the pointer'
  },
  {
    name: 'hover-view-moving-restarts',
    file: 'src/native/language/pointer.rs',
    before: '        if !(offset_moved || extent_moved || text_changed) {',
    after: '        if true {',
    native: true,
    test: 'a_view_still_scrolling_asks_nothing_until_it_stops',
    failure: 'a hover was asked for while the view moved'
  },
  {
    name: 'hover-view-moving-restarts-unit',
    file: 'src/native/language/pointer.rs',
    before: '        if !(offset_moved || extent_moved || text_changed) {',
    after: '        if true {',
    native: true,
    test: 'a_moving_view_restarts_a_rest_that_was_not_asked_for',
    failure: 'a moved view did not restart the rest'
  },
  {
    name: 'hover-view-move-tolerance',
    file: 'src/native/language/pointer.rs',
    before: 'const VIEW_MOVE: f32 = 0.5;',
    after: 'const VIEW_MOVE: f32 = 0.0;',
    native: true,
    test: 'a_moving_view_restarts_a_rest_that_was_not_asked_for',
    failure: 'rounding restarted the rest'
  },
  // A pointer that rests over no character while the view moves under it (src/native/language/pointer_blank_tests.rs).
  // The rest over no character starts again with the view, asks once the rest time has passed after the move, and
  // resolves the character against the displayed rows; in a view that stands still it asks nothing.
  {
    name: 'hover-offset-move-ignored',
    file: 'src/native/language/pointer.rs',
    before: '(view.offset - seen.offset).abs() > VIEW_MOVE;',
    after: 'false;',
    native: true,
    test: 'a_moving_view_restarts_a_rest_that_was_not_asked_for',
    failure: 'a moved view did not restart the rest'
  },
  {
    name: 'hover-extent-move-ignored',
    file: 'src/native/language/pointer.rs',
    before: '(view.extent - seen.extent).abs() > VIEW_MOVE;',
    after: 'false;',
    native: true,
    test: 'a_growing_text_restarts_a_rest_that_was_not_asked_for',
    failure: 'a taller text did not restart the rest'
  },
  {
    name: 'hover-blank-rest-never-due',
    file: 'src/native/language/pointer.rs',
    before: '        if character.is_none() && !self.shifted {',
    after: '        if character.is_none() {',
    native: true,
    test: 'a_rest_over_no_character_asks_when_a_scroll_puts_a_character_under_it',
    failure: 'no hover for the row under the pointer appeared after the scroll'
  },
  {
    name: 'hover-blank-rest-never-due-far',
    file: 'src/native/language/pointer.rs',
    before: '        if character.is_none() && !self.shifted {',
    after: '        if character.is_none() {',
    native: true,
    test: 'a_rest_over_no_character_asks_after_a_far_jump',
    failure: 'no hover for the row under the pointer appeared after the jump'
  },
  {
    name: 'hover-blank-rest-never-due-hints',
    file: 'src/native/language/pointer.rs',
    before: '        if character.is_none() && !self.shifted {',
    after: '        if character.is_none() {',
    native: true,
    test: 'a_rest_over_no_character_asks_when_hints_arrive_under_it',
    failure: 'no hover appeared for the line the hint rows put under the pointer'
  },
  {
    name: 'hover-blank-rest-settled-due',
    file: 'src/native/language/pointer.rs',
    before: '        if character.is_none() && !self.shifted {',
    after: '        if false {',
    native: true,
    test: 'a_rest_over_no_character_is_due_only_after_the_view_moved',
    failure: 'a settled rest over nothing is due'
  },
  {
    name: 'hover-blank-rest-settled-resolved',
    file: 'src/native/language/pointer.rs',
    before: '        if character.is_none() && !self.shifted {',
    after: '        if false {',
    native: true,
    test: 'a_rest_over_no_character_in_a_settled_view_asks_nothing',
    failure: 'a settled rest over nothing was resolved again'
  },
  {
    name: 'hover-view-move-marks-shifted',
    file: 'src/native/language/pointer.rs',
    before: '            self.shifted = true;',
    after: '            self.shifted = false;',
    native: true,
    test: 'a_rest_over_no_character_is_due_only_after_the_view_moved',
    failure: 'a moved view over nothing is not due'
  },
  {
    name: 'hover-found-nothing-clears-shifted',
    file: 'src/native/language/pointer.rs',
    before: '        self.shifted = false;',
    after: '        let _ = &self.shifted;',
    occurrence: 0,
    native: true,
    test: 'a_rest_over_no_character_is_due_only_after_the_view_moved',
    failure: 'a rest that found nothing is due again'
  },
  {
    name: 'hover-move-clears-shifted',
    file: 'src/native/language/pointer.rs',
    before: '        self.shifted = false;',
    after: '        let _ = &self.shifted;',
    occurrence: 1,
    native: true,
    test: 'a_rest_over_no_character_is_due_only_after_the_view_moved',
    failure: 'a new rest over nothing was due as if the view had moved'
  },
  {
    name: 'hover-found-nothing-called',
    file: 'src/native/language/rest_step.rs',
    before: '        language.rest.found_nothing();',
    after: '        let _ = &language;',
    native: true,
    test: 'a_rest_that_finds_no_character_after_a_scroll_asks_after_the_next_scroll',
    failure: 'a settled rest over nothing is due'
  },
  {
    name: 'hover-asked-marked',
    file: 'src/native/language/rest_step.rs',
    before: '    language.rest.asked_about(character);',
    after: '    let _ = (&language, character);',
    native: true,
    test: 'a_rest_that_was_asked_about_asks_once',
    // Without the mark the request is made again at every tick and each one replaces the one before it.
    // When the host is quiet enough no answer is ever shown; when answers outpace the ticks the popup
    // is shown, dismissed, and asked for again, which the second assertion names.
    failure: [
      'no hover appeared for the resting pointer',
      'the same rest asked again'
    ]
  },
  {
    name: 'hover-asked-about-marks',
    file: 'src/native/language/pointer.rs',
    before: '        self.asked = true;',
    after: '        self.asked = false;',
    native: true,
    test: 'a_rest_that_began_over_nothing_and_was_asked_about_a_character_is_not_idle',
    failure: 'the request was not marked'
  },
  {
    name: 'hover-asked-about-character',
    file: 'src/native/language/pointer.rs',
    before: '            self.at = Some((Some(character), since));',
    after: '            self.at = Some((None, since));',
    native: true,
    test: 'a_rest_that_began_over_nothing_and_was_asked_about_a_character_is_not_idle',
    failure: 'is idle as if over no character'
  },
  {
    name: 'hover-asked-about-character-popup',
    file: 'src/native/language/pointer.rs',
    before: '            self.at = Some((Some(character), since));',
    after: '            self.at = Some((None, since));',
    native: true,
    test: 'a_rest_over_no_character_asks_when_a_scroll_puts_a_character_under_it',
    failure: 'the popup closed while the pointer rested on the character it was asked about'
  },
  {
    name: 'hover-asked-about-character-far',
    file: 'src/native/language/pointer.rs',
    before: '            self.at = Some((Some(character), since));',
    after: '            self.at = Some((None, since));',
    native: true,
    test: 'a_rest_over_no_character_asks_after_a_far_jump',
    failure: 'the popup closed while the pointer rested on the character it was asked about'
  },
  {
    name: 'hover-spot-extent',
    file: 'src/native/language/actions.rs',
    before: '            extent: window.get_content_extent(),',
    after: '            extent: 0.0,',
    native: true,
    test: 'a_view_that_stands_still_keeps_the_moment_the_pointer_arrived',
    failure: 'a tick of a view that stood still started the rest again'
  },
  {
    name: 'hover-tick-extent',
    file: 'src/native/language/rest_step.rs',
    before: '        extent: window.get_content_extent(),',
    after: '        extent: 0.0,',
    native: true,
    test: 'a_view_that_stands_still_keeps_the_moment_the_pointer_arrived',
    failure: 'a tick of a view that stood still started the rest again'
  },
  {
    name: 'measure-rounds-capped',
    file: 'src/native/render/measure.rs',
    before: 'const ROUNDS: usize = 64;',
    after: 'const ROUNDS: usize = 3;',
    also: [{
      file: 'src/native/render/measure.rs',
      before: '                rows::absorb(current, measured.lines);\n                true',
      after: '                let _ = measured;\n                true'
    }],
    native: true,
    test: 'a_tile_taken_at_once_for_a_new_width_holds_only_measured_lines',
    failure: 'lines of the tile keep a stale height'
  },
  {
    name: 'hover-text-change-ignored',
    file: 'src/native/language/pointer.rs',
    before: '        let text_changed = view.text != seen.text;',
    after: '        let text_changed = false;',
    native: true,
    test: 'a_rest_over_no_character_asks_when_a_reload_puts_a_character_under_it',
    failure: 'no hover appeared for the identifier the reload put under the pointer'
  },
  {
    name: 'hover-text-change-ignored-unit',
    file: 'src/native/language/pointer.rs',
    before: '        let text_changed = view.text != seen.text;',
    after: '        let text_changed = false;',
    native: true,
    test: 'a_replaced_text_restarts_a_rest_that_was_not_asked_for',
    failure: 'a replaced text left the rest over nothing idle'
  },
  {
    name: 'hover-spot-text',
    file: 'src/native/language/actions.rs',
    before: '            text: surface::displayed(&move_state.borrow()),',
    after: '            text: ide_app::language::identity::DocumentStamp { file: u64::MAX, revision: 0 },',
    native: true,
    test: 'a_view_that_stands_still_keeps_the_moment_the_pointer_arrived',
    failure: 'a tick of a view that stood still started the rest again'
  },
  {
    name: 'hover-tick-text',
    file: 'src/native/language/rest_step.rs',
    before: '        text: displayed,',
    after: '        text: ide_app::language::identity::DocumentStamp { file: u64::MAX, revision: 0 },',
    native: true,
    test: 'a_view_that_stands_still_keeps_the_moment_the_pointer_arrived',
    failure: 'a tick of a view that stood still started the rest again'
  },
  {
    name: 'pointer-log-line-from-zero',
    file: 'src/native/pointer_log.rs',
    before: '    return (line + 1, hit.saturating_sub(line_start));',
    after: '    return (line, hit.saturating_sub(line_start));',
    native: true,
    test: 'a_press_a_drag_and_a_release_name_the_line_they_selected',
    failure: 'the press record named the line counted from 0, not as the gutter counts it'
  },
  {
    name: 'pointer-log-press-drawn-offset',
    file: 'src/native/pointer_log.rs',
    before: '        drawn_offset = point.window.get_drawn_offset(),',
    after: '        drawn_offset = -point.window.get_scroll_y(),',
    occurrence: 0,
    native: true,
    test: 'the_logged_line_is_the_line_the_logged_offset_and_point_name',
    failure: 'the press record carried the real offset where the drawn offset belongs'
  },
  {
    name: 'pointer-maps-through-real-offset',
    file: 'ui/app.slint',
    before: '        return (pointer-y - root.hold-shift) / 1px;',
    after: '        return pointer-y / 1px;',
    native: true,
    test: 'the_logged_line_is_the_line_the_logged_offset_and_point_name',
    failure: 'a press on a held view named the line of the real offset, not the line drawn under the pointer'
  },
  {
    name: 'pointer-maps-through-moment-offset',
    file: 'src/native/input.rs',
    before: '    return y - window.get_drawn_offset() + shown;',
    after: '    return y;',
    native: true,
    test: 'a_press_names_the_row_of_the_frame_that_was_shown',
    failure: 'a press named the row of the offset of the moment it was handled, not the row of the frame the person saw'
  },
  {
    name: 'pointer-shown-offset-unset',
    file: 'src/native/gpu_tile.rs',
    before: '                shown.set(Some(active.get_drawn_offset()));',
    after: '                shown.set(None);',
    native: true,
    test: 'a_press_names_the_row_of_the_frame_that_was_shown',
    failure: 'the frame did not record the offset it was drawn at'
  },
  {
    name: 'pointer-log-drag-start-never',
    file: 'src/native/input.rs',
    before: '        let first = !pressed.dragged;',
    after: '        let first = false;',
    native: true,
    test: 'a_press_a_drag_and_a_release_name_the_line_they_selected',
    failure: 'no move was written as the drag start'
  },
  {
    name: 'pointer-log-release-silent',
    file: 'src/native/pointer_log.rs',
    before: '        "source pointer release"',
    after: '        "source pointer released"',
    native: true,
    test: 'a_press_a_drag_and_a_release_name_the_line_they_selected',
    failure: 'the release wrote no record of the line it went up on'
  },
];
/**
 An optional comma-separated list reruns only the named guards, for example after adding one.
 */
const only = process.env
  .usage_only ? new Set(process.env
    .usage_only
    .split(',')) : undefined;
/**
 The selected value.
 */
const selected = only ? cases.filter(function filterItem(item) {
  return only.has(item.name); 
}) : cases;
if (only && (selected.length !== only.size)) throw new Error(`Unknown guard name in: ${
   process.env
     .usage_only}`);
/**
 The results value.
 */
const results: RunResult[] = [];
/**
 The baselined value.
 */
const baselined = new Set<string>();

/**
 Runs one guard test in the disposable copy, records the result, and stops the script when it is not the expected one.



 @throws when the guard names no test kind or the run is not the expected result
 
 @param item - guard whose test runs
 
 @param phase - baseline (unmodified), removed (guard removed, must fail), or restored (must pass again)
 */
async function run({
  item,
  phase
}: {
  readonly item: Guard;
  readonly phase: string;
}): Promise< void > {
  if ((!item.native) && (!item.lib)
    && (item.integration === undefined)) throw new Error(`Guard ${item.name} names no native, library, or integration test`);
/**
   A case names a native test, a unit test of the library (`lib`), or an integration test file.
   */
  let command = [
    'cargo',
    'test',
    '--offline',
    '--no-default-features',
    '--test',
    item.integration ?? '',
    item.test,
    '--',
    '--nocapture'
  ];
  if (item.native) command = [
    'cargo',
    'nextest',
    'run',
    '--offline',
    '--bin',
    'monochromatic-ide',
    '--filter-expr',
    `test(${  item.test
       })`
  ];
  if (item.lib) command = [
    'cargo',
    'test',
    '--offline',
    '--no-default-features',
    '--lib',
    item.test,
    '--',
    '--nocapture'
  ];
  /**
   The result value.
   */
  const result = (await spawnProcess(
    'podman',
    [
      'run',
      '--rm',
      '--network=none',
      ...containerLimits.limitArguments,
      '--security-opt',
      'label=disable',
      '--volume',
      `${source  }:/work`,
      '--volume',
      `${cache  }:/work/target`,
      '--volume',
      `${cargoHome  }:/cargo`,
      '--workdir',
      '/work',
      ...containerLimits.environmentArguments,
      '--env',
      'SLINT_EMIT_DEBUG_INFO=1',
      ...gpuArguments,
      '--env',
      'HELIX_RUNTIME=/work/target/debug/runtime',
      'localhost/monochromatic/ide',
      ...command,
    ],
    {
      encoding: 'utf8',
      maxBuffer: 16 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  ));
  /**
   The output value.
   */
  const output = (result.stdout ?? '') + (result.stderr ?? '');
  (await writeFile(
    join(
      artifact,
      `${item.name  }-${
         phase
         }.log`
    ),
    output
  ));
  if (result.error) throw result.error;
  /**
   The failed as expected value.
   */
  const failedAsExpected = (result.status !== 0)
    && output.includes(item.test)
    && [item.failure].flat()
      .some(function someExpected(expected) { return output.includes(expected); });
  /**
   The passed as expected value.
   */
  const passedAsExpected = (result.status === 0) && output.includes(item.test)
    && ranOneTest(output);
  /**
   The accepted value.
   */
  const accepted = phase === 'removed' ? failedAsExpected : passedAsExpected;
  results.push({
    name: item.name,
    phase,
    test: item.test,
    status: result.status,
    accepted
  });
  (await writeFile(
    join(
      artifact,
      'results.json'
    ),
    JSON.stringify(
      results,
      null,
      2
    )
  ));
  if (!accepted) throw new Error(`Unexpected ${  phase  } result for ${  item.name  }; inspect ${  artifact}`);
  console.log(
    JSON.stringify(results.at(-1)),
  );
}
for (const item of selected) {
  // A restored run of an earlier case is already this test's unmodified baseline.
  if (!baselined.has(item.test)) {
    (await run({
      item,
      phase: 'baseline'
    }));
    baselined.add(item.test);
  }
/**
   A guard whose rule is enforced at two places names the second place in `also`, and both are removed together.
   */
  const edits = await Promise.all([
    item,
    ...(item.also ?? [])
  ].map(async function mapEdit(edit) { return ({
    path: join(
      source,
      edit.file
    ),
    original: (await readFile(
      join(
        source,
        edit.file
      ),
      'utf8'
    )),
    edit
  }); }));
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose]() {
        for (const {
          path,
          original
        } of edits) (await writeFile(
          path,
          original
        )); 
      }
    };

    for (const {
      path,
      edit
    } of edits) {
      /**
       The current value.
       */
      const current = (await readFile(
        path,
        'utf8'
      ));
      /**
       The changed value.
       */
      const changed = replaceOne({
        text: current,
        before: edit.before,
        after: edit.after,
        occurrence: edit.occurrence
      });
      if (changed === current) throw new Error(`Mutation did not change ${  edit.file}`);
      (await writeFile(
        path,
        changed
      ));
    }
    (await run({
      item,
      phase: 'removed'
    }));
  
  }
  (await run({
    item,
    phase: 'restored'
  }));
}
console.log(`Source guard controls passed: ${  artifact  } (${  selected.length  } of ${  cases.length  } guards)`);
/* oxlint-enable eslint/no-await-in-loop */
