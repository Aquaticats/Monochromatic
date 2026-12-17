/**
 Reads the machine capabilities a task's text names: network, podman, display, GPU,
 password, person and the user's own services.

 @module
 */

/**
 Machine capabilities one task may need.
 */
export type CapabilityName = 'network' | 'podman' | 'display' | 'gpu' | 'password' | 'person' | 'userServices';

/**
 Evidence terms each capability found in one task's text.
 */
export type Capabilities = Readonly<Record<CapabilityName, readonly string[]>>;

/**
 Terms that name each capability, one per line.
 
 Multi-word terms must appear as written; single words match at word boundaries.
 */
const CAPABILITY_TERMS: Readonly<Record<CapabilityName, readonly string[]>> = {
  network: [
    'https://',
    'http://',
    'git@',
    'ssh://',
    'git clone',
    'git fetch',
    'git push',
    'git pull',
    'git ls-remote',
    'pnpm install',
    'npm install',
    'npm publish',
    'pnpm publish',
    'cargo fetch',
    'cargo install',
    'cargo publish',
    'cargo search',
    'pip install',
    'curl',
    'wget',
    'npx',
    'chromapm',
    'rustup',
    'wrangler',
    'sdkmanager',
    'scp',
    'rsync',
    'apt-get',
    'pacman',
    'gh api',
    'gh run',
    'gh issue',
    'gh pr',
    'ssh ',
    'mvm ',
    'aws ',
    'fastly',
    'cloudflare',
  ],
  podman: ['podman',],
  display: [
    'run the gui',
    'run the music-player gui',
    'gdk_backend=wayland',
    'headful',
    'xvfb',
    'x11',
    'display server',
    'process.env.wayland_display',
    '$wayland_display',
    'wayland_display',
    'wl-copy',
    'wl-paste',
    'hypr',
    'plasma',
    'kwin',
    'sway',
    'niri',
    'agent-browser',
  ],
  gpu: [
    '/dev/dri',
    'gpu: true',
    '--gpu',
    'headless-gpu',
    'gpu dmabuf',
    'host gpu',
    'render on the gpu',
    'gpu container',
    'vulkan',
    'opengl',
    'cuda',
    'rocm',
    'glsl',
    'mesa',
    'nvidia',
    'dmabuf',
    'vaapi',
    'vdpau',
    'egl',
    'hardware acceleration',
  ],
  password: [
    'sudo',
    'doas',
    'pkexec',
    'passwd',
    'password',
    'polkit',
    'ask-password',
    'sops',
    'age-encrypted',
    'wrangler login',
    'auth login',
    '.env.local.json',
    'p12-password',
    'secret put',
    'secret delete',
    'secrets:edit',
    'secrets:migrate',
    '--host-only-token',
  ],
  person: [
    'interactive',
    'readline',
    'ask-user-question',
    'verify:terminal',
    'verify:host',
    'process.stdin',
    'reads the value on stdin',
    'read value on stdin',
    'by hand',
  ],
  userServices: [
    'systemctl',
    'systemd-run',
    'systemd --user',
    'dbus',
    'busctl',
    'gdbus',
    'journalctl',
    'notify-send',
    'libvirt',
    'virsh',
    'mvm ',
    'pipewire',
    'wireplumber',
    'flatpak',
    'dbus_session_bus',
    'org.freedesktop',
  ],
};

/**
 Characters that join a word for boundary matching.
 */
const WORD_CHARACTERS = 'abcdefghijklmnopqrstuvwxyz0123456789_-';

/**
 Whether one character is part of a word.

 @param character - one character or empty string

 @returns whether the character is a letter, digit, underscore or hyphen

 @example
 ```ts
 isWordCharacter({ character: 'a' }); // true
 ```
 */
function isWordCharacter({ character, }: { readonly character: string; },): boolean {
  return (character !== '') && WORD_CHARACTERS.includes(character,);
}

/**
 Whether one lower-case term appears as a word in one lower-case text.

 @param lowerText - lower-case task text
 
 @param term - lower-case term

 @returns whether a word boundary surrounds the term

 @example
 ```ts
 hasTerm({ lowerText: 'run podman now', term: 'podman' }); // true
 ```
 */
export function hasTerm({
  lowerText,
  term,
}: {
  readonly lowerText: string;
  readonly term: string
},): boolean {
  /**
   The lower term value.
   */
  const lowerTerm = term.toLowerCase();
  if ((lowerTerm.includes('/',) || lowerTerm.includes('.',)
    || lowerTerm.includes(' ',)
    || lowerTerm.includes('(',)
    || lowerTerm.includes('$',)))
    return lowerText.includes(lowerTerm,);
  for (let from = 0; ;) {
    /**
     The at value.
     */
    const at = lowerText.indexOf(
      lowerTerm,
      from,
    );
    if (at === (-1))
      return false;
    /**
     The before value.
     */
    const before = at === 0 ? '' : lowerText.charAt(at - 1,);
    /**
     The after index value.
     */
    const afterIndex = at + lowerTerm.length;
    /**
     The after value.
     */
    const after = lowerText.charAt(afterIndex,);
    /**
     The extension value.
     */
    const extension = (after === '.') && isWordCharacter({ character: lowerText.charAt(afterIndex + 1,), },);
    if ((!isWordCharacter({ character: before, },)) && (!isWordCharacter({ character: after, },))
      && (!extension))
      return true;
    from = at + lowerTerm.length;
  }
}

/**
 Finds the capability evidence in one task text.

 @param text - task fields and expanded body

 @returns matched evidence per capability

 @example
 ```ts
 capabilitiesIn({ text: 'podman run image' }).podman; // ['podman']
 ```
 */
export function capabilitiesIn({ text, }: { readonly text: string; },): Capabilities {
  /**
   The lower text value.
   */
  const lowerText = text.toLowerCase();
  /**
   The network value.
   */
  const network: string[] = [];
  for (const term of CAPABILITY_TERMS.network) {
    if (hasTerm({
      lowerText,
      term,
    },))
      network.push(term,);
  }
  /**
   The podman value.
   */
  const podman: string[] = [];
  for (const term of CAPABILITY_TERMS.podman) {
    if (hasTerm({
      lowerText,
      term,
    },))
      podman.push(term,);
  }
  /**
   The display value.
   */
  const display: string[] = [];
  for (const term of CAPABILITY_TERMS.display) {
    if (hasTerm({
      lowerText,
      term,
    },))
      display.push(term,);
  }
  /**
   The gpu value.
   */
  const gpu: string[] = [];
  for (const term of CAPABILITY_TERMS.gpu) {
    if (hasTerm({
      lowerText,
      term,
    },))
      gpu.push(term,);
  }
  /**
   The password value.
   */
  const password: string[] = [];
  for (const term of CAPABILITY_TERMS.password) {
    if (hasTerm({
      lowerText,
      term,
    },))
      password.push(term,);
  }
  /**
   The person value.
   */
  const person: string[] = [];
  for (const term of CAPABILITY_TERMS.person) {
    if (hasTerm({
      lowerText,
      term,
    },))
      person.push(term,);
  }
  /**
   The user services value.
   */
  const userServices: string[] = [];
  for (const term of CAPABILITY_TERMS.userServices) {
    if (hasTerm({
      lowerText,
      term,
    },))
      userServices.push(term,);
  }
  return {
    network,
    podman,
    display,
    gpu,
    password,
    person,
    userServices,
  };
}
