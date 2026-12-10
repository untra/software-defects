import type { QuickPick, QuickPickItem } from 'vscode';

export const FOOTER_LABEL = 'State Lens';

export interface AnalysisProgress {
  uri: string;
  version: number;
  run: number;
  completed: number;
  total: number;
  rule: string;
  steps?: string[];
}

export interface StepLog {
  uri: string;
  version: number;
  run: number;
  steps: string[];
  current: number;
}

const STEP_ICON = { done: '$(check)', current: '$(sync~spin)', pending: '$(circle-outline)' } as const;
const CURRENT_STEP_BACKGROUND = 'var(--vscode-editor-findMatchHighlightBackground)';

export function nextLog(previous: StepLog | undefined, event: AnalysisProgress): StepLog | undefined {
  if (previous?.uri === event.uri && previous.version === event.version) {
    if (event.run < previous.run) return previous;
    if (event.run === previous.run) return { ...previous, current: Math.max(previous.current, event.completed) };
  }
  return event.steps?.length ? { uri: event.uri, version: event.version, run: event.run, steps: event.steps, current: event.completed } : undefined;
}

export function completeLog(log: StepLog): StepLog {
  return { ...log, current: log.steps.length };
}

function escapeMarkdown(value: string): string {
  return value.replace(/[\\`*_{}[\]()#+\-.!|<>]/g, character => `\\${character}`);
}

export interface TooltipInput {
  filename: string;
  language: string;
  state: string;
  detail: string;
  log?: StepLog;
  commands: { toggle: string; refresh: string; coverage: string };
  enabled: boolean;
}

export function statusTooltip({ filename, language, state, detail, log, commands, enabled }: TooltipInput): string {
  const lines = [`**${FOOTER_LABEL}** · ${escapeMarkdown(filename)} (${escapeMarkdown(language)}) · ${escapeMarkdown(state)}`];
  if (detail) lines.push('', escapeMarkdown(detail));
  if (log && enabled) {
    const done = Math.min(log.current, log.steps.length);
    lines.push('', `**Steps** ${done}/${log.steps.length}`, '', '| | Step |', '| --- | --- |');
    log.steps.forEach((step, index) => {
      const name = escapeMarkdown(step);
      if (index < log.current) lines.push(`| ${STEP_ICON.done} | ${name} |`);
      else if (index === log.current) lines.push(`| ${STEP_ICON.current} | <span style="background-color:${CURRENT_STEP_BACKGROUND};">${name}</span> |`);
      else lines.push(`| ${STEP_ICON.pending} | ${name} |`);
    });
  }
  lines.push('', '---', '', [
    `[${enabled ? 'Disable' : 'Enable'}](command:${commands.toggle})`,
    ...(enabled ? [`[Refresh](command:${commands.refresh})`] : []),
    `[Rule coverage](command:${commands.coverage})`
  ].join(' · '));
  return lines.join('\n');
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
