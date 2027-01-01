/**
 The machine list of the stand-in UTM, `utm.json` in a test's state folder, and
 the one way every stand-in program changes it. Real UTM is one program that
 holds its list itself; the stand-ins are a process for each call, and the
 product runs several at once.

 @module
 */

/**
 Longest a stand-in waits for another one's change, in milliseconds. A change
 takes a few; a lock that stands longer was left by a stand-in a test killed,
 and the waiting one then fails with the lock's path instead of waiting on.
 */
const CHANGE_WAIT_MS = 20_000;

/**
 Text a stand-in program begins with, after its `fs` and `path` lines: it gives
 the program `changeTheMachineList(change)`.

 The folder made beside the list lets one stand-in at a time read, change and
 write it, so no change is lost to another one's older picture. The new text is
 put in place by a rename, so a stand-in that only reads never meets a half
 written list. `change` answers whether there is something to write.
 `pauseBeforeWriteMs` in the list makes every change slow, for the test that
 shows this.
 */
export const CHANGE_THE_MACHINE_LIST: string = `
function changeTheMachineList(change) {
  const file = path.join(process.env.MVM_FAKE_SSH_STATE, 'utm.json')
  const lock = file + '.change'
  const wait = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)
  const deadline = Date.now() + ${String(CHANGE_WAIT_MS,)}
  for (;;) {
    try { fs.mkdirSync(lock); break } catch (error) {
      if (error.code !== 'EEXIST') throw error
      if (Date.now() > deadline) throw new Error('another stand-in still changes the machine list: ' + lock)
      wait(5)
    }
  }
  try {
    const world = JSON.parse(fs.readFileSync(file, 'utf8'))
    world.rows ??= []
    if (!change(world)) return false
    if (world.pauseBeforeWriteMs) wait(world.pauseBeforeWriteMs)
    const next = file + '.' + process.pid
    fs.writeFileSync(next, JSON.stringify(world))
    fs.renameSync(next, file)
    return true
  } finally { fs.rmdirSync(lock) }
}
`;
