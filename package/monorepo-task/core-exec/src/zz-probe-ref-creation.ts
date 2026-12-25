// Throwaway probe, never landed: may a job's own token create a ref at a commit whose workflow files differ from the
// default branch's?
const repository = process.env.GITHUB_REPOSITORY;
const headers = { authorization: `Bearer ${process.env.GH_TOKEN}`, accept: 'application/vnd.github+json' };
const api = (path: string, init?: RequestInit) => fetch(`https://api.github.com/repos/${repository}/${path}`, { ...init, headers },);
const main = await (await api('git/ref/heads/main',)).json() as { object: { sha: string } };
const commits: readonly (readonly [string, string])[] = [
  ['this-branch-head', process.env.GITHUB_SHA ?? ''],
  ['main-head', main.object.sha],
  ['main-commit-after-the-last-workflow-change', process.env.SAME_WORKFLOWS ?? ''],
  ['main-commit-before-later-workflow-changes', process.env.OLDER_WORKFLOWS ?? ''],
];
for (const [name, sha] of commits) {
  for (const space of ['heads', 'tags']) {
    const short = `release-proof/probe-${process.env.GITHUB_RUN_ID}-${process.env.GITHUB_JOB}-${name}`;
    const made = await api('git/refs', { method: 'POST', body: JSON.stringify({ ref: `refs/${space}/${short}`, sha }) },);
    const said = await made.json() as { message?: string };
    console.log(`CREATE ${space} at ${name} ${sha.slice(0, 11)}: ${made.status} ${said.message ?? ''}`,);
    if (made.status === 201) {
      const gone = await api(`git/refs/${space}/${short}`, { method: 'DELETE' },);
      console.log(`DELETE ${space} ${name}: ${gone.status}`,);
    }
  }
}
