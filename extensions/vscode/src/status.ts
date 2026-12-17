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

export type NoiseLevel = 'compounds' | 'impure' | 'all';
export type LensView = 'all' | 'compound-defects' | 'mutated-state' | 'unstructured-state' | 'shared-state';

export const NOISE_LABELS: Record<NoiseLevel, string> = {
  compounds: 'Compounds & Intersections',
  impure: 'Observable State (Impure / Unknown / Async)',
  all: 'All Signals (Verbose)'
};

export const LENS_LABELS: Record<LensView, string> = {
  all: 'All Families',
  'compound-defects': 'Compounds Only (Gold)',
  'mutated-state': 'Mutated State (Green)',
  'unstructured-state': 'Unstructured State (Blue)',
  'shared-state': 'Shared State (Red)'
};

export type PickerItem = QuickPickItem & {
  action?: { kind: 'toggle' } | { kind: 'noiseLevel'; value: NoiseLevel } | { kind: 'lensView'; value: LensView };
};

export interface TooltipInput {
  filename: string;
  language: string;
  state: string;
  detail: string;
  log?: StepLog;
  commands: { toggle: string; refresh: string; coverage: string };
  enabled: boolean;
  noiseLevel?: NoiseLevel;
  lensView?: LensView;
}

export function footerText(noiseLevel: NoiseLevel = 'compounds', lensView: LensView = 'all'): string {
  const parts: string[] = [];
  if (lensView !== 'all') {
    const short: Record<Exclude<LensView, 'all'>, string> = {
      'compound-defects': 'Compounds',
      'mutated-state': 'Mutated',
      'unstructured-state': 'Unstructured',
      'shared-state': 'Shared'
    };
    parts.push(short[lensView]);
  }
  if (noiseLevel === 'impure') parts.push('Impure');
  else if (noiseLevel === 'all') parts.push('All');
  return parts.length ? `${FOOTER_LABEL} · ${parts.join(' / ')}` : FOOTER_LABEL;
}

export function statusTooltip({ filename, language, state, detail, log, commands, enabled, noiseLevel, lensView }: TooltipInput): string {
  const lines = [`**${FOOTER_LABEL}** · ${escapeMarkdown(filename)} (${escapeMarkdown(language)}) · ${escapeMarkdown(state)}`];
  if (noiseLevel || lensView) {
    lines.push('', `View: ${escapeMarkdown(NOISE_LABELS[noiseLevel ?? 'compounds'])} · ${escapeMarkdown(LENS_LABELS[lensView ?? 'all'])}`);
  }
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

const PICKER_KEY = Symbol('stateLensPickerKey');

export function updatePicker(picker: QuickPick<PickerItem>, filename: string, language: string,
  enabled: boolean, state: string, detail: string, noiseLevel: NoiseLevel = 'compounds', lensView: LensView = 'all'): void {
  picker.title = `${FOOTER_LABEL} · ${filename} (${language}) · ${state}`;
  picker.placeholder = detail || 'Language controls';
  const key = `${enabled}:${language}:${noiseLevel}:${lensView}`;
  const tagged = picker as QuickPick<PickerItem> & { [PICKER_KEY]?: string };
  if (tagged[PICKER_KEY] === key) return;
  tagged[PICKER_KEY] = key;
  const action = `${enabled ? 'Disable' : 'Enable'} for ${language}`;
  const mark = (active: boolean, label: string) => active ? `$(check) ${label}` : `$(circle-outline) ${label}`;
  picker.items = [
    { label: action, alwaysShow: true, action: { kind: 'toggle' } },
    { label: 'Noise Level', kind: -1 as QuickPickItem['kind'] },
    { label: mark(noiseLevel === 'compounds', NOISE_LABELS.compounds), description: 'Default · highest value', alwaysShow: true, action: { kind: 'noiseLevel', value: 'compounds' } },
    { label: mark(noiseLevel === 'impure', NOISE_LABELS.impure), description: 'Observable state actions', alwaysShow: true, action: { kind: 'noiseLevel', value: 'impure' } },
    { label: mark(noiseLevel === 'all', NOISE_LABELS.all), description: 'Includes local let/var signals', alwaysShow: true, action: { kind: 'noiseLevel', value: 'all' } },
    { label: 'State Family Lens', kind: -1 as QuickPickItem['kind'] },
    { label: mark(lensView === 'all', LENS_LABELS.all), alwaysShow: true, action: { kind: 'lensView', value: 'all' } },
    { label: mark(lensView === 'compound-defects', LENS_LABELS['compound-defects']), alwaysShow: true, action: { kind: 'lensView', value: 'compound-defects' } },
    { label: mark(lensView === 'mutated-state', LENS_LABELS['mutated-state']), alwaysShow: true, action: { kind: 'lensView', value: 'mutated-state' } },
    { label: mark(lensView === 'unstructured-state', LENS_LABELS['unstructured-state']), alwaysShow: true, action: { kind: 'lensView', value: 'unstructured-state' } },
    { label: mark(lensView === 'shared-state', LENS_LABELS['shared-state']), alwaysShow: true, action: { kind: 'lensView', value: 'shared-state' } }
  ];
}
