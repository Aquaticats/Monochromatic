/**
 Browserslist queries used when a consuming project has no Browserslist configuration.

 Browserslist's own defaults include browsers and joined versions that rolldown cannot target
 (such as `and_qq` and `ios_saf` ranges), so an installed config would fail before building
 anything. These queries keep the same families the repository's own `.browserslistrc` asks for.

 @example
 ```ts
 const queries = DEFAULT_BROWSERSLIST_QUERIES;
 ```
 */
export const DEFAULT_BROWSERSLIST_QUERIES: readonly string[] = [
  'last 1 Chrome versions',
  'last 1 ChromeAndroid versions',
  'last 1 Android versions',
  'Firefox ESR',
  'last 1 FirefoxAndroid versions',
  'last 1 node major versions',
  'not dead',
];
