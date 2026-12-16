/**
 Shadow DOM styles for the `\<toggle-switch\>` component.
 */
import { css, } from '../css.ts';

/**
 Shadow DOM styles for `\<toggle-switch\>` -- switch track, thumb, minimum touch
 target, and reduced-motion override.
 */
export const TOGGLE_SWITCH_STYLES: string = css(`
  :host {
    display: inline-flex;
    align-items: center;
    cursor: pointer;
    inline-size: 3rem;
    block-size: 2rem;
    @apply --min-touch-target;
  }
  :host(:focus-visible) {
    outline-width: 0.125rem;
    outline-style: solid;
    outline-color: var(--fg);
    outline-offset: 0.125rem;
  }
  .track {
    inline-size: 100%;
    block-size: 2rem;
    border-width: calc(1 / 16 * 1rem);
    border-style: solid;
    border-color: var(--fg);
    @apply --border-radius-full;
    background-color: var(--bg);
    position: relative;
    overflow: hidden;
  }
  .thumb {
    position: absolute;
    inset-block-start: 50%;
    transform: translateY(-50%);
    inline-size: 2rem;
    block-size: 2rem;
    @apply --border-radius-full;
    border-width: calc(1 / 16 * 1rem);
    border-style: solid;
    border-color: var(--fg);
    background-color: var(--bg-stronger);
    @apply --flex-center;
    font-size: 1rem;
    transition: inset-inline-start 0.15s, inset-inline-end 0.15s;
  }
  .thumb.on {
    inset-inline-end: calc(-1 / 16 * 1rem);
    inset-inline-start: auto;
  }
  .thumb.off {
    inset-inline-start: calc(-1 / 16 * 1rem);
    inset-inline-end: auto;
  }
  @media (prefers-reduced-motion: reduce) {
    .thumb { transition-duration: 0s; }
  }
`,);
