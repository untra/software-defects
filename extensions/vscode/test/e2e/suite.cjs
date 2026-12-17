const vscode = require('vscode');
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const { isDeepStrictEqual } = require('node:util');

const LANGUAGE = process.env.STATE_LENS_LANGUAGE;
const CONFIG_SECTION = `stateLens.${LANGUAGE}`;
const EXTENSION_ID = `state-lens.state-lens-${LANGUAGE}`;
const SOURCE = 'state-lens';
const INLAY_MARKER = '◆';
const PRESENTATION_EXAMPLE = 'examples/shared-state/async-io-misuse/go/03_goroutine_leak_unbuffered_result.go';
const DEADLINE_MS = 10000;
const STARTUP_MS = 30000;
const POLL_MS = 25;
const FAILED_STATUS = /unavailable|stopped/;
const ROOT = process.env.STATE_LENS_ROOT;
const SHARD = process.env.STATE_LENS_SHARD;
const REPORT = process.env.STATE_LENS_REPORT;
const HEALTH = process.env.STATE_LENS_HEALTH_ONLY === '1';
const EXTENSIONS = new Set(['.go', '.rs', '.ts', '.py', '.js', '.mjs', '.cjs']);
const IMPLEMENTED_COMPOUND_RECIPES = new Set(['retained-replay-position']);
const DIVISION = JSON.parse(fs.readFileSync(path.join(ROOT, 'tooling/state-lens/fixtures/division-smoke.json'), 'utf8'));
const MUTATIONS = JSON.parse(fs.readFileSync(path.join(ROOT, 'tooling/state-lens/fixtures/division-mutations.json'), 'utf8'));

// --- Pure utilities & timing ---

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const issue = (category, message) => ({ category, message: String(message) });
const budget = (ms = DEADLINE_MS) => ({ deadline: Date.now() + ms, expired: false });
const timeoutError = what => Object.assign(new Error(`timeout: ${what}`), { category: 'timeout' });
const inlayLabel = hint => (typeof hint.label === 'string' ? hint.label : hint.label.map(part => part.value).join(''));
const hoverText = hovers => hovers.flatMap(h => h.contents).map(c => (typeof c === 'string' ? c : c.value)).join('\n');
const lensDiagnostics = uri => vscode.languages.getDiagnostics(uri).filter(d => d.source === SOURCE);
const posLe = (a, b) => a.line < b.line || (a.line === b.line && a.character <= b.character);
const rangeContains = (outer, inner) => posLe(outer.start, inner.start) && posLe(inner.end, outer.end);
const sortedCounts = value => JSON.stringify(Object.entries(value).sort(([a], [b]) => a.localeCompare(b)));

function bounded(promise, state, what) {
  const remaining = state.deadline - Date.now();
  if (state.expired || remaining <= 0) return Promise.reject(timeoutError(what));
  let timer;
  const timeout = new Promise((_, reject) => {
    timer = setTimeout(() => {
      state.expired = true;
      reject(timeoutError(what));
    }, remaining);
  });
  return Promise.race([promise, timeout]).finally(() => clearTimeout(timer));
}

async function until(probe, state, what) {
  while (!state.expired && Date.now() < state.deadline) {
    const value = await bounded(Promise.resolve().then(probe), state, what);
    if (value) return value;
    await sleep(POLL_MS);
  }
  throw timeoutError(what);
}

async function fetchSnapshot(api, uri) {
  if (!api.serverRunning()) return undefined;
  try {
    return await api.snapshot(uri);
  } catch (error) {
    if (!api.serverRunning()) return undefined;
    throw error;
  }
}

// --- Corpus & report helpers ---

function logProblems(lines) {
  return lines.flatMap((line, index) => {
    if (!/\[(Error|Warn)/i.test(line)) return [];
    const next = lines.slice(index + 1).findIndex(value => /^\[/.test(value));
    const end = next < 0 ? lines.length : index + 1 + next;
    const category = /\[Error/i.test(line) ? 'log-error' : 'log-warning';
    return [issue(category, lines.slice(index, end).join('\n'))];
  });
}

function collectFiles(directory) {
  return fs.readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
    const file = path.join(directory, entry.name);
    if (entry.isDirectory()) return collectFiles(file);
    if (!EXTENSIONS.has(path.extname(file))) return [];
    return [path.relative(ROOT, file).split(path.sep).join('/')];
  }).sort();
}

function readManifest(file) {
  const manifestPath = path.join(ROOT, path.dirname(path.dirname(file)), 'manifest.json');
  return JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
}

function makeRow(file) {
  const parts = file.split('/');
  const [root, family] = parts;
  const [defect, language] = parts.slice(-3);
  const compound_class = family === 'compound-defects' ? parts[2] : null;
  const manifest = compound_class && root === 'examples' ? readManifest(file) : null;
  const example = manifest?.examples.find(e => e.file === parts.slice(-2).join('/'));
  const expected_rule_ids = !HEALTH && example
    ? [
        ...example.ingredients.map(i => `${language}.${i.family}.${i.defect}`),
        `${language}.${family}.${compound_class}.${defect}`
      ]
    : [];
  return {
    layer: 'editor',
    file,
    family,
    defect,
    language,
    root,
    compound_class,
    compound_category: manifest?.category ?? null,
    expected_rule_ids,
    missing_rule_ids: [...expected_rule_ids],
    status: 'pass',
    problems: [],
    findings: null,
    hinted_functions: null,
    ms: 0,
    bug_lines_hit: [],
    bug_lines_missed: []
  };
}

function finishRow(row) {
  const needsRecipe = IMPLEMENTED_COMPOUND_RECIPES.has(row.defect);
  const hasMismatch = row.problems.some(p => p.category === 'count-mismatch');
  if (row.missing_rule_ids.length && needsRecipe && !hasMismatch) {
    row.problems.push(issue('count-mismatch', `Missing identities: ${row.missing_rule_ids.join(', ')}`));
  }
  const isGap = !HEALTH
    && row.root === 'examples'
    && (row.findings === 0 || row.bug_lines_missed.length || row.missing_rule_ids.length);
  row.status = row.problems.length ? 'fail' : isGap ? 'gap' : 'pass';
  return row;
}

function checkpoint(rows) {
  fs.mkdirSync(path.dirname(REPORT), { recursive: true });
  fs.writeFileSync(REPORT + '.tmp', JSON.stringify({ schema_version: 2, rows: rows.map(finishRow) }, null, 2));
  fs.renameSync(REPORT + '.tmp', REPORT);
}

function groupRows(rows) {
  const groups = new Map();
  for (const row of rows) {
    const key = HEALTH ? row.file : path.posix.dirname(row.file);
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(row);
  }
  return groups;
}

function findRemovedBaselineRows(baseline, corpus) {
  if (HEALTH || process.env.STATE_LENS_FILE || process.env.STATE_LENS_LANGUAGE) return [];
  return Object.keys(baseline)
    .filter(file => file.startsWith(SHARD + '/') && !corpus.includes(file))
    .map(file => {
      const row = makeRow(file);
      row.problems.push(issue('baseline-drift', 'baseline file missing from corpus'));
      return finishRow(row);
    });
}

// --- Single-responsibility verification helpers ---

function checkCompoundFindings(row, snapshot, ruleCounts) {
  if (HEALTH || !row.compound_class || row.root !== 'examples') return;
  row.missing_rule_ids = row.expected_rule_ids.filter(id => !ruleCounts[id]);
  if (IMPLEMENTED_COMPOUND_RECIPES.has(row.defect) && (row.missing_rule_ids.length || Object.keys(ruleCounts).length < 3)) {
    row.problems.push(issue('count-mismatch', `Missing identities: ${row.missing_rule_ids.join(', ')}; expected at least three diagnostics`));
  }
  const compoundRuleId = row.expected_rule_ids[2];
  const ingredientIds = row.expected_rule_ids.slice(0, 2);
  for (const { finding } of snapshot.findings.filter(e => e.finding.rule_id === compoundRuleId)) {
    const metadata = finding.compound;
    const ingredients = metadata?.ingredients ?? [];
    const metadataMismatch = metadata?.class !== row.compound_class
      || metadata?.category !== row.compound_category
      || ingredients.length !== 2
      || ingredientIds.some(id => !ingredients.some(e => e.rule_id === id));
    if (metadataMismatch) {
      row.problems.push(issue('count-mismatch', 'Compound metadata or ingredient identities differ'));
    }
    for (const evidence of ingredients) {
      const linked = snapshot.findings.some(
        e => e.finding.rule_id === evidence.rule_id
          && e.finding.evidence.some(ref => JSON.stringify(ref) === JSON.stringify(evidence))
      );
      if (!linked) row.problems.push(issue('count-mismatch', `Broken linked ingredient: ${evidence.rule_id}`));
    }
  }
}

function checkRanges(snapshot, document, row) {
  const offset = p => document.offsetAt(new vscode.Position(p.line, p.character));
  const validPos = p => Number.isInteger(p.line)
    && Number.isInteger(p.character)
    && p.line >= 0
    && p.line < document.lineCount
    && p.character >= 0
    && p.character <= document.lineAt(p.line).text.length;

  const ranges = snapshot.functions
    .flatMap(f => [f.range, f.body])
    .concat(snapshot.findings.flatMap(e => [e.triggerRange, ...(e.functionRange ? [e.functionRange] : [])]));

  for (const range of ranges) {
    if (!validPos(range.start) || !validPos(range.end) || offset(range.start) > offset(range.end)) {
      row.problems.push(issue('range', `Invalid range ${JSON.stringify(range)}`));
    }
  }
  for (const entry of snapshot.findings) {
    if (!entry.functionRange) continue;
    const outside = offset(entry.functionRange.start) > offset(entry.triggerRange.start)
      || offset(entry.triggerRange.end) > offset(entry.functionRange.end);
    if (outside) row.problems.push(issue('range', 'trigger outside its function'));
  }
}

function checkCoverage(row, snapshot) {
  if (HEALTH || row.root !== 'examples') return;
  const manifest = readManifest(row.file);
  const lines = manifest.examples.find(e => e.file === row.file.split('/').slice(-2).join('/')).bug_lines;
  const isHit = line => snapshot.findings.some(({ triggerRange: r }) => {
    if (r.start.line === r.end.line && r.start.character === r.end.character) return false;
    return line >= r.start.line + 1 && line <= r.end.line + Number(r.end.character > 0);
  });
  row.bug_lines_hit = [...new Set(lines.filter(isHit))].sort((a, b) => a - b);
  row.bug_lines_missed = [...new Set(lines.filter(line => !isHit(line)))].sort((a, b) => a - b);
}

function checkBaseline(row, snapshot, ruleCounts, hinted, hash, expected) {
  if (snapshot.sourceHash !== hash) {
    row.problems.push(issue('error', 'snapshot source hash differs from file'));
  }
  if (HEALTH) return;
  const drifted = !expected
    || expected.source_hash !== hash
    || expected.parse_errors !== snapshot.parseErrors
    || expected.hinted_functions !== hinted
    || sortedCounts(expected.rule_ids) !== sortedCounts(ruleCounts);
  if (drifted) {
    const actual = { source_hash: hash, parse_errors: snapshot.parseErrors, rule_ids: ruleCounts, hinted_functions: hinted };
    row.problems.push(issue('baseline-drift', `snapshot differs from smoke.json: ${JSON.stringify(actual)}`));
  }
}

function expectedDiagnosticSeverity(finding) {
  const trace = finding.state_trace;
  const declaredAlias = finding.resolution === 'object-identity'
    && Boolean(trace?.requirement)
    && trace?.evidence_level === 'feasible_under_model';
  const requiredOutput = finding.defect === 'missing-undefined-returns'
    && trace?.requirement?.kind === 'producer-result'
    && trace?.evidence_level === 'feasible_under_model';
  const synchronizationMisuse = finding.origin === 'direct'
    && finding.shared_state?.synchronization?.assessment === 'misuse';
  const divisionWarning = ['known-zero', 'possible-zero'].includes(finding.division_risk?.confidence);
  const isWarning = divisionWarning || declaredAlias || requiredOutput || synchronizationMisuse;
  return isWarning ? vscode.DiagnosticSeverity.Warning : vscode.DiagnosticSeverity.Information;
}

function checkDiagnostics(row, snapshot, diagnostics, expected) {
  const unmatched = [...snapshot.findings];
  for (const diagnostic of diagnostics) {
    const code = typeof diagnostic.code === 'object' ? diagnostic.code.value : diagnostic.code;
    const index = unmatched.findIndex(entry => {
      if (entry.finding.rule_id !== code) return false;
      const r = entry.triggerRange;
      const expectedRange = new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character);
      if (!diagnostic.range.isEqual(expectedRange)) return false;
      return diagnostic.severity === expectedDiagnosticSeverity(entry.finding);
    });
    if (index < 0) {
      row.problems.push(issue('count-mismatch', 'Diagnostic identity or severity differs from snapshot'));
    } else {
      unmatched.splice(index, 1);
    }
  }
  const expectedFindings = expected && Object.values(expected.rule_ids).reduce((a, b) => a + b, 0);
  if (!HEALTH && expected && diagnostics.length !== expectedFindings) {
    row.problems.push(issue('count-mismatch', `${diagnostics.length} diagnostics, baseline ${expectedFindings}`));
  }
}

function checkPresentation(row, snapshot, actual) {
  const labelKeys = (actual.labels ?? []).map(a => {
    const target = a.category === 'unstructured-state' ? a.target : '';
    const extra = ['compound-defects', 'shared-state'].includes(a.category) ? a.label : '';
    return `${a.category}:${target}:${a.position.line}:${extra}`;
  });
  if (new Set(labelKeys).size !== labelKeys.length) {
    row.problems.push(issue('count-mismatch', 'Duplicate line labels'));
  }
  if (HEALTH) return;
  const expectedMarkers = actual.labels
    .filter(annotation => annotation.target === 'function')
    .map(annotation => annotation.range);
  if (JSON.stringify(actual.functionMarkers) !== JSON.stringify(expectedMarkers)) {
    row.problems.push(issue('count-mismatch', 'Applied function markers differ from owned effects'));
  }
  if (snapshot.findings.length && !actual.triggers) {
    row.problems.push(issue('count-mismatch', 'Missing source decorations'));
  }
  if (!row.compound_class || row.root !== 'examples' || !IMPLEMENTED_COMPOUND_RECIPES.has(row.defect)) return;
  const required = [...row.expected_rule_ids.slice(0, 2).map(id => id.split('.')[1]), row.compound_class];
  for (const category of required) {
    if (!actual.decorations.some(d => d.category === category || d.families.includes(category))) {
      row.problems.push(issue('count-mismatch', `Missing painted category: ${category}`));
    }
  }
  if (!actual.decorations.some(d => d.category === row.compound_class && d.outline)) {
    row.problems.push(issue('count-mismatch', 'Missing compound outline'));
  }
}

async function checkPresentationExample(api, document, row, target, text, state) {
  const link = text.match(new RegExp(`command:stateLens\\.${LANGUAGE}\\.showEvidence\\?([^)]*)`));
  if (!link) return;
  const uri = document.uri.toString();
  const args = JSON.parse(decodeURIComponent(link[1]));
  await bounded(vscode.commands.executeCommand(`${CONFIG_SECTION}.showEvidence`, ...args), state, 'reveal Evidence');
  const editor = vscode.window.activeTextEditor;
  if (editor?.document !== document || !editor.selection.start.isEqual(target.range.start)) {
    row.problems.push(issue('error', 'Evidence did not select its source'));
  }
  const before = editor?.selection;
  await bounded(vscode.commands.executeCommand(`${CONFIG_SECTION}.showEvidence`, args[0], args[1] - 1, args[2]), state, 'reject stale Evidence');
  if (!before?.isEqual(vscode.window.activeTextEditor?.selection)) {
    row.problems.push(issue('error', 'stale Evidence changed the selection'));
  }

  const configuration = vscode.workspace.getConfiguration(CONFIG_SECTION);
  const originalDirectOnly = configuration.inspect('directOnly').workspaceValue;
  const previous = api.applied(uri);
  try {
    await bounded(configuration.update('directOnly', true, vscode.ConfigurationTarget.Workspace), state, 'hide propagated effects');
    const filtered = await until(() => {
      const value = api.applied(uri);
      return value && value !== previous && value.version === document.version && value;
    }, state, 'direct-only decorations');
    const expected = await bounded(api.snapshot(uri), state, 'direct-only snapshot');
    const mismatch = JSON.stringify(filtered.functionMarkers) !== JSON.stringify(expected?.functionMarkers)
      || filtered.triggers !== expected?.triggers;
    if (mismatch) row.problems.push(issue('error', 'directOnly presentation differs from current findings'));
  } finally {
    const filtered = api.applied(uri);
    await configuration.update('directOnly', originalDirectOnly, vscode.ConfigurationTarget.Workspace);
    await until(() => {
      const value = api.applied(uri);
      return value && value !== filtered && value.version === document.version;
    }, state, 'restore all effects');
  }
}

async function checkHoverAndEvidence(api, document, row, target, state) {
  if (!target) return;
  const uri = document.uri;
  await until(() => api.applied(uri.toString())?.version === document.version, state, 'hover snapshot');
  const hovers = await bounded(vscode.commands.executeCommand('vscode.executeHoverProvider', uri, target.range.start), state, 'hover');
  if (state.expired) return;
  const guide = target.code?.target?.toString();
  const text = hoverText(hovers || []);
  if (/Susceptibility is not|Related taxonomy|\[bytes|• local_mutation •/.test(text)) {
    row.problems.push(issue('error', 'hover contains removed metadata'));
  }
  if (!text.includes(`command:${CONFIG_SECTION}.showEvidence`)) {
    row.problems.push(issue('error', 'hover lacks Evidence action'));
  }
  if (!guide || !text.includes(guide)) {
    row.problems.push(issue('error', `hover lacks guide URL ${guide}`));
  }
  if (!HEALTH && row.file === PRESENTATION_EXAMPLE) {
    await checkPresentationExample(api, document, row, target, text, state);
  }
}

function divisionDecorationsMatch(entries, applied) {
  if (entries.length && !applied.triggers) return false;
  for (const entry of entries) {
    const blast = entry.blastRadius ?? [];
    const mutated = Boolean(entry.finding.division_risk?.mutated && entry.finding.division_risk.confidence !== 'candidate');
    if (mutated && !blast.length) return false;
    for (const region of blast) {
      const hasFill = applied.decorations.some(
        d => !d.outline
          && (d.category === 'unstructured-state' || d.families.includes('unstructured-state'))
          && rangeContains(region, d.range)
      );
      if (!hasFill) return false;
    }
    if (mutated) {
      const hasOutline = applied.decorations.some(
        d => d.category === 'runtime-errors' && d.outline && isDeepStrictEqual(d.range, blast[0])
      );
      if (!hasOutline) return false;
    }
  }
  return true;
}

async function checkDivision(api, document, expected, state) {
  await until(async () => {
    const snapshot = await fetchSnapshot(api, document.uri.toString());
    const applied = api.applied(document.uri.toString());
    if (snapshot?.audit.version !== document.version || applied?.version !== document.version) return false;
    const entries = snapshot.audit.findings.filter(e => e.finding.rule_id === expected.rule_id);
    const diagnostics = lensDiagnostics(document.uri)
      .filter(d => (typeof d.code === 'object' ? d.code.value : d.code) === expected.rule_id);
    const ranges = expected.findings.map(f => f.range);
    if (!isDeepStrictEqual(entries.map(e => e.triggerRange), ranges)) return false;
    if (diagnostics.length !== ranges.length || !diagnostics.every(d => d.severity === vscode.DiagnosticSeverity.Warning)) return false;
    return divisionDecorationsMatch(entries, applied);
  }, state, 'division findings, warnings, and fills');
}

async function checkFile(api, document, row, expected, state) {
  const uri = document.uri;
  const result = await until(async () => {
    const snapshot = await fetchSnapshot(api, uri.toString());
    return snapshot && !snapshot.audit.indexing && snapshot;
  }, state, 'settled server snapshot');
  if (state.expired) return;

  const snapshot = result.audit;
  const ruleCounts = {};
  for (const entry of snapshot.findings) {
    ruleCounts[entry.finding.rule_id] = (ruleCounts[entry.finding.rule_id] || 0) + 1;
  }
  const hinted = new Set(snapshot.findings.filter(e => e.functionRange).map(e => JSON.stringify(e.functionRange))).size;
  row.findings = result.findings;
  row.hinted_functions = hinted;

  checkCompoundFindings(row, snapshot, ruleCounts);
  checkRanges(snapshot, document, row);
  checkCoverage(row, snapshot);

  const hash = crypto.createHash('sha256').update(fs.readFileSync(uri.fsPath)).digest('hex');
  checkBaseline(row, snapshot, ruleCounts, hinted, hash, expected);
  if ((result.segments > 0) !== (hinted > 0)) {
    row.problems.push(issue('count-mismatch', 'decoration segments differ from hinted functions'));
  }

  const diagnostics = await until(() => lensDiagnostics(uri).length === result.findings && lensDiagnostics(uri), state, 'settled diagnostics');
  if (state.expired) return;
  checkDiagnostics(row, snapshot, diagnostics, expected);

  const actual = await until(() => {
    const value = api.applied(uri.toString());
    return value?.version === document.version && value;
  }, state, 'presentation snapshot');
  if (state.expired) return;
  checkPresentation(row, snapshot, actual);

  if (!HEALTH && DIVISION[row.file]) await checkDivision(api, document, DIVISION[row.file], state);

  const whole = new vscode.Range(0, 0, document.lineCount, 0);
  const hints = (await bounded(vscode.commands.executeCommand('vscode.executeInlayHintProvider', uri, whole), state, 'inlay hints') || [])
    .filter(h => inlayLabel(h).startsWith(INLAY_MARKER));
  if (state.expired) return;
  if (hints.length) row.problems.push(issue('count-mismatch', 'Native hints duplicate colored decorations'));

  await checkHoverAndEvidence(api, document, row, diagnostics.find(d => !d.range.isEmpty), state);
}

// --- Group lifecycle helpers ---

async function openGroup(api, group, state) {
  const documents = [];
  for (const row of group) {
    const document = await bounded(vscode.workspace.openTextDocument(vscode.Uri.file(path.join(ROOT, row.file))), state, 'open document');
    await bounded(vscode.window.showTextDocument(document, { preview: false, preserveFocus: true }), state, 'open tab');
    documents.push(document);
  }
  await bounded(vscode.window.showTextDocument(documents[0], { preview: false }), state, 'select visible editor');
  await until(() => api.serverRunning(), state, 'visible editor server startup');
  return documents;
}

function replaceEditorText(editor, text) {
  const fullRange = new vscode.Range(0, 0, editor.document.lineCount, 0);
  return editor.edit(edit => edit.replace(fullRange, text));
}

async function runDivisionMutations(api, group, documents, tracker) {
  for (let index = 0; index < group.length; index++) {
    const row = group[index];
    if (!DIVISION[row.file] || row.root !== 'examples') continue;
    const divisionState = budget(DEADLINE_MS * 2);
    tracker.activeState = divisionState;
    const target = await bounded(vscode.window.showTextDocument(documents[index], { preview: false }), divisionState, 'select division example');
    tracker.edited = target.document;
    const original = target.document.getText();
    const fixedFile = row.file.replace('examples/', 'examples-fixed/');
    const fixedSource = fs.readFileSync(path.join(ROOT, fixedFile), 'utf8');
    const mutation = MUTATIONS[row.language];

    await replaceEditorText(target, fixedSource);
    await checkDivision(api, target.document, DIVISION[fixedFile], divisionState);
    await replaceEditorText(target, original);
    await checkDivision(api, target.document, DIVISION[row.file], divisionState);
    await replaceEditorText(target, mutation.source);
    await checkDivision(api, target.document, mutation, divisionState);
    await replaceEditorText(target, original);
    await checkDivision(api, target.document, DIVISION[row.file], divisionState);

    divisionState.expired = true;
    tracker.edited = undefined;
  }
}

async function runEditRestoreCheck(api, document, tracker) {
  const editState = budget(DEADLINE_MS * 2);
  tracker.activeState = editState;
  const editor = await bounded(vscode.window.showTextDocument(document, { preview: false }), editState, 'restore active editor');
  const uri = editor.document.uri.toString();
  const painted = () => api.applied(uri)?.version === editor.document.version;

  await until(painted, editState, 'visible decorations');
  tracker.edited = editor.document;
  const original = editor.document.getText();

  if (!await bounded(editor.edit(edit => edit.insert(new vscode.Position(0, 0), '\n')), editState, 'edit')) {
    throw new Error('edit rejected');
  }
  await until(() => fetchSnapshot(api, uri), editState, 'edited snapshot');
  await until(painted, editState, 'edited decorations');

  if (!await bounded(editor.edit(edit => edit.delete(new vscode.Range(0, 0, 1, 0))), editState, 'restore')) {
    throw new Error('restore rejected');
  }
  await until(() => fetchSnapshot(api, uri), editState, 'restored snapshot');
  await until(painted, editState, 'restored decorations');

  if (editor.document.getText() !== original) throw new Error('original text was not restored');
  await bounded(vscode.commands.executeCommand('workbench.action.revertAndCloseActiveEditor'), editState, 'close restored document');
  tracker.edited = undefined;
  await bounded(vscode.commands.executeCommand('workbench.action.closeAllEditors'), editState, 'close group');
}

async function runGroup(api, group, baseline, processed, allRows, logCursor) {
  const started = Date.now();
  const openState = budget(Math.max(STARTUP_MS, group.length * 1000));
  const tracker = { activeState: openState, edited: undefined };
  let aborted = false;

  try {
    const documents = await openGroup(api, group, openState);
    openState.expired = true;

    for (let index = 0; index < group.length; index++) {
      const row = group[index];
      const fileStarted = Date.now();
      const fileState = budget(DEADLINE_MS);
      tracker.activeState = fileState;
      try {
        await bounded(vscode.window.showTextDocument(documents[index], { preview: false }), fileState, 'activate document');
        await checkFile(api, documents[index], row, baseline[row.file], fileState);
      } catch (error) {
        if (!fileState.expired || error.category === 'timeout') {
          row.problems.push(issue(error.category || 'error', error.message));
        }
      } finally {
        fileState.expired = true;
        row.ms = Date.now() - fileStarted;
      }
    }

    if (HEALTH) {
      const cleanup = budget(DEADLINE_MS);
      tracker.activeState = cleanup;
      await bounded(vscode.commands.executeCommand('workbench.action.closeAllEditors'), cleanup, 'close document');
    } else {
      await runDivisionMutations(api, group, documents, tracker);
      await runEditRestoreCheck(api, documents[0], tracker);
    }
  } catch (error) {
    for (const row of group) row.problems.push(issue(error.category || 'error', error.message));
    aborted = true;
  } finally {
    openState.expired = true;
    tracker.activeState.expired = true;
    const logs = api.log();
    const errors = logProblems(api.log(logCursor));
    logCursor = api.logCount ? api.logCount() : logs.length;
    for (const row of group) {
      row.problems.push(...errors);
      if (api.ui().lifecycle === 'failed') row.problems.push(issue('crash', 'language server failed'));
      if (FAILED_STATUS.test(api.status())) row.problems.push(issue('error', api.status()));
      if (!row.ms) row.ms = Date.now() - started;
      processed.add(row.file);
    }
    checkpoint(allRows.filter(row => processed.has(row.file)));
    if (tracker.edited) {
      const cleanup = budget(DEADLINE_MS);
      try {
        await bounded(vscode.commands.executeCommand('workbench.action.revertAndCloseActiveEditor'), cleanup, 'cleanup edit');
      } catch {
        aborted = true;
      }
    }
  }
  return { aborted, logCursor };
}

exports.run = async () => {
  const baseline = JSON.parse(fs.readFileSync(process.env.STATE_LENS_BASELINE, 'utf8')).files;
  const corpus = collectFiles(path.join(ROOT, SHARD)).filter(file => (
    (!process.env.STATE_LENS_FILE || file === process.env.STATE_LENS_FILE)
    && (!process.env.STATE_LENS_LANGUAGE || file.split('/').at(-2) === process.env.STATE_LENS_LANGUAGE)
  ));
  if (!corpus.length) throw new Error(`No matching files in ${SHARD}`);

  const rows = corpus.map(makeRow);
  const removed = findRemovedBaselineRows(baseline, corpus);
  const groups = groupRows(rows);

  let api;
  let logCursor = 0;
  const processed = new Set();
  try {
    api = await bounded(vscode.extensions.getExtension(EXTENSION_ID).activate(), budget(STARTUP_MS), 'extension activation');
    for (const group of groups.values()) {
      const result = await runGroup(api, group, baseline, processed, rows, logCursor);
      logCursor = result.logCursor;
      if (result.aborted || api.ui().lifecycle === 'failed') break;
    }
  } catch (error) {
    for (const row of rows.filter(row => !processed.has(row.file))) {
      row.problems.push(issue(error.category || 'crash', error.message));
    }
  } finally {
    for (const row of rows) {
      if (!processed.has(row.file) && !row.problems.length) {
        row.problems.push(issue('crash', 'not executed after shard failure'));
      }
    }
    if (api) {
      fs.writeFileSync(path.join(path.dirname(REPORT), 'state-lens.log'), api.log().join('\n'));
      const tail = logProblems(api.log(logCursor));
      for (const row of rows) row.problems.push(...tail);
    }
    checkpoint([...rows, ...removed]);
  }

  const failures = [...rows, ...removed].filter(row => row.status === 'fail');
  console.log(`${SHARD}: ${rows.length} files, ${failures.length} failures`);
  if (failures.length || (process.env.STATE_LENS_STRICT_GAPS === '1' && rows.some(row => row.status === 'gap'))) {
    throw new Error('State Lens smoke failed; see audit report');
  }
};
