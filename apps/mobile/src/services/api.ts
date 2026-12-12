import { normalizeBaseUrl } from './discovery';

export interface InstanceInfoResponse {
  instance_id: string;
  controller_id: string;
  server_name: string;
  local_domain: string;
  setup_completed: boolean;
  profile: string;
  dns_domain: string;
  ble_enabled: boolean;
  controller_state: string;
  deploy_backend: string;
  identity_backend: string;
  standalone: boolean;
}

export interface ClusterStatusResponse {
  controller_id: string;
  controller_state: string;
  wifi_ssid: string | null;
  dns_domain: string;
  deploy_backend: string;
  identity_backend: string;
  summary: {
    nodes_total: number;
    total_cpu_cores: number;
    total_ram_mb: number;
    total_disk_gb: number;
    modules_installed: number;
    workloads_active: number;
  };
  modules: Array<{
    manifest: { id: string; name: string; version: string };
    target_node_id: string;
    setup_wizard_url: string | null;
  }>;
}

export interface ClusterHealthAlert {
  severity: string;
  code: string;
  node_id?: string;
  message: string;
}

export interface ClusterHealthResponse {
  status: string;
  controller_state: string;
  pending_nodes: number;
  alerts: ClusterHealthAlert[];
}

export interface ManagedNodeItem {
  inventory: {
    node_id: string;
    hostname: string;
    role: string;
    arch: string;
    cpu_cores: number;
    ram_mb: number;
    disk_gb: number;
  };
  state: string;
  bundled_module?: { id: string; name: string; version: string } | null;
  health_status: string;
  last_health_error?: string | null;
}

export interface BitxuUserItem {
  id: string;
  username: string;
  email: string;
  display_name: string;
  role: string;
}

export interface DnsRecordItem {
  fqdn: string;
  ip: string;
  module_id: string;
  service_name: string;
  port: number;
  tls: boolean;
}

export interface AuditResponse {
  controller_id: string;
  node_id: string;
  report: {
    valid: boolean;
    chain_intact: boolean;
    total_events: number;
    head_hash: string;
  };
}

export interface SovereigntyMatrixResponse {
  instance_id: string;
  entities: Array<{
    microapp_slug: string;
    ambit_id: string;
    mode: string;
    active_master: string;
    master_instance_id: string;
  }>;
}

export interface TlsStatusResponse {
  ca_subject: string;
  leaf_domains: string[];
  fingerprint_sha256: string;
}

export interface LlmProviderItem {
  id: string;
  name: string;
  kind: 'local_cluster' | 'cloud_zero_retention' | 'cloud_standard';
  model: string;
  endpoint: string;
  api_key_masked: string;
  zero_retention: boolean;
  priority: number;
  enabled: boolean;
}

export interface AgentConnectorItem {
  id: string;
  kind: string;
  status: string;
  endpoint: string;
  has_auth_token?: boolean;
}

export interface AgentTurnResponse {
  reply: string;
  tts_ready_text: string;
  provider_used: string;
  model: string;
  zero_retention: boolean;
  language: string;
  connectors_used: string[];
  connectors_executed?: string[];
}

export interface MediaItemRecord {
  id: string;
  title: string;
  category: string;
  owner_user: string;
  legal_source: string;
}

export interface SubscriptionSourceRecord {
  id: string;
  title: string;
  kind: string;
  feed_url: string;
  downloaded_items: Array<{ id: string; title: string; summary: string; local_path: string }>;
}

export class ApiError extends Error {
  readonly status: number;

  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

async function requestJson<T>(
  url: string,
  authToken: string | null,
  init?: RequestInit,
): Promise<T> {
  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
    Accept: 'application/json',
    ...((init?.headers as Record<string, string>) ?? {}),
  };
  if (authToken) {
    headers.Authorization = `Bearer ${authToken}`;
  }

  const resp = await fetch(url, {
    ...init,
    headers,
  });
  if (resp.status === 204) {
    return undefined as T;
  }
  const text = await resp.text();
  const data = text ? JSON.parse(text) : null;
  if (!resp.ok) {
    const msg =
      (data && (data.error || data.message)) ||
      `HTTP ${resp.status}`;
    throw new ApiError(resp.status, msg);
  }
  return data as T;
}

export class BitxuControllerClient {
  private readonly baseUrl: string;
  private authToken: string | null;

  constructor(baseUrl: string, authToken: string | null = null) {
    this.baseUrl = normalizeBaseUrl(baseUrl);
    this.authToken = authToken;
  }

  setAuthToken(token: string | null): void {
    this.authToken = token;
  }

  getCaCertUrl(): string {
    return `${this.baseUrl}/api/tls/ca.crt`;
  }

  private call<T>(path: string, init?: RequestInit): Promise<T> {
    return requestJson<T>(`${this.baseUrl}${path}`, this.authToken, init);
  }

  login(username: string, password: string): Promise<{ token: string; user: BitxuUserItem }> {
    return this.call('/api/auth/login', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    });
  }

  getTlsStatus(): Promise<TlsStatusResponse> {
    return this.call('/api/tls/status');
  }

  getInstanceInfo(): Promise<InstanceInfoResponse> {
    return this.call('/api/instance');
  }

  getClusterStatus(): Promise<ClusterStatusResponse> {
    return this.call('/api/cluster/status');
  }

  getClusterHealth(): Promise<ClusterHealthResponse> {
    return this.call('/api/cluster/health');
  }

  listNodes(): Promise<{ nodes: ManagedNodeItem[] }> {
    return this.call('/api/nodes');
  }

  approveNode(nodeId: string): Promise<Record<string, unknown>> {
    return this.call(`/api/nodes/${encodeURIComponent(nodeId)}/approve`, {
      method: 'POST',
    });
  }

  checkAllNodesHealth(): Promise<Record<string, unknown>> {
    return this.call('/api/nodes/health-check', { method: 'POST' });
  }

  checkNodeHealth(nodeId: string): Promise<Record<string, unknown>> {
    return this.call(`/api/nodes/${encodeURIComponent(nodeId)}/health-check`, {
      method: 'POST',
    });
  }

  shutdownNode(nodeId: string): Promise<Record<string, unknown>> {
    return this.call(`/api/nodes/${encodeURIComponent(nodeId)}/shutdown`, {
      method: 'POST',
    });
  }

  listUsers(): Promise<{ backend: string; users: BitxuUserItem[] }> {
    return this.call('/api/users');
  }

  createUser(input: {
    username: string;
    email: string;
    display_name: string;
    role: 'admin' | 'member';
    password?: string;
  }): Promise<{ user: BitxuUserItem }> {
    return this.call('/api/users', {
      method: 'POST',
      body: JSON.stringify(input),
    });
  }

  deleteUser(id: string): Promise<void> {
    return this.call(`/api/users/${encodeURIComponent(id)}`, {
      method: 'DELETE',
    });
  }

  listDnsRecords(): Promise<{ dns_domain: string; records: DnsRecordItem[] }> {
    return this.call('/api/dns/records');
  }

  getPairingAudit(): Promise<AuditResponse> {
    return this.call('/api/audit/pairing');
  }

  getSovereigntyMatrix(): Promise<SovereigntyMatrixResponse> {
    return this.call('/api/sovereignty/matrix');
  }

  listPeers(): Promise<{ standalone: boolean; peers: Array<{ instance_id: string; profile: string; endpoint: string }> }> {
    return this.call('/api/peers');
  }

  listLlmProviders(): Promise<{ providers: LlmProviderItem[] }> {
    return this.call('/api/llm/providers');
  }

  addLlmProvider(input: {
    id: string;
    name: string;
    kind: 'local_cluster' | 'cloud_zero_retention' | 'cloud_standard';
    model: string;
    endpoint: string;
    api_key: string;
    priority?: number;
  }): Promise<{ provider: LlmProviderItem }> {
    return this.call('/api/llm/providers', {
      method: 'POST',
      body: JSON.stringify(input),
    });
  }

  deleteLlmProvider(id: string): Promise<void> {
    return this.call(`/api/llm/providers/${encodeURIComponent(id)}`, { method: 'DELETE' });
  }

  listAgentConnectors(): Promise<{ connectors: AgentConnectorItem[] }> {
    return this.call('/api/agent/connectors');
  }

  invokeConnector(id: string, args: Record<string, unknown>): Promise<{ result: unknown }> {
    return this.call(`/api/agent/connectors/${encodeURIComponent(id)}/invoke`, {
      method: 'POST',
      body: JSON.stringify(args),
    });
  }

  agentChat(message: string, language = 'ca'): Promise<AgentTurnResponse> {
    return this.call('/api/agent/chat', {
      method: 'POST',
      body: JSON.stringify({ message, language, use_live_connectors: true }),
    });
  }

  agentVoiceTurn(transcript: string, language = 'ca'): Promise<AgentTurnResponse> {
    return this.call('/api/agent/voice-turn', {
      method: 'POST',
      body: JSON.stringify({ transcript, language, use_live_connectors: true }),
    });
  }

  listMedia(): Promise<{ items: MediaItemRecord[] }> {
    return this.call('/api/media/items');
  }

  listSubscriptions(): Promise<{ subscriptions: SubscriptionSourceRecord[] }> {
    return this.call('/api/subscriptions');
  }

  downloadSubscription(id: string): Promise<Record<string, unknown>> {
    return this.call(`/api/subscriptions/${encodeURIComponent(id)}/download`, { method: 'POST' });
  }

  getOAuthDiscovery(): Promise<{ issuer: string; token_endpoint: string; scopes_supported: string[] }> {
    return this.call('/.well-known/oauth-authorization-server');
  }

  resetDemo(): Promise<void> {
    return this.call('/sim/reset', { method: 'POST' });
  }
}
