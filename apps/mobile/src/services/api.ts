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

export interface PodStatusItem {
  name: string;
  namespace: string;
  layer: string;
  module_id?: string | null;
  node_id: string;
  phase: string;
  ready: boolean;
  restarts: number;
  cpu_millicores: number;
  memory_mb: number;
  containers: string[];
}

export interface NodeMetricsItem {
  node_id: string;
  hostname: string;
  role: string;
  arch: string;
  state: string;
  health_status: string;
  cpu_cores: number;
  cpu_usage_percent: number;
  ram_total_mb: number;
  ram_used_mb: number;
  disk_total_gb: number;
  disk_used_gb: number;
  disk_available_gb: number;
  cpu_temp_celsius?: number | null;
  pods_count: number;
  telemetry_source: string;
}

export interface NamespaceMetricsItem {
  namespace: string;
  layer: string;
  module_id?: string | null;
  module_name: string;
  pods_total: number;
  pods_running: number;
  cpu_millicores: number;
  memory_mb: number;
  disk_gb_requested: number;
  pods: PodStatusItem[];
}

export interface ClusterMetricsResponse {
  collected_at: string;
  controller_id: string;
  controller_state: string;
  logging: { engine: string; victorialogs_url?: string | null };
  cluster: {
    nodes_total: number;
    nodes_healthy: number;
    cpu_cores_total: number;
    cpu_usage_percent: number;
    ram_total_mb: number;
    ram_used_mb: number;
    ram_usage_percent: number;
    disk_total_gb: number;
    disk_used_gb: number;
    disk_usage_percent: number;
    pods_total: number;
    pods_running: number;
    namespaces_total: number;
    modules_installed: number;
  };
  nodes: NodeMetricsItem[];
  namespaces: NamespaceMetricsItem[];
  pods: PodStatusItem[];
}

export interface ClusterLogEntryItem {
  timestamp: string;
  namespace: string;
  pod: string;
  container: string;
  node: string;
  level: string;
  message: string;
  source: string;
}

export interface ClusterLogsResponse {
  backend: string;
  engine: string;
  total: number;
  logs: ClusterLogEntryItem[];
}

export interface InstalledAppItem {
  id: string;
  name: string;
  description: string;
  version: string;
  category?: string;
  namespace: string;
  target_node_id: string;
  app_url?: string | null;
  setup_wizard_url?: string | null;
  onboarding_completed?: boolean;
  onboarding_pod_active?: boolean;
  onboarding_sentinel_path?: string | null;
  ephemeral_onboarding_pod?: boolean;
  pods_total: number;
  pods_running: number;
  cpu_millicores: number;
  memory_mb: number;
  disk_gb: number;
  filesystem_name?: string | null;
  backup_filesystems?: string[];
  provides_mcp: boolean;
}

export interface ModulePodSpecItem {
  name: string;
  role: string;
  image: string;
  repo_url: string;
  digest?: string | null;
  update_channel?: string | null;
}

export interface MarketplaceModuleItem {
  id: string;
  name: string;
  summary: string;
  description?: string | null;
  version: string;
  vendor: string;
  namespace: string;
  source: 'official' | 'github';
  github_repo?: string | null;
  stars: number;
  html_url?: string | null;
  repo_url: string;
  changelog_url: string;
  category?: string | null;
  placement: string;
  hardware_requirements: {
    min_cpu_cores: number;
    min_ram_mb: number;
    min_disk_gb: number;
  };
  pods: ModulePodSpecItem[];
  setup_wizard?: {
    enabled: boolean;
    path: string;
    ephemeral_pod?: boolean;
    subdomain?: string | null;
  };
  replaces: string[];
  provides_mcp?: boolean | null;
  installed: boolean;
  can_install: boolean;
  target_node_id?: string | null;
  blocked_reasons: string[];
}

export interface MarketplaceResponse {
  convention: {
    repo_prefix: string;
    github_topic: string;
    manifest_file: string;
    namespace_pattern: string;
  };
  last_github_sync?: string | null;
  total: number;
  items: MarketplaceModuleItem[];
}

export interface GithubSyncResponse {
  synced_at: string;
  query: string;
  discovered_count: number;
  rejected: Array<{ repo_full_name: string; reason: string }>;
}

export interface ModuleUpdateItem {
  module_id: string;
  name: string;
  namespace: string;
  current_version: string;
  latest_version: string;
  best_compatible_version?: string | null;
  update_available: boolean;
  can_apply_update: boolean;
  hardware_gate_allowed: boolean;
  blocked_reasons: string[];
  target_node_id: string;
  changelog_url: string;
  changelog_excerpt?: string | null;
  pods: ModulePodSpecItem[];
  checked_source: string;
}

export interface UpdatesCheckResponse {
  checked_at: string;
  total_installed: number;
  updates_available: number;
  compatible_updates: number;
  blocked_updates: number;
  modules: ModuleUpdateItem[];
}

export interface CatalogModuleItem {
  id: string;
  name: string;
  description: string;
  version: string;
  namespace: string;
  category?: string;
  replaces: string[];
  provides_mcp: boolean;
  hardware_requirements: {
    min_cpu_cores: number;
    min_ram_mb: number;
    min_disk_gb: number;
  };
  installed: boolean;
  can_install: boolean;
  target_node_id?: string | null;
  blocked_reasons: string[];
}

export interface CatalogPackItem {
  id: string;
  name: string;
  tagline: string;
  description: string;
  target_audience: string;
  replaces: string[];
  can_install: boolean;
  blocked_reasons: string[];
}

export type BackupTargetKind = 'local_dir' | 'custom_s3' | 'rack_s3' | 'bitxu_managed_s3' | 'peer_cluster';

export type BackupScope = 'local' | 'online' | 'mesh_peer';

export type MeshTunnelMode = 'wireguard_mesh' | 'outbound_relay' | 'direct_lan';

export interface DiskTargetMeta {
  disk_id: string;
  device_path: string;
  transport: string;
  model: string;
  capacity_bytes: number;
  shared_cluster_pool?: boolean;
  cluster_storage_class?: string | null;
}

export interface BackupTargetItem {
  id: string;
  name: string;
  kind: BackupTargetKind;
  scope: BackupScope;
  endpoint?: string | null;
  bucket?: string | null;
  region?: string | null;
  prefix: string;
  has_credentials: boolean;
  access_key_preview?: string | null;
  browser_url?: string | null;
  plan_id?: string | null;
  quota_bytes?: number | null;
  used_bytes?: number | null;
  subscription_status?: string | null;
  disk_meta?: DiskTargetMeta | null;
  created_at: string;
}

export interface MeshClusterPeerItem {
  peer_id: string;
  label: string;
  location: string;
  tunnel_mode: MeshTunnelMode;
  endpoint: string;
  wg_public_key?: string | null;
  relay_endpoint?: string | null;
  no_public_ports: boolean;
  has_mesh_token: boolean;
  discovered_backup_systems: Record<string, unknown>[];
  exposed_backup_system_id?: string | null;
  auto_replicate_apps: string[];
  auto_replicate_enabled: boolean;
  schedule_hours: number;
  status: string;
  last_synced_at?: string | null;
  last_error?: string | null;
  created_at: string;
}

export interface MultiClusterBlueprintResponse {
  architecture: string;
  controller_llm: {
    provider_id: string;
    bolt_active: boolean;
    model: string;
    openai_base_url: string;
    chat_completions_endpoint: string;
    models_endpoint: string;
    context_window?: number;
    memory_limit_mb?: number;
    kv_cache_type?: string;
    zero_retention: boolean;
    supports_tool_calling: boolean;
  };
  mcp_federation: {
    cluster_id: string;
    label?: string;
    location?: string;
    role: string;
    mcp_url: string;
    no_public_ports: boolean;
  }[];
  patron_agent_blueprint: Record<string, unknown>;
}

export interface RegisteredMcpToolItem {
  name: string;
  description: string;
  mutating: boolean;
  risk_level: string;
}

export interface RegisteredMcpServerItem {
  server_id: string;
  module_id?: string | null;
  name: string;
  namespace: string;
  kind: string;
  endpoint: string;
  has_auth_token: boolean;
  capabilities: string[];
  health_tool?: string | null;
  tools: RegisteredMcpToolItem[];
  status: string;
  source: string;
  registered_at: string;
  last_seen_at?: string | null;
  last_error?: string | null;
}

export interface McpAnnouncementItem {
  event_id: string;
  server_id: string;
  name: string;
  action: string;
  tools_count: number;
  summary: string;
  timestamp: string;
}

export interface McpRegistryResponse {
  servers: RegisteredMcpServerItem[];
  announcements: McpAnnouncementItem[];
  total_tools: number;
}

export interface AgentRunResponse {
  reply: string;
  mode: string;
  provider_used: string;
  model: string;
  steps: number;
  tool_trace: {
    step: number;
    server_id: string;
    tool_name: string;
    status: string;
  }[];
  pending_approvals: {
    id?: string;
    server_id: string;
    tool_name: string;
    risk_level: string;
    reason: string;
  }[];
  servers_consulted: string[];
}

export interface AgentApprovalItem {
  id: string;
  status: 'pending' | 'approved' | 'rejected' | 'expired';
  server_id: string;
  tool_name: string;
  risk_level: string;
  arguments: Record<string, unknown>;
  reason: string;
  source_channel: string;
  scope: string;
  created_at: string;
  expires_at: string;
  decided_at?: string | null;
  decision_note?: string | null;
  execution_result?: Record<string, unknown> | null;
}

export type AgentFileZone = 'inbox' | 'scratch' | 'shared';

export interface AgentFileEntry {
  scope: string;
  zone: AgentFileZone;
  path: string;
  key: string;
  size_bytes: number;
  sha256: string;
  mime_type: string;
  modified_at: string;
}

export interface AgentFilesListResponse {
  backend: string;
  scope: string;
  zones: AgentFileZone[];
  files: AgentFileEntry[];
}

export interface AgentFileReadResponse {
  backend: string;
  file: AgentFileEntry;
  content_text?: string | null;
  content_base64?: string | null;
}

export interface AgentShareLinkResponse {
  token: string;
  url: string;
  expires_at: string;
}

export interface AgentTriggerItem {
  id: string;
  name: string;
  kind: 'schedule' | 'event';
  event_type?: string | null;
  interval_secs?: number | null;
  scope: string;
  instruction: string;
  max_steps: number;
  max_tokens: number;
  cooldown_secs: number;
  enabled: boolean;
  fire_count: number;
}

export interface GlobalSearchHit {
  id: string;
  score?: number;
  fields: {
    title?: string;
    content?: string;
    module_id?: string;
    kind?: string;
    scope?: string;
    zone?: string;
    path?: string;
  };
}

export interface GlobalSearchResponse {
  engine: 'llull' | 'local_fallback' | 'bolt_rag';
  rag_engine?: 'bolt_rag';
  mode?: 'hybrid' | 'lexical' | 'semantic';
  bolt_only?: boolean;
  lexical_hits_count?: number;
  semantic_hits_count?: number;
  index: string;
  query: string;
  total_hits: number;
  hits: GlobalSearchHit[];
}

export interface RagCitation {
  ref: number;
  id: string;
  title?: string;
  module_id?: string;
  snippet: string;
  score?: number;
  matched_by?: string[];
}

export interface RagQueryResponse {
  question: string;
  index: string;
  mode: string;
  answer: string;
  bolt_only: boolean;
  provider_id: string;
  model: string;
  citations: RagCitation[];
}

export interface RagStatusResponse {
  bolt_only: boolean;
  bolt_provider: string | null;
  bolt_model: string | null;
  embed_model: string;
  rag_chunks: number;
  rag_docs: number;
  vector_store: string;
  default_index: string;
}

export interface SearchIndexRow {
  index: string;
  name?: string;
  description?: string;
  component_kind?: string;
  component_id?: string;
  module_id?: string | null;
  node_id?: string | null;
  status?: string;
  documents_indexed?: number;
  llull_docs: number | null;
  local_docs: number;
  rag_docs: number;
  rag_chunks: number;
  total_bytes?: number;
  last_indexed_at?: string | null;
  sample_docs?: { id: string; title: string; kind: string; scope: string }[];
}

export interface IndexCatalogResponse {
  default_index: string;
  catalog_meta_index: string;
  pipeline: string;
  bolt_only: boolean;
  total_indices: number;
  total_documents: number;
  total_rag_chunks: number;
  total_bytes: number;
  indices: SearchIndexRow[];
}

export type StoragePolicy =
  | 'auto'
  | 'prefer_advanced_s3'
  | 'local_primary_s3_backup'
  | 'local_only';

export interface StorageProviderInfo {
  id: string;
  name: string;
  tier: 'advanced_s3_synced' | 'cluster_pool' | 'generic_local';
  priority: number;
  storage_class: string;
  posix_mountable: boolean;
  s3_synced: boolean;
  indexed_in_catalog: boolean;
  catalog_index?: string | null;
  backup_target_id?: string | null;
  endpoint?: string | null;
  bucket?: string | null;
  capacity_gb?: number | null;
  overrides_generic: boolean;
  active: boolean;
}

export interface ResolvedVolumeBinding {
  volume_name: string;
  mount_path: string;
  filesystem_name: string;
  declared_storage_class: string;
  declared_policy: StoragePolicy;
  resolved_provider_id: string;
  resolved_tier: string;
  resolved_storage_class: string;
  overrode_generic: boolean;
  backup_sync_target_id?: string | null;
  backup_sync_target_kind?: string | null;
  backup_sync_s3_enabled: boolean;
  s3_endpoint?: string | null;
  s3_bucket?: string | null;
  catalog_index?: string | null;
  reason: string;
}

export interface ResolvedModuleStorage {
  module_id: string;
  volumes: ResolvedVolumeBinding[];
  primary_provider_id?: string | null;
  primary_storage_class?: string | null;
  backup_target_id?: string | null;
  backup_policy_applied: boolean;
  s3_network_authorized: boolean;
  resolved_at: string;
}

export interface PqcPublicBundle {
  instance_id: string;
  algorithm_suite: string;
  kem_algorithm: string;
  sig_algorithm: string;
  nist_level: number;
  classical_pk_required: boolean;
  kem_ek_b64: string;
  sign_pk_b64: string;
  fingerprint_sha256: string;
  created_at: string;
}

export interface PqcSecurityStatusResponse {
  pqc_enabled: boolean;
  algorithm_suite: string;
  kem_algorithm: string;
  sig_algorithm: string;
  nist_level: number;
  classical_pk_required: boolean;
  edge_tls_curve: string;
  psk_rotation_secs: number;
  zero_open_local_ports: boolean;
  active_tunnels: number;
  public_bundle: PqcPublicBundle;
}

export interface TenantTunnelRecord {
  tunnel_id: string;
  tenant_fqdn: string;
  vps_endpoint: string;
  peer_control_url?: string | null;
  role: string;
  tunnel_ip: string;
  open_local_ports: number;
  lan_access_blocked: boolean;
  exposed_apps: string[];
  crypto_suite: string;
  kem_algorithm: string;
  sig_algorithm: string;
  nist_level: number;
  epoch: number;
  psk_rotation_secs: number;
  local_fingerprint: string;
  peer_fingerprint: string;
  session_fingerprint: string;
  status: string;
  wg_config_preview: string;
  traefik_route_preview: string;
  created_at: string;
  last_rotated_at: string;
}

export interface AgentDiagnoseResponse {
  status: string;
  summary: string;
  findings: { severity: string; scope: string; message: string }[];
  module_mcps_checked: Record<string, unknown>[];
}

export type BackupPeriodicity = 'hourly' | 'daily' | 'weekly' | 'custom';

export interface AppBackupPolicyItem {
  module_id: string;
  app_name: string;
  filesystem_name: string;
  enabled: boolean;
  target_id: string;
  replica_target_ids?: string[];
  auto_replicate?: boolean;
  periodicity: BackupPeriodicity;
  schedule_hours: number;
  retention: {
    keep_daily: number;
    keep_weekly: number;
    keep_monthly: number;
  };
  last_run_at?: string | null;
  last_status?: string | null;
  last_error?: string | null;
  last_backup_id?: string | null;
  last_object_key?: string | null;
  last_size_bytes?: number | null;
}

export interface BackupRunRecordItem {
  backup_id: string;
  module_id: string;
  filesystem_name: string;
  target_id: string;
  object_key: string;
  created_at: string;
  size_bytes: number;
  ciphertext_sha256: string;
  pruned_count: number;
  replicated_to?: string[];
  target_used_bytes?: number | null;
  target_quota_bytes?: number | null;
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

  getClusterMetrics(): Promise<ClusterMetricsResponse> {
    return this.call('/api/cluster/metrics');
  }

  queryClusterLogs(filters?: {
    namespace?: string;
    pod?: string;
    level?: string;
    q?: string;
    limit?: number;
  }): Promise<ClusterLogsResponse> {
    const params = new URLSearchParams();
    if (filters?.namespace) params.set('namespace', filters.namespace);
    if (filters?.pod) params.set('pod', filters.pod);
    if (filters?.level && filters.level !== 'ALL') params.set('level', filters.level);
    if (filters?.q) params.set('q', filters.q);
    if (filters?.limit) params.set('limit', String(filters.limit));
    const qs = params.toString();
    return this.call(`/api/cluster/logs${qs ? `?${qs}` : ''}`);
  }

  listInstalledApps(): Promise<{ total: number; apps: InstalledAppItem[] }> {
    return this.call('/api/apps');
  }

  getCatalog(): Promise<{ modules: CatalogModuleItem[]; packs: CatalogPackItem[] }> {
    return this.call('/api/catalog');
  }

  installModule(moduleId: string): Promise<Record<string, unknown>> {
    return this.call('/api/modules/install', {
      method: 'POST',
      body: JSON.stringify({ module_id: moduleId }),
    });
  }

  completeModuleOnboarding(
    moduleId: string,
    configSummary?: Record<string, unknown>
  ): Promise<Record<string, unknown>> {
    return this.call(`/api/modules/${encodeURIComponent(moduleId)}/onboarding/complete`, {
      method: 'POST',
      body: JSON.stringify(configSummary ? { config_summary: configSummary } : {}),
    });
  }

  uninstallModule(moduleId: string): Promise<Record<string, unknown>> {
    return this.call(`/api/modules/${encodeURIComponent(moduleId)}`, {
      method: 'DELETE',
    });
  }

  getMarketplace(filters?: {
    q?: string;
    category?: string;
    source?: string;
  }): Promise<MarketplaceResponse> {
    const params = new URLSearchParams();
    if (filters?.q) params.set('q', filters.q);
    if (filters?.category && filters.category !== 'all') params.set('category', filters.category);
    if (filters?.source && filters.source !== 'all') params.set('source', filters.source);
    const qs = params.toString();
    return this.call(`/api/marketplace${qs ? `?${qs}` : ''}`);
  }

  syncGithubMarketplace(): Promise<GithubSyncResponse> {
    return this.call('/api/marketplace/sync', { method: 'POST' });
  }

  importGithubRepo(repo: string, branch?: string): Promise<Record<string, unknown>> {
    return this.call('/api/marketplace/import-repo', {
      method: 'POST',
      body: JSON.stringify({ repo, branch }),
    });
  }

  checkModuleUpdates(): Promise<UpdatesCheckResponse> {
    return this.call('/api/updates/check');
  }

  applyModuleUpdate(moduleId: string, targetVersion?: string): Promise<Record<string, unknown>> {
    return this.call(`/api/updates/${encodeURIComponent(moduleId)}/apply`, {
      method: 'POST',
      body: JSON.stringify(targetVersion ? { target_version: targetVersion } : {}),
    });
  }

  getOAuthDiscovery(): Promise<{ issuer: string; token_endpoint: string; scopes_supported: string[] }> {
    return this.call('/.well-known/oauth-authorization-server');
  }

  listBackupTargets(): Promise<{ targets: BackupTargetItem[]; systems?: BackupTargetItem[] }> {
    return this.call('/api/backups/targets');
  }

  syncRackS3Disks(endpoint?: string): Promise<{ synced: BackupTargetItem[]; targets: BackupTargetItem[] }> {
    return this.call('/api/backups/rack-s3/sync-disks', {
      method: 'POST',
      body: JSON.stringify(endpoint ? { endpoint } : {}),
    });
  }

  createBackupTarget(input: {
    id?: string;
    name: string;
    kind: BackupTargetKind;
    scope?: BackupScope;
    endpoint?: string;
    bucket?: string;
    prefix?: string;
    access_key?: string;
    secret_key?: string;
    instance_token?: string;
  }): Promise<{ target: BackupTargetItem }> {
    return this.call('/api/backups/targets', {
      method: 'POST',
      body: JSON.stringify(input),
    });
  }

  deleteBackupTarget(id: string): Promise<{ deleted: boolean; id: string }> {
    return this.call(`/api/backups/targets/${encodeURIComponent(id)}`, {
      method: 'DELETE',
    });
  }

  refreshBackupTargetQuota(id: string): Promise<{ target: BackupTargetItem }> {
    return this.call(`/api/backups/targets/${encodeURIComponent(id)}/quota`);
  }

  listBackupPolicies(): Promise<{ policies: AppBackupPolicyItem[] }> {
    return this.call('/api/backups/policies');
  }

  upsertBackupPolicy(
    moduleId: string,
    body: {
      enabled: boolean;
      target_id: string;
      replica_target_ids?: string[];
      auto_replicate?: boolean;
      filesystem_name?: string;
      periodicity?: BackupPeriodicity;
      retention?: { keep_daily: number; keep_weekly: number; keep_monthly: number };
    }
  ): Promise<{ policy: AppBackupPolicyItem }> {
    return this.call(`/api/backups/policies/${encodeURIComponent(moduleId)}`, {
      method: 'PUT',
      body: JSON.stringify(body),
    });
  }

  runAppBackup(moduleId: string, passphrase: string): Promise<{ backup: BackupRunRecordItem }> {
    return this.call(`/api/backups/run/${encodeURIComponent(moduleId)}`, {
      method: 'POST',
      body: JSON.stringify({ passphrase }),
    });
  }

  listBackupHistory(): Promise<{ history: BackupRunRecordItem[] }> {
    return this.call('/api/backups/history');
  }

  createManagedBackupCheckout(targetId: string, planId: string): Promise<{ checkout_url?: string; plan_id?: string }> {
    return this.call('/api/backups/managed/checkout', {
      method: 'POST',
      body: JSON.stringify({ target_id: targetId, plan_id: planId }),
    });
  }

  listMeshClusters(): Promise<{ clusters: MeshClusterPeerItem[] }> {
    return this.call('/api/mesh/clusters');
  }

  upsertMeshCluster(input: {
    peer_id?: string;
    label: string;
    location: string;
    tunnel_mode: MeshTunnelMode;
    endpoint: string;
    wg_public_key?: string;
    relay_endpoint?: string;
    mesh_token?: string;
    auto_discover_backups?: boolean;
    auto_replicate_apps?: string[];
  }): Promise<{ cluster: MeshClusterPeerItem }> {
    return this.call('/api/mesh/clusters', {
      method: 'POST',
      body: JSON.stringify(input),
    });
  }

  deleteMeshCluster(peerId: string): Promise<{ deleted: boolean; peer_id: string }> {
    return this.call(`/api/mesh/clusters/${encodeURIComponent(peerId)}`, {
      method: 'DELETE',
    });
  }

  discoverMeshClusterBackups(peerId: string): Promise<{ cluster: MeshClusterPeerItem }> {
    return this.call(`/api/mesh/clusters/${encodeURIComponent(peerId)}/discover-backups`, {
      method: 'POST',
      body: JSON.stringify({}),
    });
  }

  setMeshClusterReplication(
    peerId: string,
    body: { apps: string[]; auto_replicate_enabled?: boolean; schedule_hours?: number },
  ): Promise<{ cluster: MeshClusterPeerItem }> {
    return this.call(`/api/mesh/clusters/${encodeURIComponent(peerId)}/replication`, {
      method: 'PUT',
      body: JSON.stringify(body),
    });
  }

  replicateMeshNow(body: { peer_id?: string; passphrase: string; apps?: string[] }): Promise<{ replicated_runs: BackupRunRecordItem[] }> {
    return this.call('/api/mesh/replicate-now', {
      method: 'POST',
      body: JSON.stringify(body),
    });
  }

  activateBoltPreset(variant: 'e4b' | '74b-a9b' = 'e4b'): Promise<{ provider: LlmProviderItem; openai_endpoints: { chat_completions: string; models: string } }> {
    return this.call('/api/llm/providers/bolt-preset', {
      method: 'POST',
      body: JSON.stringify({ variant }),
    });
  }

  getMultiClusterBlueprint(): Promise<MultiClusterBlueprintResponse> {
    return this.call('/api/agent/multi-cluster-blueprint');
  }

  getAgentMcpRegistry(): Promise<McpRegistryResponse> {
    return this.call('/api/agent/mcp-registry');
  }

  announceMcpServer(input: {
    module_id: string;
    name: string;
    namespace?: string;
    mcp_url: string;
    capabilities?: string[];
    health_tool?: string;
    simulated?: boolean;
  }): Promise<{ server: RegisteredMcpServerItem; announcement: McpAnnouncementItem; agent_acknowledged: boolean }> {
    return this.call('/api/agent/mcp/announce', {
      method: 'POST',
      body: JSON.stringify(input),
    });
  }

  simulatePairMcp(input: {
    module_id?: string;
    name?: string;
    capabilities?: string[];
  }): Promise<{ server: RegisteredMcpServerItem; announcement: McpAnnouncementItem; agent_acknowledged: boolean }> {
    return this.call('/api/agent/mcp/simulate-pair', {
      method: 'POST',
      body: JSON.stringify(input),
    });
  }

  discoverMcpServer(serverId: string): Promise<{ server: RegisteredMcpServerItem }> {
    return this.call(`/api/agent/mcp-registry/${encodeURIComponent(serverId)}/discover`, {
      method: 'POST',
      body: JSON.stringify({}),
    });
  }

  unregisterMcpServer(serverId: string): Promise<{ deleted: boolean; server_id: string }> {
    return this.call(`/api/agent/mcp-registry/${encodeURIComponent(serverId)}`, {
      method: 'DELETE',
    });
  }

  runAutonomousAgent(input: {
    instruction: string;
    model?: string;
    max_steps?: number;
    auto_approve_writes?: boolean;
    simulate?: boolean;
  }): Promise<AgentRunResponse> {
    return this.call('/api/agent/run', {
      method: 'POST',
      body: JSON.stringify(input),
    });
  }

  diagnoseClusterWithAgent(): Promise<AgentDiagnoseResponse> {
    return this.call('/api/agent/diagnose', {
      method: 'POST',
      body: JSON.stringify({}),
    });
  }

  listAgentApprovals(status?: string): Promise<{ approvals: AgentApprovalItem[]; pending_count: number }> {
    const qs = status ? `?status=${encodeURIComponent(status)}` : '';
    return this.call(`/api/agent/approvals${qs}`);
  }

  approveAgentAction(id: string, note?: string): Promise<{ approval: AgentApprovalItem }> {
    return this.call(`/api/agent/approvals/${encodeURIComponent(id)}/approve`, {
      method: 'POST',
      body: JSON.stringify({ note }),
    });
  }

  rejectAgentAction(id: string, note?: string): Promise<{ approval: AgentApprovalItem }> {
    return this.call(`/api/agent/approvals/${encodeURIComponent(id)}/reject`, {
      method: 'POST',
      body: JSON.stringify({ note }),
    });
  }

  listAgentFiles(params?: { scope?: string; zone?: AgentFileZone | 'all'; q?: string }): Promise<AgentFilesListResponse> {
    const sp = new URLSearchParams();
    if (params?.scope) sp.set('scope', params.scope);
    if (params?.zone) sp.set('zone', params.zone);
    if (params?.q) sp.set('q', params.q);
    const qs = sp.toString();
    return this.call(`/api/agent/files${qs ? `?${qs}` : ''}`);
  }

  readAgentFile(params: { scope?: string; zone: AgentFileZone; path: string }): Promise<AgentFileReadResponse> {
    const sp = new URLSearchParams({ zone: params.zone, path: params.path });
    if (params.scope) sp.set('scope', params.scope);
    return this.call(`/api/agent/files/read?${sp.toString()}`);
  }

  writeAgentFile(body: {
    scope?: string;
    zone: AgentFileZone;
    path: string;
    content_text?: string;
    content_base64?: string;
    source?: string;
  }): Promise<{ backend: string; file: AgentFileEntry; ingested_event: boolean }> {
    return this.call('/api/agent/files/write', {
      method: 'POST',
      body: JSON.stringify(body),
    });
  }

  moveAgentFile(body: {
    scope?: string;
    from_zone: AgentFileZone;
    from_path: string;
    to_zone: AgentFileZone;
    to_path: string;
  }): Promise<{ backend: string; file: AgentFileEntry }> {
    return this.call('/api/agent/files/move', {
      method: 'POST',
      body: JSON.stringify(body),
    });
  }

  deleteAgentFile(params: { scope?: string; zone: AgentFileZone; path: string }): Promise<{ deleted: boolean }> {
    const sp = new URLSearchParams({ zone: params.zone, path: params.path });
    if (params.scope) sp.set('scope', params.scope);
    return this.call(`/api/agent/files?${sp.toString()}`, { method: 'DELETE' });
  }

  createAgentFileShareLink(body: {
    scope?: string;
    zone: AgentFileZone;
    path: string;
    ttl_secs?: number;
  }): Promise<AgentShareLinkResponse> {
    return this.call('/api/agent/files/share-link', {
      method: 'POST',
      body: JSON.stringify(body),
    });
  }

  listAgentTriggers(): Promise<{ triggers: AgentTriggerItem[] }> {
    return this.call('/api/agent/triggers');
  }

  globalSearch(params: {
    q: string;
    scope?: string;
    module_id?: string;
    limit?: number;
    index?: string;
    mode?: 'hybrid' | 'lexical' | 'semantic';
  }): Promise<GlobalSearchResponse> {
    const sp = new URLSearchParams({ q: params.q });
    if (params.scope) sp.set('scope', params.scope);
    if (params.module_id) sp.set('module_id', params.module_id);
    if (params.limit) sp.set('limit', String(params.limit));
    if (params.index) sp.set('index', params.index);
    if (params.mode) sp.set('mode', params.mode);
    return this.call(`/api/search?${sp.toString()}`);
  }

  ragStatus(): Promise<RagStatusResponse> {
    return this.call('/api/rag/status');
  }

  ragQuery(body: {
    question: string;
    index?: string;
    scope?: string;
    top_k?: number;
    mode?: 'hybrid' | 'lexical' | 'semantic';
  }): Promise<RagQueryResponse> {
    return this.call('/api/rag/query', { method: 'POST', body: JSON.stringify(body) });
  }

  listSearchIndices(): Promise<{ default_index: string; indices: SearchIndexRow[] }> {
    return this.call('/api/search/indices');
  }

  listIndexCatalog(params?: {
    component_kind?: string;
    module_id?: string;
    q?: string;
  }): Promise<IndexCatalogResponse> {
    const sp = new URLSearchParams();
    if (params?.component_kind) sp.set('component_kind', params.component_kind);
    if (params?.module_id) sp.set('module_id', params.module_id);
    if (params?.q) sp.set('q', params.q);
    const qs = sp.toString();
    return this.call(`/api/search/catalog${qs ? `?${qs}` : ''}`);
  }

  getIndexCatalogEntry(index: string): Promise<SearchIndexRow> {
    return this.call(`/api/search/catalog/${encodeURIComponent(index)}`);
  }

  listStorageProviders(): Promise<{
    preferred_provider_id: string | null;
    advanced_s3_available: boolean;
    generic_fallback_id: string;
    providers: StorageProviderInfo[];
  }> {
    return this.call('/api/storage/providers');
  }

  listStorageBindings(): Promise<{ bindings: ResolvedModuleStorage[] }> {
    return this.call('/api/storage/bindings');
  }

  rebindModuleStorage(
    moduleId: string,
  ): Promise<{ rebound: boolean; storage_binding: ResolvedModuleStorage }> {
    return this.call(`/api/storage/modules/${encodeURIComponent(moduleId)}/rebind`, {
      method: 'POST',
    });
  }

  getPqcSecurityStatus(): Promise<PqcSecurityStatusResponse> {
    return this.call('/api/security/pqc/status');
  }

  listPqcTunnels(): Promise<{
    pqc_suite: string;
    zero_open_local_ports: boolean;
    tunnels: TenantTunnelRecord[];
  }> {
    return this.call('/api/security/tunnels');
  }

  connectPqcTunnel(body: {
    tenant_fqdn: string;
    vps_endpoint?: string;
    peer_control_url?: string;
    exposed_apps?: string[];
  }): Promise<{ tunnel: TenantTunnelRecord }> {
    return this.call('/api/security/tunnels/connect', {
      method: 'POST',
      body: JSON.stringify(body),
    });
  }

  rotatePqcTunnel(tunnelId: string): Promise<{ rotated: boolean; tunnel: TenantTunnelRecord }> {
    return this.call(`/api/security/tunnels/${encodeURIComponent(tunnelId)}/rotate`, {
      method: 'POST',
    });
  }

  revokePqcTunnel(tunnelId: string): Promise<{ revoked: boolean; pq_keys_zeroized: boolean }> {
    return this.call(`/api/security/tunnels/${encodeURIComponent(tunnelId)}`, {
      method: 'DELETE',
    });
  }

  indexGlobalDocument(body: {
    id: string;
    index?: string;
    action?: 'INDEX' | 'DELETE';
    title?: string;
    content?: string;
    module_id?: string;
    kind?: string;
    scope?: string;
    zone?: string;
    path?: string;
  }): Promise<{ ok: boolean; id: string; action: string; index: string; pushed_to_llull: boolean }> {
    return this.call('/api/search/index', {
      method: 'POST',
      body: JSON.stringify(body),
    });
  }

  resetDemo(): Promise<void> {
    return this.call('/sim/reset', { method: 'POST' });
  }
}
