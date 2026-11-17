const KEY = "forta_token";

export function getToken(): string {
  try {
    return sessionStorage.getItem(KEY) ?? "";
  } catch {
    return "";
  }
}

export function setToken(value: string) {
  try {
    if (value) sessionStorage.setItem(KEY, value);
    else sessionStorage.removeItem(KEY);
  } catch {
    // storage blocked
  }
}

// called on every 401
let onDenied: () => void = () => undefined;
export function setDeniedHandler(handler: () => void) {
  onDenied = handler;
}

function headers(): Record<string, string> {
  const result: Record<string, string> = { "content-type": "application/json" };
  const token = getToken();
  if (token) result.authorization = "Bearer " + token;
  return result;
}

export async function api<T>(path: string, options: RequestInit = {}): Promise<T> {
  const response = await fetch(path, { ...options, headers: { ...headers(), ...(options.headers ?? {}) } });
  if (response.status === 401) {
    onDenied();
  }
  if (!response.ok) {
    const text = await response.text();
    throw new Error(text || response.statusText);
  }
  // 201 and 204 have no body
  const text = await response.text();
  return (text ? JSON.parse(text) : undefined) as T;
}

export function send<T = void>(method: string, path: string, body?: unknown): Promise<T> {
  return api<T>(path, { method, body: body === undefined ? undefined : JSON.stringify(body) });
}

// file download with token
export async function downloadFile(path: string, name: string) {
  const response = await fetch(path, { headers: headers() });
  if (!response.ok) throw new Error(await response.text());
  const url = URL.createObjectURL(await response.blob());
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  URL.revokeObjectURL(url);
}
