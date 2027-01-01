import {
  clientConfig,
  type ClientFlavorConfig,
} from '@monochromatic-dev/config-rolldown/.client.ts';

/**
 Client bundle for the player page: wires the page controls to the pinned
 asciinema-player script and validates the cast before handing it over.
 */
const config: ClientFlavorConfig = clientConfig({ input: ['./src/client/main.ts',], },);

export default config;
