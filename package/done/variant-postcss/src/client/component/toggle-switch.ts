import { hDom as h, } from '@monochromatic-dev/hyperscript-core/ts';
import { TOGGLE_SWITCH_STYLES, } from './toggle-switch-styles.ts';
/**
 `\<toggle-switch\>`: boolean toggle with animated thumb.
 Reflects state via the `on` attribute and dispatches a `change` event on toggle.
 */
class ToggleSwitch extends HTMLElement {
  /**
   Attributes to observe for re-rendering.
   */
  static observedAttributes = ['on',];

  /**
   Shadow root for encapsulated rendering.
   */
  readonly #shadow: ShadowRoot;

  /**
   Click handler pre-bound to this instance for stable add/removeEventListener references.
   */
  readonly #boundHandleClick = this.#handleClick
    .bind(this,);

  /**
   Keyboard handler pre-bound to this instance for stable add/removeEventListener references.
   */
  readonly #boundHandleKeyDown = this.#handleKeyDown
    .bind(this,);

  /**
   Initializes the shadow root.
   */
  constructor() {
    super();
    this.#shadow = this.attachShadow({ mode: 'open', },);
  }

  /**
   Whether the toggle is currently in the "on" state.
   
   @returns True when the `on` attribute is present
   */
  get on(): boolean {
    return this.hasAttribute('on',);
  }

  /**
   Sets or removes the `on` attribute to reflect toggle state.
   
   @param value - New toggle state
   */
  set on(value: boolean,) {
    if (value) {
      this.setAttribute(
        'on',
        '',
      );
    }
    else {
      this.removeAttribute('on',);
    }
  }

  /**
   Renders initial content and attaches the click and keyboard handlers.
   */
  connectedCallback(): void {
    this.#render();
    this.addEventListener(
      'click',
      this.#boundHandleClick,
    );
    this.addEventListener(
      'keydown',
      this.#boundHandleKeyDown,
    );
  }

  /**
   Removes the click and keyboard handlers on disconnect.
   */
  disconnectedCallback(): void {
    this.removeEventListener(
      'click',
      this.#boundHandleClick,
    );
    this.removeEventListener(
      'keydown',
      this.#boundHandleKeyDown,
    );
  }

  /**
   Re-renders when observed attributes change.
   */
  attributeChangedCallback(): void {
    this.#render();
  }

  /**
   Toggles state and dispatches a change event.
   
   Registered directly as the click handler on the host element, so `this`
   resolves to this component (the listener's `currentTarget`) without binding.
   */
  #handleClick(): void {
    this.on = !this.on;
    this.dispatchEvent(
      new CustomEvent(
        'change',
        {
          detail: { on: this.on, },
          bubbles: true,
        },
      ),
    );
  }

  /**
   Toggles the switch from the keyboard, cancelling the key's page-scroll default.
   
   @param event - Keyboard event delivered to the host
   */
  #handleKeyDown(event: KeyboardEvent,): void {
    if ((event.key !== 'Enter') && (event.key !== ' '))
      return;
    event.preventDefault();
    this.#handleClick();
  }

  /**
   Renders the track and thumb into the shadow root.
   */
  #render(): void {
    /**
     Current toggle state, used to pick the thumb position class and glyph.
     */
    const isOn = this.on;
    this.setAttribute(
      'role',
      'switch',
    );
    this.setAttribute(
      'tabindex',
      '0',
    );
    this.setAttribute(
      'aria-checked',
      String(isOn,),
    );
    this.#shadow
      .replaceChildren(
      h({
        tag: 'style',
        text: TOGGLE_SWITCH_STYLES,
      },),
      h({
        tag: 'div',
        class: 'track',
        children: [
          h({
            tag: 'span',
            class: `thumb ${isOn ? 'on' : 'off'}`,
            text: isOn ? '\u2713' : '\u2717',
          },),
        ],
      },),
      );
  }
}

customElements.define(
  'toggle-switch',
  ToggleSwitch,
);
