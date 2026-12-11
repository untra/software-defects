const { test } = require('node:test');
const assert = require('node:assert/strict');
const { FOOTER_LABEL, completeLog, nextLog, progressDetails, statusTooltip, updatePicker } = require('../dist/status');

test('an open picker advances between rules and keeps the selected language action', () => {
  const picker = { items: [] };
  const render = ({ state, detail }) => updatePicker(picker, 'main.py', 'Python', true, state, detail);
  const progress = { uri: 'file:///main.py', version: 1, run: 1, total: 10 };
  render(progressDetails({ ...progress, completed: 4, rule: 'Shared state' }));
  const actions = picker.items;
  assert.equal(picker.title, 'State Lens · main.py (Python) · 40% · 4 of 10 checks completed');
  assert.equal(picker.placeholder, 'Current rule: Shared state');
  render(progressDetails({ ...progress, completed: 6, rule: 'Local semantic checks' }));
  assert.match(picker.title, /60% · 6 of 10 checks completed$/);
  assert.equal(picker.placeholder, 'Current rule: Local semantic checks');
  render({ state: 'active', detail: '3 findings' });
  assert.match(picker.title, /active$/);
  assert.equal(picker.placeholder, '3 findings');
  assert.equal(picker.items, actions);
  assert.equal(FOOTER_LABEL, 'State Lens');
});

const STEPS = ['divide-by-zero', 'type-errors', 'Local semantic checks'];
const event = (overrides = {}) => ({ uri: 'file:///main.py', version: 1, run: 1, total: STEPS.length, completed: 0, rule: STEPS[0], ...overrides });
const COMMANDS = { toggle: 'stateLens.python.toggle', refresh: 'stateLens.python.refresh', coverage: 'stateLens.python.showRuleCoverage' };

test('the step log starts from the plan, advances, and ignores older runs', () => {
  let log = nextLog(undefined, event({ steps: STEPS }));
  assert.deepEqual(log.steps, STEPS);
  assert.equal(log.current, 0);
  log = nextLog(log, event({ completed: 2, rule: STEPS[2] }));
  assert.equal(log.current, 2);
  assert.equal(nextLog(log, event({ completed: 1 })).current, 2);
  assert.equal(nextLog(log, event({ run: 0, completed: 0, steps: ['stale'] })), log);
  assert.deepEqual(nextLog(log, event({ run: 2, steps: ['fresh'] })).steps, ['fresh']);
  assert.deepEqual(nextLog(log, event({ version: 2, steps: ['edited'] })).steps, ['edited']);
  assert.equal(nextLog(log, event({ version: 2 })), undefined);
  assert.equal(completeLog(log).current, STEPS.length);
});

test('the tooltip marks done, current, and pending steps and offers controls', () => {
  const log = nextLog(undefined, event({ steps: STEPS, completed: 1 }));
  const text = statusTooltip({ filename: 'main.py', language: 'Python', state: 'analyzing…', detail: 'Current rule: type-errors', log, enabled: true, commands: COMMANDS });
  assert.match(text, /\*\*Steps\*\* 1\/3/);
  assert.match(text, /\$\(check\) \| divide\\-by\\-zero/);
  assert.match(text, /\$\(sync~spin\) \| <span style="background-color:var\(--vscode-[\w-]+\);">type\\-errors<\/span>/);
  assert.match(text, /\$\(circle-outline\) \| Local semantic checks/);
  assert.match(text, /\[Disable\]\(command:stateLens\.python\.toggle\)/);
  assert.match(text, /\[Refresh\]\(command:stateLens\.python\.refresh\)/);
  const finished = statusTooltip({ filename: 'main.py', language: 'Python', state: 'active', detail: '3 findings', log: completeLog(log), enabled: true, commands: COMMANDS });
  assert.match(finished, /\*\*Steps\*\* 3\/3/);
  assert.doesNotMatch(finished, /sync~spin|circle-outline/);
  const off = statusTooltip({ filename: 'main.py', language: 'Python', state: 'off', detail: '', log, enabled: false, commands: COMMANDS });
  assert.doesNotMatch(off, /Steps|Refresh/);
  assert.match(off, /\[Enable\]/);
});

test('picker exposes noise level and state family lens controls and footer reflects active view', () => {
  const { footerText } = require('../dist/status');
  const picker = { items: [] };
  updatePicker(picker, 'app.js', 'JavaScript', true, 'active', '4 findings', 'impure', 'mutated-state');
  assert.ok(picker.items.some(item => item.action?.kind === 'noiseLevel' && item.action.value === 'compounds'));
  assert.ok(picker.items.some(item => item.action?.kind === 'noiseLevel' && item.action.value === 'impure' && item.label.startsWith('$(check)')));
  assert.ok(picker.items.some(item => item.action?.kind === 'lensView' && item.action.value === 'mutated-state' && item.label.startsWith('$(check)')));
  assert.equal(footerText('compounds', 'all'), 'State Lens');
  assert.equal(footerText('impure', 'mutated-state'), 'State Lens · Mutated / Impure');
  assert.equal(footerText('all', 'shared-state'), 'State Lens · Shared / All');
});
