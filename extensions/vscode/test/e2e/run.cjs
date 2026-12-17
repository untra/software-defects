const { runTests } = require('@vscode/test-electron');
const { downloadVSCode } = require('../download.cjs');
const { execFileSync, spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const VSCODE_VERSION = '1.142.0';
const DEFAULT_JOBS = 2;
const EXTENSION = path.resolve(__dirname, '../..');
const ROOT = path.resolve(EXTENSION, '../..');
const SHARDS = JSON.parse(execFileSync('python3', [path.join(ROOT, 'tooling/state-lens/scripts/corpus_inventory.py')], { encoding: 'utf8' }));
const BASELINE = path.join(ROOT, 'tooling/state-lens/smoke.json');
const MERGER = path.join(ROOT, 'tooling/state-lens/scripts/smoke_report.py');
const { version } = require(path.join(EXTENSION, 'package.json'));

function parseArgs(argv) {
  let selected;
  let report = path.join(ROOT, 'build/smoke');
  let strict = false;
  let health = false;
  let file;
  let language;
  let workspaceRoot;

  const args = [...argv];
  while (args.length) {
    const arg = args.shift();
    if (arg === '--shard') selected = args.shift();
    else if (arg === '--report') report = path.resolve(args.shift());
    else if (arg === '--strict-gaps') strict = true;
    else if (arg === '--health-only') health = true;
    else if (arg === '--file') file = path.relative(ROOT, path.resolve(args.shift())).split(path.sep).join('/');
    else if (arg === '--language') language = args.shift();
    else if (arg === '--workspace') workspaceRoot = path.resolve(args.shift());
    else throw new Error(`Unknown argument: ${arg}`);
  }

  if (selected && !SHARDS.some(shard => selected === shard || selected.startsWith(shard + '/'))) {
    throw new Error(`Invalid shard: ${selected}`);
  }
  if (language && !Object.hasOwn(require('../../languages.json'), language)) {
    throw new Error(`Invalid language: ${language}`);
  }
  if (!language) throw new Error('--language is required');

  const shards = (selected ? [selected] : SHARDS).filter(shard => !file || file.startsWith(shard + '/'));
  if (!shards.length) throw new Error('No matching corpus shards');

  const jobs = Number(process.env.STATE_LENS_E2E_JOBS || Math.min(DEFAULT_JOBS, os.cpus().length));
  if (!Number.isInteger(jobs) || jobs < 1) throw new Error('STATE_LENS_E2E_JOBS must be positive');

  const vsix = path.join(ROOT, 'build/vsix', `state-lens-${language}-${version}-${process.platform}-${process.arch}.vsix`);
  return { selected, report, strict, health, file, language, workspaceRoot, shards, jobs, vsix };
}

function writeWorkspaceFile(directory, shard, language, workspaceRoot) {
  const workspace = path.join(directory, 'corpus.code-workspace');
  const payload = {
    folders: [{ path: workspaceRoot || path.join(ROOT, shard) }],
    settings: {
      [`stateLens.${language}.diagnostics`]: true,
      [`stateLens.${language}.noiseLevel`]: 'all',
      'typescript.validate.enable': false,
      'workbench.editor.enablePreview': false,
      'files.hotExit': 'off',
      'window.restoreWindows': 'none'
    }
  };
  fs.writeFileSync(workspace, JSON.stringify(payload, null, 2));
  return workspace;
}

function buildLaunchArgs(workspace, directory) {
  return [
    workspace,
    '--disable-extensions',
    '--disable-extension', 'vscode.typescript-language-features',
    '--disable-extension', 'github.copilot-chat',
    '--disable-workspace-trust',
    '--skip-welcome',
    '--skip-release-notes',
    '--user-data-dir', path.join(directory, 'user'),
    '--extensions-dir', path.join(directory, 'extensions')
  ];
}

function markShardCrash(shardReport, error, strict) {
  if (!fs.existsSync(shardReport)) return;
  const payload = JSON.parse(fs.readFileSync(shardReport, 'utf8'));
  const hasFailure = payload.rows.some(row => row.status === 'fail');
  const hasStrictGap = strict && payload.rows.some(row => row.status === 'gap');
  if (hasFailure || hasStrictGap) return;
  for (const row of payload.rows) {
    row.status = 'fail';
    row.problems.push({ category: 'crash', message: String(error.message || error) });
  }
  fs.writeFileSync(shardReport, JSON.stringify(payload));
}

function copyShardArtifacts(directory, shard, report) {
  const shardDir = path.join(report, 'editor-shards', shard);
  const shardReport = path.join(directory, 'smoke-report.json');
  let reportPath = null;
  if (fs.existsSync(shardReport)) {
    reportPath = path.join(shardDir, 'smoke-report.json');
    fs.mkdirSync(shardDir, { recursive: true });
    fs.copyFileSync(shardReport, reportPath);
  }
  const logs = path.join(directory, 'user/logs');
  if (fs.existsSync(logs)) fs.cpSync(logs, path.join(shardDir, 'logs'), { recursive: true });
  const lensLog = path.join(directory, 'state-lens.log');
  if (fs.existsSync(lensLog)) fs.copyFileSync(lensLog, path.join(shardDir, 'state-lens.log'));
  return reportPath;
}

async function runShard({ shard, scratch, executable, options }) {
  const directory = path.join(scratch, shard.replace('/', '-'));
  fs.mkdirSync(directory, { recursive: true });
  const shardReport = path.join(directory, 'smoke-report.json');
  let failed = false;

  try {
    execFileSync('unzip', ['-q', options.vsix, 'extension/*', '-d', directory]);
    const workspace = writeWorkspaceFile(directory, shard, options.language, options.workspaceRoot);
    await runTests({
      vscodeExecutablePath: executable,
      extensionDevelopmentPath: path.join(directory, 'extension'),
      extensionTestsPath: path.join(__dirname, 'suite.cjs'),
      extensionTestsEnv: {
        STATE_LENS_ROOT: ROOT,
        STATE_LENS_BASELINE: BASELINE,
        STATE_LENS_HEALTH_ONLY: options.health ? '1' : '0',
        STATE_LENS_FILE: options.file || '',
        STATE_LENS_LANGUAGE: options.language || '',
        STATE_LENS_SHARD: shard,
        STATE_LENS_REPORT: shardReport,
        STATE_LENS_STRICT_GAPS: options.strict ? '1' : '0'
      },
      launchArgs: buildLaunchArgs(workspace, directory)
    });
  } catch (error) {
    failed = true;
    console.error(`${shard}: ${error.message || error}`);
    markShardCrash(shardReport, error, options.strict);
  }
  const reportPath = copyShardArtifacts(directory, shard, options.report);
  return { failed, reportPath };
}

function finalizeReport(inputs, options) {
  if (options.health) {
    const rows = inputs.flatMap(input => JSON.parse(fs.readFileSync(input, 'utf8')).rows);
    fs.mkdirSync(options.report, { recursive: true });
    fs.writeFileSync(
      path.join(options.report, 'health-report.json'),
      JSON.stringify({ mode: 'editor-health', language: options.language, rows }, null, 2)
    );
    return !rows.length || rows.some(row => row.status !== 'pass');
  }
  const mergeArgs = [MERGER, ...inputs, '--report', options.report, '--layers', 'editor'];
  if (options.file) mergeArgs.push('--file', options.file);
  if (options.selected) mergeArgs.push('--shard', options.selected);
  mergeArgs.push('--language', options.language);
  if (options.strict) mergeArgs.push('--strict-gaps');
  const merged = spawnSync('python3', mergeArgs, { stdio: 'inherit' });
  return merged.status !== 0;
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  const scratch = fs.mkdtempSync(path.join(process.platform === 'darwin' ? '/tmp' : os.tmpdir(), 'sl-'));
  const inputs = [];
  let failed = false;

  try {
    if (!fs.existsSync(options.vsix)) throw new Error(`${options.vsix} missing; build the selected language VSIX`);
    const executable = await downloadVSCode(VSCODE_VERSION);
    let next = 0;
    const workerCount = Math.min(options.jobs, options.shards.length);
    await Promise.all(Array.from({ length: workerCount }, async () => {
      while (next < options.shards.length) {
        const shard = options.shards[next++];
        const result = await runShard({ shard, scratch, executable, options });
        failed ||= result.failed;
        if (result.reportPath) inputs.push(result.reportPath);
      }
    }));
  } catch (error) {
    failed = true;
    console.error(error.message || error);
  } finally {
    failed ||= finalizeReport(inputs, options);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
  process.exitCode = failed ? 1 : 0;
}

main().catch(error => {
  console.error(error.message || error);
  process.exitCode = 1;
});
