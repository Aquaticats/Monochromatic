/**
 Settings page handler.
 
 Delegates to the shared `renderPage()` shell with a placeholder data payload.
 Client entry: `dist/client/settings.js` (src/client/settings.ts)
 */
import { renderPage, } from './layout.ts';

/**
 Renders the settings page with placeholder configuration options via
 {@link renderPage}.
 
 @param basePath - Normalized browser-visible mount prefix for this request
 
 @returns HTML response for the settings page
 
 @example
 ```ts
 const response = settingsPage('');
 ```
 */
export function settingsPage(basePath: string,): Response {
  return renderPage({
    title: 'Settings - Done',
    heading: 'Settings',
    basePath,
    entryScriptPath: 'dist/client/settings.js',
    pageData: {
      message: 'Settings UI will be expanded in the next slice.',
    },
  },);
}
