import {
  clientConfig,
  type ClientFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.client.ts';

/**
 Client-side browser bundle config for the doodle widget.
 Bundles the drawing canvas, background management, and event handling
 modules into `dist/client/main.js` for HTML embedding, and the PDF exporter
 into `dist/pdf-client/pdf-export-bundle-entry.js` so the built page carries
 it as inert text until the first PDF export.
 Minified via the shared client flavor since the output is inlined into a
 self-contained HTML file.
 */
/**
 Config of the page's main client bundle.
 */
const mainConfig: ClientFlavorConfig = clientConfig({ input: ['./src/client/main.ts',], },);
/**
 Config of the separately bundled PDF exporter.
 */
const pdfExporterConfig: ClientFlavorConfig = clientConfig({
  input: ['./src/client/pdf-export-bundle-entry.ts',],
  outputDir: 'dist/pdf-client',
},);
/**
 Both client bundles this package builds.
 */
const config: ClientFlavorConfig[] = [
  mainConfig,
  pdfExporterConfig,
];
export default config;
