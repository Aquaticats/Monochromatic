/**
 This ambient declaration is unused: no client entry imports a `.css` file;
 h-css generates styles at runtime and passes strings to `injectCSS`.
 */
declare module '*.css' {
  const css: string;
  export default css;
}
