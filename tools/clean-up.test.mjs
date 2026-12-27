// Run: node tools/clean-up.test.mjs
// Everything happens in a throwaway repository with a stand-in for gh. No network, no real worktree.
import { execFileSync, spawnSync } from 'node:child_process'
import { chmodSync, existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const dir = realpathSync(mkdtempSync(join(tmpdir(), 'clean-up-'))), repo = join(dir, 'repo'), bin = join(dir, 'bin')
const at = name => join(dir, 'trees', name)
const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith('GIT_')))
Object.assign(env, { HOME: dir, XDG_CONFIG_HOME: dir, GIT_CONFIG_NOSYSTEM: '1', PATH: `${bin}:${process.env.PATH}` })
for (const who of ['AUTHOR', 'COMMITTER']) Object.assign(env, { [`GIT_${who}_NAME`]: 't', [`GIT_${who}_EMAIL`]: 't@example.com' })
const git = (cwd, ...a) => execFileSync('git', a, { cwd, env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim()
const tip = branch => git(repo, 'rev-parse', `refs/heads/${branch}`)
const has = branch => git(repo, 'branch', '--list', branch) !== ''
let bad = 0, ran = 0
const check = (name, ok, got) => { ran++; if (!ok) { bad++; console.error(`FAIL ${name}: ${got}`) } }

// The stand-in answers the one question clean-up may ask, and fails on anything else.
const answers = join(dir, 'answers.json'), pulls = []
const gh = body => { writeFileSync(join(bin, 'gh'), `#!/bin/sh\n${body}\n`); chmodSync(join(bin, 'gh'), 0o755) }
const working = `case "$*" in "pr list --repo breferrari/inkslate --state all "*) cat "${answers}";; *) echo "unexpected: $*" >&2; exit 1;; esac`
const pull = (branch, state = 'MERGED', headRefOid = tip(branch)) => pulls.push({ number: pulls.length + 1, state, headRefName: branch, headRefOid })
const cleanUp = (args = [], extra = {}) => {
  writeFileSync(answers, JSON.stringify(pulls))
  const r = spawnSync(process.execPath, [join(import.meta.dirname, 'clean-up'), ...args], { cwd: at('here'), env: { ...env, ...extra }, encoding: 'utf8' })
  return { status: r.status, said: r.stdout + r.stderr }
}
const commit = (cwd, text) => { writeFileSync(join(cwd, 'a.txt'), text); git(cwd, 'commit', '-qam', text) }
const task = branch => { git(repo, 'worktree', 'add', '-q', '-b', branch, at(branch), 'main'); commit(at(branch), `work on ${branch}`); return at(branch) }
const merged = branch => { const d = task(branch); pull(branch); return d }

mkdirSync(repo); mkdirSync(bin); gh(working)
git(repo, 'init', '-q', '-b', 'main')
writeFileSync(join(repo, '.gitignore'), '/target/\n/apps/dock/target/\n/apps/dock/build/\n/apps/dock/.cargo/local.toml\n/data/\n/plugins/inkslate/config.json\n/.specify/feature.json\n/.specify/notes\n'); writeFileSync(join(repo, 'a.txt'), 'one')
git(repo, 'add', '-A'); git(repo, 'commit', '-qm', 'one')

const refused = {} // branch: what clean-up has to say about it
// Never touched, even with a merged pull request.
git(repo, 'switch', '-qc', 'in-main'); pull('in-main'); refused['in-main'] = /main worktree/
pull('main'); refused.main = /never removed/
merged('here'); refused.here = /runs from/
merged('locked'); git(repo, 'worktree', 'lock', '--reason', 'an agent', at('locked')); refused.locked = /locked/
// Not finished.
task('no-pull'); refused['no-pull'] = /no merged pull request/
task('open'); pull('open', 'OPEN'); refused.open = /no merged pull request/
task('closed'); pull('closed', 'CLOSED'); refused.closed = /no merged pull request/
merged('reused'); pull('reused', 'OPEN'); refused.reused = /#\d+ is still open/
// Merged, but something is there that may exist nowhere else.
commit(merged('more-work'), 'later thought'); refused['more-work'] = /later thought/
task('behind'); pull('behind', 'MERGED', 'f'.repeat(40)); refused.behind = /not the last commit of #\d+/
writeFileSync(join(merged('changed'), 'a.txt'), 'edited'); refused.changed = /a\.txt/
writeFileSync(join(merged('untracked'), 'note é.txt'), 'x'); refused.untracked = /note é\.txt/
mkdirSync(join(merged('secret'), 'plugins', 'inkslate'), { recursive: true }); writeFileSync(join(at('secret'), 'plugins', 'inkslate', 'config.json'), 'x'); refused.secret = /config\.json/
mkdirSync(join(merged('ignored-folder'), 'data')); writeFileSync(join(at('ignored-folder'), 'data', 'x'), 'x'); refused['ignored-folder'] = /data\//
mkdirSync(join(merged('local-settings'), 'apps', 'dock', '.cargo'), { recursive: true }); writeFileSync(join(at('local-settings'), 'apps', 'dock', '.cargo', 'local.toml'), 'x'); refused['local-settings'] = /local\.toml/
mkdirSync(join(merged('spec-notes'), '.specify')); for (const f of ['feature.json', 'notes']) writeFileSync(join(at('spec-notes'), '.specify', f), 'x'); refused['spec-notes'] = /still has \.specify\/notes \(ignored\)$/
git(merged('hidden'), 'update-index', '--skip-worktree', 'a.txt'); writeFileSync(join(at('hidden'), 'a.txt'), 'edited'); refused.hidden = /a\.txt/
rmSync(merged('gone'), { recursive: true }); refused.gone = /folder is missing/
git(repo, 'worktree', 'add', '-q', '--detach', at('detached'), 'main')
git(repo, 'config', 'status.showUntrackedFiles', 'no') // a person's own setting must not hide a file
// Finished: what a build made is no reason to stay, and a branch may have lost its worktree already.
merged('done'); for (const d of ['target', 'apps/dock/target', 'apps/dock/build']) { mkdirSync(join(at('done'), d), { recursive: true }); writeFileSync(join(at('done'), d, 'x'), 'x') }
mkdirSync(join(at('done'), '.specify')); writeFileSync(join(at('done'), '.specify', 'feature.json'), '{}')
// The last commit came from another clone, and this one never fetched it: only GitHub has it.
const far = join(dir, 'far'); task('copy'); git(dir, 'clone', '-q', '-b', 'copy', repo, far); commit(far, 'from another clone')
git(far, 'update-ref', `refs/pull/${pulls.length + 1}/head`, 'HEAD'); pull('copy', 'MERGED', git(far, 'rev-parse', 'HEAD')); git(repo, 'remote', 'add', 'origin', far)
merged('raced'); merged('done-no-tree'); git(repo, 'worktree', 'remove', at('done-no-tree'))

const state = () => git(repo, 'for-each-ref') + git(repo, 'worktree', 'list', '--porcelain')
const before = state(), same = name => check(name, state() === before && existsSync(at('done')), 'something was removed')

for (const [name, body] of [['failing', 'echo "no network" >&2; exit 1'], ['talking nonsense', 'echo hello'], ['answering with something else', 'echo {}']]) {
  gh(body); const r = cleanUp()
  check(`gh ${name} is said`, r.status === 1 && /Nothing was removed/.test(r.said), `exit ${r.status}, said ${r.said}`)
  same(`gh ${name} removes nothing`)
}
gh(working)
const typo = cleanUp(['--dryrun'])
check('an unknown flag is refused', typo.status === 2, `exit ${typo.status}`); same('an unknown flag removes nothing')

const shown = cleanUp(['--dry-run'])
check('--dry-run says what it would remove', shown.status === 0 && /would remove +done:/.test(shown.said) && /would remove +done-no-tree:/.test(shown.said), shown.said)
same('--dry-run removes nothing')

// A hook leaves GIT_DIR behind, which would point every question at one worktree.
// Another run removes `raced` just before this one does.
const realGit = execFileSync('sh', ['-c', 'command -v git'], { env, encoding: 'utf8' }).trim()
writeFileSync(join(bin, 'git'), `#!/bin/sh\ncase "$*" in *"worktree remove ${at('raced')}") "${realGit}" "$@"; "${realGit}" branch -qD raced;; esac\nexec "${realGit}" "$@"\n`); chmodSync(join(bin, 'git'), 0o755)
const real = cleanUp([], { GIT_DIR: join(repo, '.git'), GIT_WORK_TREE: repo })
check('it ends well', real.status === 0, `exit ${real.status}, said ${real.said}`)
check('a merged task loses its worktree', !existsSync(at('done')), real.said)
check('what another run removed is no failure', !has('raced') && !existsSync(at('raced')) && !/git failed/.test(real.said), real.said)
check('a local copy that is only behind goes', !has('copy') && !existsSync(at('copy')), real.said)
check('and its branch', !has('done'), real.said)
check('a merged branch without a worktree goes too', !has('done-no-tree'), real.said)
for (const [branch, why] of Object.entries(refused)) {
  check(`${branch} stays`, has(branch), 'it was removed')
  const line = real.said.split('\n').find(l => l.includes(` ${branch}: `)) ?? 'nothing'
  check(`${branch} says why`, why.test(line), line)
}
for (const b of Object.keys(refused)) if (!['in-main', 'main', 'gone'].includes(b)) check(`the worktree of ${b} stays`, existsSync(join(at(b), 'a.txt')), 'it was removed')
check('a worktree without a branch stays', existsSync(at('detached')) && /detached.*no branch/.test(real.said), real.said)

rmSync(dir, { recursive: true })
if (bad) process.exit(1); console.log(`clean-up: ${ran} checks passed`)
