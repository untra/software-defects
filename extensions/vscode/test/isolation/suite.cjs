const assert = require('node:assert/strict');
const path = require('node:path');
const vscode = require('vscode');
const registry = require('../../languages.json');
const ruleCatalog = require('../../../../queries/catalog.json');
const TIMEOUT_MS = 15000;
const POLL_MS = 50;
const ACTIVATION_SETTLE_MS = 500;
async function until(predicate, detail = () => '') {
  const deadline = Date.now() + TIMEOUT_MS;
  while (!await predicate()) {
    assert.ok(Date.now() < deadline, `Timed out waiting for extension state: ${detail()}`);
    await new Promise(resolve => setTimeout(resolve, POLL_MS));
  }
}
exports.run = async () => {
  const languages = JSON.parse(process.env.STATE_LENS_ISOLATION_LANGUAGES);
  const workspace = process.env.STATE_LENS_ISOLATION_WORKSPACE;
  await vscode.commands.executeCommand('workbench.action.closeAllEditors');
  const instances = [];
  if (languages.length === 1) {
    const otherLanguage = Object.keys(registry).find(language => language !== languages[0]);
    const document = await vscode.workspace.openTextDocument(path.join(workspace, `sample.${registry[otherLanguage].extensions[0]}`));
    await vscode.window.showTextDocument(document);
    await new Promise(resolve => setTimeout(resolve, ACTIVATION_SETTLE_MS));
    assert.equal(vscode.extensions.getExtension(`state-lens.state-lens-${languages[0]}`).isActive, false);
  }
  for (const language of languages) {
    const extension = vscode.extensions.getExtension(`state-lens.state-lens-${language}`);
    assert.ok(extension);
    assert.deepEqual(extension.packageJSON.activationEvents, [`onLanguage:${language}`]);
    const document = await vscode.workspace.openTextDocument(path.join(workspace, `sample.${registry[language].extensions[0]}`));
    const api = await extension.activate();
    assert.equal(api.serverRunning(), false);
    const editor = await vscode.window.showTextDocument(document, { preview: false, viewColumn: vscode.ViewColumn.Beside });
    await until(() => api.serverRunning() && api.applied(document.uri.toString()));
    let result;
    await until(async () => (result = await api.snapshot(document.uri.toString())));
    const snapshot = result.audit;
    const catalog = await api.rules();
    assert.deepEqual(catalog.languages, [language]);
    const expectedCells = ruleCatalog.rules.reduce((total, rule) => total + rule.mechanisms.length, 0);
    assert.equal(catalog.rules.length, expectedCells, `${language}: every rule mechanism needs a bundled cell`);
    assert.ok(catalog.rules.every(cell => cell.language === language && cell.status && (cell.status === 'supported' || cell.reason)));
    const labels = new Set(snapshot.annotations.map(annotation => annotation.label));
    for (const label of ['Impure', 'Mutacious', 'Volatile', 'Unstructured', 'Async', 'Shared', 'Lifecycle', 'Untyped']) {
      assert.ok(labels.has(label), `${language}: missing ${label}`);
    }
    if (['typescript', 'javascript', 'python'].includes(language)) {
      assert.ok(labels.has('Polymorphic'), `${language}: missing Polymorphic`);
      assert.ok(snapshot.findings.some(entry => entry.finding.resolution === 'unsafe-input-execution'));
    }
    assert.ok(snapshot.findings.some(entry => entry.finding.resolution === 'resource-lifecycle'));
    let applied;
    await until(
      () => (applied = api.applied(document.uri.toString())),
      () => JSON.stringify({ language, uri: document.uri.toString(), ...api.ui() })
    );
    assert.ok(applied.triggers > 0);
    assert.ok(applied.labels.length > 0);
    const keys = applied.labels.map(a => `${a.category}:${a.category === 'unstructured-state' ? a.target : ''}:${a.position.line}:${['shared-state', 'compound-defects'].includes(a.category) ? a.label : ''}`);
    assert.equal(new Set(keys).size, keys.length);
    for (const annotation of applied.labels) assert.ok(annotation.findings.every(index => index < snapshot.findings.length));
    const source = snapshot.findings.find(entry => entry.finding.origin === 'direct').triggerRange.start;
    const hovers = await vscode.commands.executeCommand('vscode.executeHoverProvider', document.uri, new vscode.Position(source.line, source.character));
    assert.ok(hovers.flatMap(hover => hover.contents).some(content => content.value?.includes(`command:stateLens.${language}.showEvidence`)));
    const configuration = vscode.workspace.getConfiguration(`stateLens.${language}`);
    instances.push({ language, api, document, configuration, column: editor.viewColumn });
  }
  const controlEditor = await vscode.window.showTextDocument(instances[0].document, { viewColumn: vscode.ViewColumn.Beside, preview: false });
  const focusInstance = async instance => {
    await vscode.window.showTextDocument(instance.document, { viewColumn: controlEditor.viewColumn, preserveFocus: false });
    await until(() => instance.api.ui().evidenceUri === instance.document.uri.toString(),
      () => JSON.stringify({ language: instance.language, active: vscode.window.activeTextEditor?.document.uri.toString(), ...instance.api.ui() }));
  };
  for (const current of instances) {
    await focusInstance(current);
    await until(() => current.api.ui().evidenceUri === current.document.uri.toString() && current.api.applied(current.document.uri.toString()));
    await vscode.commands.executeCommand(`stateLens.${current.language}.details`);
    await until(() => current.api.ui().detailsUri === current.document.uri.toString());
    assert.match(current.api.ui().footerText, /^State Lens/);
    assert.match(current.api.ui().detailsTitle, /active/);
    assert.match(current.api.ui().detailsText, /findings/);
    assert.match(current.api.ui().tooltipText, /active/);
    assert.match(current.api.ui().tooltipText, /findings/);
    assert.match(current.api.ui().tooltipText, /\*\*Steps\*\* (\d+)\/\1\n/);
    assert.doesNotMatch(current.api.ui().tooltipText, /sync~spin|circle-outline/);
    await vscode.commands.executeCommand('workbench.action.closeQuickOpen');
    await until(() => !current.api.ui().detailsUri);
    assert.equal(current.api.serverRunning(), true);
    await vscode.commands.executeCommand(`stateLens.${current.language}.details`);
    await until(() => current.api.ui().detailsUri === current.document.uri.toString());
    await vscode.commands.executeCommand('workbench.action.acceptSelectedQuickOpenItem');
    await until(() => !current.api.applied(current.document.uri.toString()) && current.api.ui().lifecycle === 'idle', () => JSON.stringify({ language: current.language, ...current.api.ui() }));
    await until(() => vscode.workspace.getConfiguration(`stateLens.${current.language}`).get('enabled') === false);
    for (const other of instances.filter(instance => instance !== current)) {
      assert.equal(vscode.workspace.getConfiguration(`stateLens.${other.language}`).get('enabled'), true);
      assert.equal(other.api.serverRunning(), true);
    }
    await vscode.commands.executeCommand(`stateLens.${current.language}.details`);
    assert.equal(current.api.serverRunning(), false);
    assert.match(current.api.ui().footerText, /^State Lens/);
    assert.match(current.api.ui().detailsTitle, /off$/);
    assert.match(current.api.ui().tooltipText, /\[Enable\]/);
    assert.doesNotMatch(current.api.ui().tooltipText, /Steps/);
    await until(() => current.api.ui().detailsUri === current.document.uri.toString());
    await vscode.commands.executeCommand('workbench.action.acceptSelectedQuickOpenItem');
    await until(() => current.api.applied(current.document.uri.toString()));
    await until(() => current.api.ui().statusVisible && instances.filter(instance => instance.api.ui().statusVisible).length === 1, () => JSON.stringify({ expected: current.language, active: vscode.window.activeTextEditor?.document.uri.toString(), instances: instances.map(instance => ({ language: instance.language, ...instance.api.ui() })) }));
    assert.equal(current.api.ui().statusVisible, true);
    assert.equal(current.api.ui().evidenceUri, current.document.uri.toString());
    await vscode.commands.executeCommand(`stateLens.${current.language}.evidence.focus`);
    await until(() => current.api.ui().evidenceVisible && instances.filter(instance => instance.api.ui().evidenceVisible).length === 1);
    assert.equal(current.api.ui().statusVisible, true);

  }
  const first = instances[0];
  await focusInstance(first);
  await vscode.commands.executeCommand(`stateLens.${first.language}.details`);
  assert.equal(first.api.ui().detailsUri, first.document.uri.toString());
  const sibling = vscode.Uri.joinPath(vscode.Uri.file(workspace), `partial.${registry[first.language].extensions[0]}`);
  await vscode.workspace.fs.writeFile(sibling, Buffer.from('('));
  const siblingDoc = await vscode.workspace.openTextDocument(sibling);
  const siblingEditor = await vscode.window.showTextDocument(siblingDoc, { viewColumn: vscode.ViewColumn.Beside });
  await until(() => !first.api.ui().detailsUri && first.api.status().includes('partial') && first.api.applied(sibling.toString()));
  for (const text of ['((', '']) {
    await siblingEditor.edit(edit => edit.replace(new vscode.Range(new vscode.Position(0, 0), siblingDoc.positionAt(siblingDoc.getText().length)), text));
  }
  await until(() => first.api.applied(sibling.toString())?.version === siblingDoc.version);
  await siblingDoc.save();
  const unsupported = await vscode.workspace.openTextDocument({ language: 'plaintext', content: 'unrelated' });
  await vscode.window.showTextDocument(unsupported, { viewColumn: vscode.ViewColumn.Beside });
  await until(() => instances.every(instance => !instance.api.ui().statusVisible && !instance.api.ui().evidenceVisible));
  assert.ok(instances.every(instance => instance.api.applied(unsupported.uri.toString()) === undefined));
  await vscode.commands.executeCommand('workbench.action.closeAllEditors');
  await until(() => instances.every(instance => instance.api.ui().lifecycle === 'idle' && !instance.api.ui().statusVisible));
  const current = instances[0];
  await vscode.window.showTextDocument(current.document);
  await until(() => current.api.ui().lifecycle === 'running' && current.api.ui().statusVisible);
  assert.ok(instances.slice(1).every(instance => !instance.api.serverRunning()));
  await vscode.commands.executeCommand(`stateLens.${current.language}.toggle`);
  await until(() => current.api.ui().lifecycle === 'idle');
  await vscode.workspace.getConfiguration(`stateLens.${current.language}`).update('serverPath', path.join(workspace, 'missing-state-lens'), vscode.ConfigurationTarget.Global);
  await vscode.commands.executeCommand(`stateLens.${current.language}.toggle`);
  await until(() => current.api.ui().lifecycle === 'failed');
  assert.equal(current.api.serverRunning(), false);
  await vscode.workspace.getConfiguration(`stateLens.${current.language}`).update('serverPath', undefined, vscode.ConfigurationTarget.Global);
  await vscode.commands.executeCommand(`stateLens.${current.language}.refresh`);
  await until(() => current.api.ui().lifecycle === 'running');
  await vscode.commands.executeCommand('workbench.action.closeAllEditors');
  await until(() => instances.every(instance => !instance.api.serverRunning()));
  for (const instance of instances) {
    assert.doesNotMatch(instance.api.log().join('\n'), /Sending notification workspace\/didChangeConfiguration failed/, instance.language);
  }
};
