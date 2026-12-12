export interface SetupStatusResponse {
  controller_id: string;
  controller_state: string;
  wifi_ssid: string | null;
  server_name: string;
  local_domain: string;
  timezone: string;
  locale: string;
  setup_completed: boolean;
  requires_claim_token: boolean;
}

export interface WifiServerProbeResult {
  found: boolean;
  baseUrl?: string;
  status?: SetupStatusResponse;
}

export const DEFAULT_CANDIDATE_URLS = [
  'http://127.0.0.1:18082',
  'http://bitxu.local:8080',
];

export function normalizeBaseUrl(raw: string): string {
  return raw.trim().replace(/\/+$/, '');
}

export function buildCandidateUrls(savedUrl?: string | null, preferredUrl?: string | null): string[] {
  const ordered = [preferredUrl, savedUrl, ...DEFAULT_CANDIDATE_URLS].filter(
    (u): u is string => Boolean(u && u.trim()),
  );
  const seen = new Set<string>();
  const out: string[] = [];
  for (const url of ordered) {
    const clean = normalizeBaseUrl(url);
    if (!seen.has(clean)) {
      seen.add(clean);
      out.push(clean);
    }
  }
  return out;
}

async function fetchWithTimeout(url: string, timeoutMs: number): Promise<Response> {
  const controller = typeof AbortController !== 'undefined' ? new AbortController() : null;
  const timer = controller ? setTimeout(() => controller.abort(), timeoutMs) : null;
  try {
    return await fetch(url, {
      method: 'GET',
      headers: { Accept: 'application/json' },
      signal: controller?.signal,
    });
  } finally {
    if (timer) clearTimeout(timer);
  }
}

export async function probeControllerSetupStatus(
  baseUrl: string,
  timeoutMs = 1800,
): Promise<SetupStatusResponse | null> {
  try {
    const resp = await fetchWithTimeout(`${normalizeBaseUrl(baseUrl)}/api/setup/status`, timeoutMs);
    if (!resp.ok) {
      return null;
    }
    const data = (await resp.json()) as SetupStatusResponse;
    if (data && data.controller_state === 'READY') {
      return data;
    }
    return null;
  } catch {
    return null;
  }
}

export async function discoverServerOnWifi(
  candidateUrls: string[],
  timeoutMs = 1500,
): Promise<WifiServerProbeResult> {
  for (const url of candidateUrls) {
    const status = await probeControllerSetupStatus(url, timeoutMs);
    if (status) {
      return { found: true, baseUrl: normalizeBaseUrl(url), status };
    }
  }
  return { found: false };
}
