import type { QuickPick, QuickPickItem } from 'vscode';

export const FOOTER_LABEL = 'State Lens';

export interface AnalysisProgress {
  uri: string;
  version: number;
  run: number;
  completed: number;
  total: number;
  rule: string;
}

export function progressDetails(progress: AnalysisProgress) {
  const percent = Math.floor(100 * progress.completed / progress.total);
  return {
    state: `${percent}% · ${progress.completed} of ${progress.total} checks completed`,
    detail: `Current rule: ${progress.rule}`
  };
}

export function updatePicker(picker: QuickPick<QuickPickItem>, filename: string, language: string,
  enabled: boolean, state: string, detail: string): void {
  picker.title = `${FOOTER_LABEL} · ${filename} (${language}) · ${state}`;
  picker.placeholder = detail || 'Language controls';
  const action = `${enabled ? 'Disable' : 'Enable'} for ${language}`;
  if (picker.items[0]?.label !== action) picker.items = [{ label: action, alwaysShow: true }];
}
