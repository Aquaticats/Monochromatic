/** Ambient type shim for `.cs` files imported with `{ type: 'text' }` attribute. */
declare module '*.cs' {
  const source: string;
  export default source;
}
