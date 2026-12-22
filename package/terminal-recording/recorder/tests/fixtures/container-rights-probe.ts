#!/usr/bin/env node

/**
 Fixture command that proves the scenario's requested capability, sysctl,
 package and kernel module are available inside the recording container.

 The staged file loses its extension, so it holds no TypeScript syntax.
 */
(() => {
  const { spawnSync, } = process.getBuiltinModule('node:child_process',);
  const { readFileSync, } = process.getBuiltinModule('node:fs',);
  const commands = [
    { command: 'ip', args: ['link', 'add', 'dev', 'wgprobe', 'type', 'wireguard',], },
    { command: 'ip', args: ['link', 'delete', 'dev', 'wgprobe',], },
    { command: 'wg', args: ['--version',], },
  ];
  for (const entry of commands) {
    const result = spawnSync(entry.command, entry.args, { encoding: 'utf8', },);
    if (result.status !== 0) {
      console.error(`${entry.command} failed: ${result.stderr}`,);
      process.exit(1,);
    }
  }
  if (readFileSync('/proc/sys/net/ipv4/conf/all/src_valid_mark', 'utf8',).trim() !== '1') {
    console.error('src_valid_mark is not 1',);
    process.exit(1,);
  }
  console.log('rights probe ok',);
})();
