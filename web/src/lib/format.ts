export function money(value: number | string): string {
  return new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 }).format(Number(value));
}

export function day(value: string | null | undefined): string {
  return value ? String(value).slice(0, 10) : "";
}

export function query(params: Record<string, string>): string {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value) search.set(key, value);
  }
  const text = search.toString();
  return text ? "?" + text : "";
}
