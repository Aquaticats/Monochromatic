/**
 Tests for reading an open menu popup's first frame from the app's Wayland debug lines.
 */
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { popupFrameDrawn, } from './menu-popup-frame.ts';

/**
 Lines in libwayland's message layout, made up for this reader's parsing boundary.
 */
const POPUP_LINES: readonly string[] = [
  '[1.000]  -> xdg_wm_base@14.create_positioner(new id xdg_positioner@53)',
  '[1.001]  -> wl_compositor@3.create_surface(new id wl_surface@52)',
  '[1.002]  -> xdg_wm_base@14.get_xdg_surface(new id xdg_surface@55, wl_surface@52)',
  '[1.003]  -> xdg_surface@55.get_popup(new id xdg_popup@54, xdg_surface@31, xdg_positioner@53)',
  '[1.004]  -> wl_surface@52.commit()',
  '[1.005]  -> wl_surface@52.attach(wl_buffer@58, 0, 0)',
  '[1.006]  -> wl_surface@52.commit()',
];

/**
 Lines where only the main window commits after the popup is created, made up for this reader's parsing boundary.
 */
const WINDOW_ONLY_LINES: readonly string[] = [
  '[1.000]  -> wl_compositor@3.create_surface(new id wl_surface@52)',
  '[1.002]  -> xdg_wm_base@14.get_xdg_surface(new id xdg_surface@55, wl_surface@52)',
  '[1.003]  -> xdg_surface@55.get_popup(new id xdg_popup@54, xdg_surface@31, xdg_positioner@53)',
  '[1.005]  -> wl_surface@29.attach(wl_buffer@46, 0, 0)',
  '[1.006]  -> wl_surface@29.commit()',
];

await describe({
  name: popupFrameDrawn.name,
  children: [
    it({
      name: 'returns true after the popup surface attaches a buffer and commits it',
      fn: async ({ expect, }) => {
        expect(popupFrameDrawn({
          lines: POPUP_LINES,
          afterLine: 0,
        },),).toBe(true,);
      },
    },),
    it({
      name: 'returns false when only the main window attaches and commits a buffer',
      fn: async ({ expect, }) => {
        expect(popupFrameDrawn({
          lines: WINDOW_ONLY_LINES,
          afterLine: 0,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'ignores messages before the line where the new menu starts',
      fn: async ({ expect, }) => {
        expect(popupFrameDrawn({
          lines: POPUP_LINES,
          afterLine: POPUP_LINES.length,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reads the other libwayland object marker, #',
      fn: async ({ expect, }) => {
        expect(popupFrameDrawn({
          lines: POPUP_LINES.map(function withHash(line,): string {
            return line.replaceAll('@', '#',);
          },),
          afterLine: 0,
        },),).toBe(true,);
      },
    },),
  ],
},);
