const defaults = { tags: [] as string[] };
export function options() {
  return { ...defaults, tags: [...defaults.tags] };
}
