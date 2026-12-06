const { test } = require('node:test');
const assert = require('node:assert/strict');
const { FOOTER_LABEL, progressDetails, updatePicker } = require('../dist/status');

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
