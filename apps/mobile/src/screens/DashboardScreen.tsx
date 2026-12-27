import React, { useCallback, useEffect, useMemo, useState } from 'react';
import {
  ActivityIndicator,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  TouchableOpacity,
  View,
} from 'react-native';
import { Dictionary } from '../i18n';
import {
  AgentApprovalItem,
  AgentConnectorItem,
  AgentFileEntry,
  AgentFileZone,
  ApiError,
  AppBackupPolicyItem,
  AuditResponse,
  BackupPeriodicity,
  BackupRunRecordItem,
  BackupTargetItem,
  BackupTargetKind,
  BitxuControllerClient,
  BitxuUserItem,
  ClusterHealthResponse,
  ClusterLogEntryItem,
  ClusterMetricsResponse,
  ClusterStatusResponse,
  DnsRecordItem,
  GlobalSearchResponse,
  InstalledAppItem,
  InstanceInfoResponse,
  LlmProviderItem,
  ManagedNodeItem,
  MarketplaceModuleItem,
  McpAnnouncementItem,
  MeshClusterPeerItem,
  MeshTunnelMode,
  ModuleUpdateItem,
  MultiClusterBlueprintResponse,
  RegisteredMcpServerItem,
  SovereigntyMatrixResponse,
  TlsStatusResponse,
} from '../services/api';
import { palette, radius } from '../theme';
import { MinimalistPhoneScreen } from './MinimalistPhoneScreen';

type DashboardTab = 'overview' | 'apps' | 'files' | 'monitor' | 'logs' | 'nodes' | 'users' | 'ai' | 'backups' | 'sovereignty';

interface DashboardScreenProps {
  controllerUrl: string;
  serverNameHint?: string;
  authToken: string | null;
  onAuthTokenChange: (token: string | null) => void;
  t: Dictionary;
  onStartNewOnboarding: () => void;
  onResetDemo: () => Promise<void>;
}

export const DashboardScreen: React.FC<DashboardScreenProps> = ({
  controllerUrl,
  serverNameHint,
  authToken,
  onAuthTokenChange,
  t,
  onStartNewOnboarding,
  onResetDemo,
}) => {
  const client = useMemo(
    () => new BitxuControllerClient(controllerUrl, authToken),
    [controllerUrl, authToken],
  );
  const [tab, setTab] = useState<DashboardTab>('overview');
  const [phoneMode, setPhoneMode] = useState(false);
  const [loading, setLoading] = useState(true);
  const [authNeeded, setAuthNeeded] = useState(false);
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const [loginUser, setLoginUser] = useState('admin');
  const [loginPass, setLoginPass] = useState('');

  const [instance, setInstance] = useState<InstanceInfoResponse | null>(null);
  const [cluster, setCluster] = useState<ClusterStatusResponse | null>(null);
  const [health, setHealth] = useState<ClusterHealthResponse | null>(null);
  const [metrics, setMetrics] = useState<ClusterMetricsResponse | null>(null);
  const [installedApps, setInstalledApps] = useState<InstalledAppItem[]>([]);
  const [appsSubTab, setAppsSubTab] = useState<'installed' | 'marketplace' | 'updates'>('marketplace');
  const [marketplaceItems, setMarketplaceItems] = useState<MarketplaceModuleItem[]>([]);
  const [mpSearch, setMpSearch] = useState('');
  const [mpCategory, setMpCategory] = useState('all');
  const [importRepoInput, setImportRepoInput] = useState('');
  const [moduleUpdates, setModuleUpdates] = useState<ModuleUpdateItem[]>([]);
  const [logs, setLogs] = useState<ClusterLogEntryItem[]>([]);
  const [logsEngine, setLogsEngine] = useState('VictoriaLogs + Fluent Bit');
  const [logNsFilter, setLogNsFilter] = useState('');
  const [logLevelFilter, setLogLevelFilter] = useState<'ALL' | 'INFO' | 'WARN' | 'ERROR'>('ALL');
  const [logQueryFilter, setLogQueryFilter] = useState('');

  const [nodes, setNodes] = useState<ManagedNodeItem[]>([]);
  const [users, setUsers] = useState<BitxuUserItem[]>([]);
  const [dnsRecords, setDnsRecords] = useState<DnsRecordItem[]>([]);
  const [audit, setAudit] = useState<AuditResponse | null>(null);
  const [matrix, setMatrix] = useState<SovereigntyMatrixResponse | null>(null);
  const [tlsStatus, setTlsStatus] = useState<TlsStatusResponse | null>(null);
  const [llmProviders, setLlmProviders] = useState<LlmProviderItem[]>([]);
  const [connectors, setConnectors] = useState<AgentConnectorItem[]>([]);
  const [backupTargets, setBackupTargets] = useState<BackupTargetItem[]>([]);
  const [backupPolicies, setBackupPolicies] = useState<AppBackupPolicyItem[]>([]);
  const [backupHistory, setBackupHistory] = useState<BackupRunRecordItem[]>([]);
  const [bkKind, setBkKind] = useState<BackupTargetKind>('custom_s3');
  const [bkName, setBkName] = useState('');
  const [bkEndpoint, setBkEndpoint] = useState('');
  const [bkBucket, setBkBucket] = useState('bitxu-backups');
  const [bkSecret, setBkSecret] = useState('');
  const [bkPassphrase, setBkPassphrase] = useState('clau-sobirana-local');
  const [meshClusters, setMeshClusters] = useState<MeshClusterPeerItem[]>([]);
  const [boltBlueprint, setBoltBlueprint] = useState<MultiClusterBlueprintResponse | null>(null);
  const [meshLabel, setMeshLabel] = useState('');
  const [meshLocation, setMeshLocation] = useState('Casa');
  const [meshEndpoint, setMeshEndpoint] = useState('');
  const [meshTunnel, setMeshTunnel] = useState<MeshTunnelMode>('wireguard_mesh');
  const [meshToken, setMeshToken] = useState('');
  const [meshAppsText, setMeshAppsText] = useState('immich');

  // User creation form state
  const [newUsername, setNewUsername] = useState('');
  const [newEmail, setNewEmail] = useState('');
  const [newDisplayName, setNewDisplayName] = useState('');
  const [newRole, setNewRole] = useState<'member' | 'admin'>('member');

  // LLM Gateway form state
  const [llmName, setLlmName] = useState('');
  const [llmModel, setLlmModel] = useState('');
  const [llmEndpoint, setLlmEndpoint] = useState('https://api.mistral.ai/v1');
  const [llmApiKey, setLlmApiKey] = useState('');

  // Agent chat state
  const [agentInput, setAgentInput] = useState('');
  const [agentOutput, setAgentOutput] = useState<string | null>(null);
  const [connectorOutput, setConnectorOutput] = useState<string | null>(null);
  const [mcpServers, setMcpServers] = useState<RegisteredMcpServerItem[]>([]);
  const [mcpAnnouncements, setMcpAnnouncements] = useState<McpAnnouncementItem[]>([]);
  const [simMcpId, setSimMcpId] = useState('');
  const [simMcpName, setSimMcpName] = useState('');
  const [approvals, setApprovals] = useState<AgentApprovalItem[]>([]);
  const [filesScope, setFilesScope] = useState('personal');
  const [filesZone, setFilesZone] = useState<AgentFileZone>('inbox');
  const [filesSearch, setFilesSearch] = useState('');
  const [filesList, setFilesList] = useState<AgentFileEntry[]>([]);
  const [filesBackend, setFilesBackend] = useState('local_sovereign');
  const [newFilePath, setNewFilePath] = useState('');
  const [newFileContent, setNewFileContent] = useState('');
  const [filePreview, setFilePreview] = useState<string | null>(null);
  const [shareLinkOut, setShareLinkOut] = useState<string | null>(null);
  const [globalQuery, setGlobalQuery] = useState('');
  const [globalSearchRes, setGlobalSearchRes] = useState<GlobalSearchResponse | null>(null);

  const loadFilteredLogs = useCallback(
    async (ns = logNsFilter, lvl = logLevelFilter, q = logQueryFilter) => {
      try {
        const res = await client.queryClusterLogs({
          namespace: ns || undefined,
          level: lvl === 'ALL' ? undefined : lvl,
          q: q.trim() || undefined,
          limit: 80,
        });
        setLogs(res.logs);
        setLogsEngine(`${res.engine} [${res.backend}]`);
      } catch {
        // Handled cleanly if auth expires during refresh
      }
    },
    [client, logNsFilter, logLevelFilter, logQueryFilter],
  );

  const refreshAll = useCallback(async () => {
    setErrorMsg(null);
    try {
      const [
        instRes,
        clRes,
        hlRes,
        metricsRes,
        appsRes,
        mpRes,
        updatesRes,
        logsRes,
        nodesRes,
        usersRes,
        dnsRes,
        auditRes,
        matRes,
        tlsRes,
        llmRes,
        connRes,
        bkTargetsRes,
        bkPoliciesRes,
        bkHistoryRes,
        meshRes,
        boltBpRes,
        mcpRegRes,
        approvalsRes,
        filesRes,
      ] = await Promise.all([
        client.getInstanceInfo(),
        client.getClusterStatus(),
        client.getClusterHealth(),
        client.getClusterMetrics().catch(() => null),
        client.listInstalledApps().catch(() => ({ total: 0, apps: [] })),
        client
          .getMarketplace({
            q: mpSearch.trim() || undefined,
            category: mpCategory,
          })
          .catch(() => null),
        client.checkModuleUpdates().catch(() => null),
        client
          .queryClusterLogs({
            namespace: logNsFilter || undefined,
            level: logLevelFilter === 'ALL' ? undefined : logLevelFilter,
            q: logQueryFilter.trim() || undefined,
            limit: 80,
          })
          .catch(() => null),
        client.listNodes(),
        client.listUsers(),
        client.listDnsRecords(),
        client.getPairingAudit(),
        client.getSovereigntyMatrix(),
        client.getTlsStatus(),
        client.listLlmProviders(),
        client.listAgentConnectors(),
        client.listBackupTargets().catch(() => ({ targets: [] })),
        client.listBackupPolicies().catch(() => ({ policies: [] })),
        client.listBackupHistory().catch(() => ({ history: [] })),
        client.listMeshClusters().catch(() => ({ clusters: [] })),
        client.getMultiClusterBlueprint().catch(() => null),
        client.getAgentMcpRegistry().catch(() => ({ servers: [], announcements: [], total_tools: 0 })),
        client.listAgentApprovals('pending').catch(() => ({ approvals: [], pending_count: 0 })),
        client
          .listAgentFiles({
            scope: filesScope.trim() || 'personal',
            zone: filesZone,
            q: filesSearch.trim() || undefined,
          })
          .catch(() => ({ backend: 'local_sovereign', scope: 'personal', zones: ['inbox', 'scratch', 'shared'] as AgentFileZone[], files: [] })),
      ]);
      setAuthNeeded(false);
      setInstance(instRes);
      setCluster(clRes);
      setHealth(hlRes);
      setMetrics(metricsRes);
      setInstalledApps(appsRes.apps);
      if (mpRes) {
        setMarketplaceItems(mpRes.items);
      }
      if (updatesRes) {
        setModuleUpdates(updatesRes.modules);
      }
      if (logsRes) {
        setLogs(logsRes.logs);
        setLogsEngine(`${logsRes.engine} [${logsRes.backend}]`);
      }
      setNodes(nodesRes.nodes);
      setUsers(usersRes.users);
      setDnsRecords(dnsRes.records);
      setAudit(auditRes);
      setMatrix(matRes);
      setTlsStatus(tlsRes);
      setLlmProviders(llmRes.providers);
      setConnectors(connRes.connectors);
      setBackupTargets(bkTargetsRes.targets);
      setBackupPolicies(bkPoliciesRes.policies);
      setBackupHistory(bkHistoryRes.history);
      setMeshClusters(meshRes.clusters);
      setBoltBlueprint(boltBpRes);
      setMcpServers(mcpRegRes.servers);
      setMcpAnnouncements(mcpRegRes.announcements);
      setApprovals(approvalsRes.approvals);
      setFilesList(filesRes.files);
      setFilesBackend(filesRes.backend);
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        setAuthNeeded(true);
      } else {
        setErrorMsg(err instanceof Error ? err.message : String(err));
      }
    } finally {
      setLoading(false);
    }
  }, [client, logNsFilter, logLevelFilter, logQueryFilter, mpSearch, mpCategory, filesScope, filesZone, filesSearch]);

  useEffect(() => {
    refreshAll();
  }, [refreshAll]);

  const handleLogin = async () => {
    setBusyAction('login');
    setErrorMsg(null);
    try {
      const res = await client.login(loginUser, loginPass);
      client.setAuthToken(res.token);
      onAuthTokenChange(res.token);
      setLoginPass('');
      setAuthNeeded(false);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setBusyAction(null);
    }
  };

  const runAction = async (key: string, fn: () => Promise<unknown>) => {
    setBusyAction(key);
    setErrorMsg(null);
    try {
      await fn();
      await refreshAll();
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        setAuthNeeded(true);
      } else {
        setErrorMsg(err instanceof Error ? err.message : String(err));
      }
    } finally {
      setBusyAction(null);
    }
  };

  const openNamespaceLogs = (ns: string) => {
    setLogNsFilter(ns);
    setTab('logs');
    loadFilteredLogs(ns, logLevelFilter, logQueryFilter);
  };

  const renderProgressBar = (percent: number) => {
    const clamped = Math.min(100, Math.max(0, percent));
    const fillColor =
      clamped >= 85 ? palette.danger : clamped >= 65 ? palette.amber : palette.emerald;
    return (
      <View style={styles.barTrack}>
        <View style={[styles.barFill, { width: `${clamped}%`, backgroundColor: fillColor }]} />
      </View>
    );
  };

  if (phoneMode && !authNeeded) {
    return (
      <MinimalistPhoneScreen
        client={client}
        t={t}
        onExitPhone={() => setPhoneMode(false)}
      />
    );
  }

  if (authNeeded) {
    return (
      <View style={styles.card}>
        <Text style={styles.serverTitle}>{t.authRequiredTitle}</Text>
        {errorMsg && <Text style={styles.errorText}>{errorMsg}</Text>}
        <Text style={styles.cardTitle}>{t.usernameLabel}</Text>
        <TextInput
          style={styles.input}
          value={loginUser}
          onChangeText={setLoginUser}
          autoCapitalize="none"
        />
        <Text style={styles.cardTitle}>{t.passwordLabel}</Text>
        <TextInput
          style={styles.input}
          value={loginPass}
          onChangeText={setLoginPass}
          secureTextEntry
          autoCapitalize="none"
        />
        <TouchableOpacity style={styles.primaryBtn} onPress={handleLogin} disabled={busyAction === 'login'}>
          <Text style={styles.primaryBtnText}>{t.loginBtn}</Text>
        </TouchableOpacity>
      </View>
    );
  }

  const title = instance?.server_name || serverNameHint || instance?.controller_id || 'Bitxu Server';
  const healthy = health?.status === 'healthy';
  const cm = metrics?.cluster;

  return (
    <View style={styles.container}>
      {/* Server summary header */}
      <View style={styles.headerCard}>
        <View style={styles.rowBetween}>
          <View style={{ flex: 1 }}>
            <Text style={styles.serverTitle}>{title}</Text>
            <Text style={styles.serverMeta}>
              Wi-Fi: {cluster?.wifi_ssid || '—'} · {cluster?.dns_domain || 'bitxu.home'}
            </Text>
          </View>
          <View style={[styles.statusBadge, healthy ? styles.badgeOk : styles.badgeWarn]}>
            <Text style={[styles.statusBadgeText, healthy ? styles.badgeOkText : styles.badgeWarnText]}>
              {healthy ? t.clusterHealthy : t.clusterDegraded}
            </Text>
          </View>
        </View>

        <View style={styles.headerActions}>
          <TouchableOpacity style={styles.smallBtn} onPress={refreshAll}>
            <Text style={styles.smallBtnText}>↻</Text>
          </TouchableOpacity>
          <TouchableOpacity style={styles.smallBtn} onPress={() => setPhoneMode(true)}>
            <Text style={styles.smallBtnText}>{t.phoneModeBtn}</Text>
          </TouchableOpacity>
          <TouchableOpacity style={styles.smallBtn} onPress={onStartNewOnboarding}>
            <Text style={styles.smallBtnText}>{t.reconfigureOnboarding}</Text>
          </TouchableOpacity>
          {authToken && (
            <TouchableOpacity
              style={styles.smallBtn}
              onPress={() => {
                onAuthTokenChange(null);
                setAuthNeeded(true);
              }}
            >
              <Text style={styles.smallBtnText}>{t.logoutBtn}</Text>
            </TouchableOpacity>
          )}
          <TouchableOpacity style={styles.smallDangerBtn} onPress={onResetDemo}>
            <Text style={styles.smallDangerText}>Reset Demo</Text>
          </TouchableOpacity>
        </View>
      </View>

      {errorMsg && (
        <View style={styles.errorBox}>
          <Text style={styles.errorText}>{errorMsg}</Text>
        </View>
      )}

      {/* Navigation Tabs */}
      <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.tabBar}>
        {(
          [
            ['overview', t.tabOverview],
            ['apps', t.tabApps],
            ['files', t.tabFiles],
            ['monitor', t.tabMonitor],
            ['logs', t.tabLogs],
            ['nodes', t.tabNodes],
            ['users', t.tabUsers],
            ['ai', approvals.length > 0 ? `${t.tabAi} (${approvals.length})` : t.tabAi],
            ['backups', t.tabBackups],
            ['sovereignty', t.tabSovereignty],
          ] as Array<[DashboardTab, string]>
        ).map(([id, label]) => (
          <TouchableOpacity
            key={id}
            style={[styles.tabItem, tab === id && styles.tabItemActive]}
            onPress={() => setTab(id)}
          >
            <Text style={[styles.tabText, tab === id && styles.tabTextActive]}>{label}</Text>
          </TouchableOpacity>
        ))}
      </ScrollView>

      {loading ? (
        <ActivityIndicator size="large" color={palette.emerald} style={{ marginVertical: 24 }} />
      ) : (
        <>
          {tab === 'overview' && cluster && (
            <View style={styles.section}>
              <View style={styles.metricsGrid}>
                <View style={styles.metricCard}>
                  <Text style={styles.metricVal}>{cm ? `${cm.cpu_usage_percent}%` : `${cluster.summary.total_cpu_cores} CPU`}</Text>
                  <Text style={styles.metricLbl}>{t.cpuUsageLabel} ({cluster.summary.total_cpu_cores} cores)</Text>
                  {cm && renderProgressBar(cm.cpu_usage_percent)}
                </View>
                <View style={styles.metricCard}>
                  <Text style={styles.metricVal}>
                    {cm ? `${cm.ram_usage_percent}%` : `${(cluster.summary.total_ram_mb / 1024).toFixed(1)} GB`}
                  </Text>
                  <Text style={styles.metricLbl}>
                    {t.ramUsedLabel} ({cm ? `${cm.ram_used_mb}/${cm.ram_total_mb} MB` : t.ramLabel})
                  </Text>
                  {cm && renderProgressBar(cm.ram_usage_percent)}
                </View>
                <View style={styles.metricCard}>
                  <Text style={styles.metricVal}>
                    {cm ? `${cm.disk_used_gb} GB` : `${cluster.summary.total_disk_gb} GB`}
                  </Text>
                  <Text style={styles.metricLbl}>
                    {t.diskUsedLabel} ({cm ? `${cm.disk_usage_percent}% / ${cm.disk_total_gb} GB` : t.diskLabel})
                  </Text>
                  {cm && renderProgressBar(cm.disk_usage_percent)}
                </View>
                <View style={styles.metricCard}>
                  <Text style={styles.metricVal}>
                    {cm ? `${cm.pods_running}/${cm.pods_total}` : `${cluster.summary.nodes_total}`}
                  </Text>
                  <Text style={styles.metricLbl}>
                    {t.podsLabel} ({cm ? `${cm.namespaces_total} ${t.namespacesLabel}` : t.nodesLabel})
                  </Text>
                </View>
              </View>

              <TouchableOpacity
                style={styles.primaryBtn}
                disabled={busyAction === 'health'}
                onPress={() => runAction('health', () => client.checkAllNodesHealth())}
              >
                <Text style={styles.primaryBtnText}>{t.runHealthCheck}</Text>
              </TouchableOpacity>

              {health && health.alerts.length > 0 && (
                <View style={styles.card}>
                  {health.alerts.map((a, idx) => (
                    <Text key={`${a.code}-${idx}`} style={styles.alertLine}>
                      • [{a.severity.toUpperCase()}] {a.message}
                    </Text>
                  ))}
                </View>
              )}

              <View style={styles.card}>
                <Text style={styles.cardTitle}>
                  {t.installedAppsTitle} ({installedApps.length})
                </Text>
                {installedApps.length === 0 ? (
                  <Text style={styles.mutedText}>{t.noInstalledAppsHint}</Text>
                ) : (
                  installedApps.map((app) => (
                    <View key={app.id} style={styles.listRow}>
                      <View style={styles.rowBetween}>
                        <Text style={styles.boldText}>{app.name}</Text>
                        <Text style={styles.moduleLine}>{app.pods_running}/{app.pods_total} pods</Text>
                      </View>
                      <Text style={styles.mutedText}>
                        {app.namespace} · {app.cpu_millicores} mC · {app.memory_mb} MB
                      </Text>
                    </View>
                  ))
                )}
              </View>
            </View>
          )}

          {tab === 'files' && (
            <View style={styles.section}>
              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.globalSearchTitle}</Text>
                <TextInput
                  style={styles.input}
                  value={globalQuery}
                  onChangeText={setGlobalQuery}
                  placeholder={t.globalSearchPlaceholder}
                  placeholderTextColor={palette.inkMuted}
                />
                <TouchableOpacity
                  style={styles.primaryBtn}
                  onPress={async () => {
                    if (!globalQuery.trim()) return;
                    try {
                      const res = await client.globalSearch({ q: globalQuery.trim() });
                      setGlobalSearchRes(res);
                    } catch (e) {
                      setErrorMsg(e instanceof Error ? e.message : String(e));
                    }
                  }}
                >
                  <Text style={styles.primaryBtnText}>{t.globalSearchBtn}</Text>
                </TouchableOpacity>
                {globalSearchRes && (
                  <View style={{ marginTop: 8 }}>
                    <Text style={styles.mutedText}>
                      {globalSearchRes.engine} · {globalSearchRes.index} · {globalSearchRes.total_hits} resultats
                    </Text>
                    {globalSearchRes.hits.map((h) => (
                      <View key={h.id} style={styles.listRow}>
                        <Text style={styles.boldText}>{h.fields?.title || h.id}</Text>
                        <Text style={styles.mutedText}>
                          {h.fields?.module_id || 'core'} · {h.fields?.scope || 'personal'}
                          {h.fields?.zone ? ` /${h.fields.zone}` : ''}
                        </Text>
                      </View>
                    ))}
                  </View>
                )}
              </View>

              <View style={styles.card}>
                <View style={styles.rowBetween}>
                  <Text style={styles.cardTitle}>{t.filesTitle}</Text>
                  <View style={styles.statusBadge}>
                    <Text style={styles.statusBadgeText}>{filesBackend}</Text>
                  </View>
                </View>
                <View style={styles.nodeBtns}>
                  {(['inbox', 'scratch', 'shared'] as AgentFileZone[]).map((z) => (
                    <TouchableOpacity
                      key={z}
                      style={[styles.smallBtn, filesZone === z && styles.roleActive]}
                      onPress={() => setFilesZone(z)}
                    >
                      <Text style={styles.smallBtnText}>/{z}</Text>
                    </TouchableOpacity>
                  ))}
                </View>
                <TextInput
                  style={styles.input}
                  value={filesScope}
                  onChangeText={setFilesScope}
                  placeholder="Àmbit (ex: personal, llar, feina)"
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={filesSearch}
                  onChangeText={setFilesSearch}
                  placeholder={t.filesSearchPlaceholder}
                  placeholderTextColor={palette.inkMuted}
                />
                {filesList.length === 0 ? (
                  <Text style={styles.mutedText}>{t.filesEmpty}</Text>
                ) : (
                  filesList.map((f) => (
                    <View key={f.key} style={styles.listRow}>
                      <Text style={styles.boldText}>{f.path}</Text>
                      <Text style={styles.mutedText}>
                        /{f.zone} · {f.size_bytes} B · {f.mime_type}
                      </Text>
                      <View style={styles.nodeBtns}>
                        <TouchableOpacity
                          style={styles.smallBtn}
                          onPress={async () => {
                            try {
                              const r = await client.readAgentFile({
                                scope: f.scope,
                                zone: f.zone,
                                path: f.path,
                              });
                              setFilePreview(r.content_text ?? `[Binari: ${f.size_bytes} B]`);
                            } catch (e) {
                              setFilePreview(e instanceof Error ? e.message : String(e));
                            }
                          }}
                        >
                          <Text style={styles.smallBtnText}>{t.filesReadBtn}</Text>
                        </TouchableOpacity>
                        {f.zone !== 'shared' && (
                          <TouchableOpacity
                            style={styles.smallBtn}
                            onPress={() =>
                              runAction(`mv-${f.key}`, () =>
                                client.moveAgentFile({
                                  scope: f.scope,
                                  from_zone: f.zone,
                                  from_path: f.path,
                                  to_zone: 'shared',
                                  to_path: f.path,
                                }),
                              )
                            }
                          >
                            <Text style={styles.smallBtnText}>{t.filesPromoteBtn}</Text>
                          </TouchableOpacity>
                        )}
                        <TouchableOpacity
                          style={styles.smallBtn}
                          onPress={async () => {
                            try {
                              const sl = await client.createAgentFileShareLink({
                                scope: f.scope,
                                zone: f.zone,
                                path: f.path,
                              });
                              setShareLinkOut(`${controllerUrl}${sl.url}`);
                            } catch (e) {
                              setShareLinkOut(e instanceof Error ? e.message : String(e));
                            }
                          }}
                        >
                          <Text style={styles.smallBtnText}>{t.filesShareBtn}</Text>
                        </TouchableOpacity>
                        <TouchableOpacity
                          style={styles.smallDangerBtn}
                          onPress={() =>
                            runAction(`del-file-${f.key}`, () =>
                              client.deleteAgentFile({
                                scope: f.scope,
                                zone: f.zone,
                                path: f.path,
                              }),
                            )
                          }
                        >
                          <Text style={styles.smallDangerText}>{t.deleteBtn}</Text>
                        </TouchableOpacity>
                      </View>
                    </View>
                  ))
                )}
                {filePreview && <Text style={styles.alertLine}>{filePreview}</Text>}
                {shareLinkOut && <Text style={styles.linkMono}>{shareLinkOut}</Text>}
              </View>

              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.filesWriteBtn} (/{filesZone})</Text>
                <TextInput
                  style={styles.input}
                  value={newFilePath}
                  onChangeText={setNewFilePath}
                  placeholder="ex: nota-factura.md"
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={newFileContent}
                  onChangeText={setNewFileContent}
                  placeholder="Contingut del fitxer..."
                  placeholderTextColor={palette.inkMuted}
                  multiline
                />
                <TouchableOpacity
                  style={styles.primaryBtn}
                  onPress={() => {
                    if (!newFilePath.trim()) return;
                    runAction('write-agent-file', async () => {
                      await client.writeAgentFile({
                        scope: filesScope.trim() || 'personal',
                        zone: filesZone,
                        path: newFilePath.trim(),
                        content_text: newFileContent,
                        source: 'mobile',
                      });
                      setNewFilePath('');
                      setNewFileContent('');
                    });
                  }}
                >
                  <Text style={styles.primaryBtnText}>{t.filesWriteBtn}</Text>
                </TouchableOpacity>
              </View>
            </View>
          )}

          {tab === 'apps' && (
            <View style={styles.section}>
              {/* 3-segment mini-app switcher inside Apps */}
              <View style={styles.nodeBtns}>
                <TouchableOpacity
                  style={[styles.smallBtn, appsSubTab === 'marketplace' && styles.roleActive]}
                  onPress={() => setAppsSubTab('marketplace')}
                >
                  <Text style={styles.smallBtnText}>
                    {t.marketplaceTitle} ({marketplaceItems.length})
                  </Text>
                </TouchableOpacity>
                <TouchableOpacity
                  style={[styles.smallBtn, appsSubTab === 'installed' && styles.roleActive]}
                  onPress={() => setAppsSubTab('installed')}
                >
                  <Text style={styles.smallBtnText}>
                    {t.appsInstalledSubtab} ({installedApps.length})
                  </Text>
                </TouchableOpacity>
                <TouchableOpacity
                  style={[styles.smallBtn, appsSubTab === 'updates' && styles.roleActive]}
                  onPress={() => setAppsSubTab('updates')}
                >
                  <Text style={styles.smallBtnText}>
                    {t.updatesTitle} ({moduleUpdates.filter((u) => u.update_available).length})
                  </Text>
                </TouchableOpacity>
              </View>

              {appsSubTab === 'installed' && (
                <View style={styles.card}>
                  <Text style={styles.cardTitle}>
                    {t.installedAppsTitle} ({installedApps.length})
                  </Text>
                  {installedApps.length === 0 ? (
                    <Text style={styles.mutedText}>{t.noInstalledAppsHint}</Text>
                  ) : (
                    installedApps.map((app) => (
                      <View key={app.id} style={styles.listRow}>
                        <View style={styles.rowBetween}>
                          <Text style={styles.boldText}>
                            {app.name} v{app.version}
                          </Text>
                          <View style={[styles.statusBadge, styles.badgeOk]}>
                            <Text style={[styles.statusBadgeText, styles.badgeOkText]}>
                              {app.pods_running}/{app.pods_total} pods
                            </Text>
                          </View>
                        </View>
                        <Text style={styles.mutedText}>
                          Namespace: {app.namespace} · Node: {app.target_node_id} · {app.cpu_millicores} mC · {app.memory_mb} MB · {app.disk_gb} GB
                        </Text>
                        {app.app_url && <Text style={styles.linkMono}>{app.app_url}</Text>}
                        {app.onboarding_pod_active && (
                          <Text style={styles.mutedText}>• {t.onboardingPodActiveLabel}</Text>
                        )}
                        {!app.onboarding_pod_active && app.onboarding_completed && (
                          <Text style={styles.mutedText}>• {t.onboardingDoneLabel}</Text>
                        )}
                        {app.setup_wizard_url && (
                          <Text style={styles.linkMono}>
                            {t.setupWizardLink}: {app.setup_wizard_url}
                          </Text>
                        )}
                        <View style={styles.nodeBtns}>
                          {(app.onboarding_pod_active || app.setup_wizard_url) && (
                            <TouchableOpacity
                              style={styles.primaryBtn}
                              disabled={busyAction === `ob-${app.id}`}
                              onPress={() =>
                                runAction(`ob-${app.id}`, () =>
                                  client.completeModuleOnboarding(app.id)
                                )
                              }
                            >
                              <Text style={styles.primaryBtnText}>{t.completeOnboardingBtn}</Text>
                            </TouchableOpacity>
                          )}
                          <TouchableOpacity
                            style={styles.smallBtn}
                            onPress={() => openNamespaceLogs(app.namespace)}
                          >
                            <Text style={styles.smallBtnText}>{t.viewLogsBtn}</Text>
                          </TouchableOpacity>
                          <TouchableOpacity
                            style={styles.smallDangerBtn}
                            disabled={busyAction === `uninst-${app.id}`}
                            onPress={() =>
                              runAction(`uninst-${app.id}`, () => client.uninstallModule(app.id))
                            }
                          >
                            <Text style={styles.smallDangerText}>{t.uninstallModuleBtn}</Text>
                          </TouchableOpacity>
                        </View>
                      </View>
                    ))
                  )}
                </View>
              )}

              {appsSubTab === 'marketplace' && (
                <View style={styles.card}>
                  <Text style={styles.cardTitle}>{t.marketplaceTitle}</Text>
                  <Text style={styles.mutedText}>
                    bitxu-mod-&lt;id&gt; + topic:bitxu-module
                  </Text>

                  <View style={[styles.nodeBtns, { marginBottom: 8 }]}>
                    <TouchableOpacity
                      style={styles.primaryBtn}
                      disabled={busyAction === 'gh-sync'}
                      onPress={() => runAction('gh-sync', () => client.syncGithubMarketplace())}
                    >
                      <Text style={styles.primaryBtnText}>{t.githubAutodiscoveryBtn}</Text>
                    </TouchableOpacity>
                  </View>

                  <TextInput
                    style={styles.input}
                    value={mpSearch}
                    onChangeText={setMpSearch}
                    placeholder={t.marketplaceSearchPlaceholder}
                    placeholderTextColor={palette.inkMuted}
                    autoCapitalize="none"
                  />

                  <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.chipRow}>
                    {['all', 'media', 'files', 'mail', 'subscriptions', 'security', 'agentic', 'ai'].map((cat) => (
                      <TouchableOpacity
                        key={cat}
                        style={[styles.smallBtn, mpCategory === cat && styles.roleActive]}
                        onPress={() => setMpCategory(cat)}
                      >
                        <Text style={styles.smallBtnText}>{cat}</Text>
                      </TouchableOpacity>
                    ))}
                  </ScrollView>

                  <View style={[styles.rowBetween, { marginTop: 6 }]}>
                    <TextInput
                      style={[styles.input, { flex: 1, marginBottom: 0 }]}
                      value={importRepoInput}
                      onChangeText={setImportRepoInput}
                      placeholder={t.importGithubRepoPlaceholder}
                      placeholderTextColor={palette.inkMuted}
                      autoCapitalize="none"
                    />
                    <TouchableOpacity
                      style={styles.smallBtn}
                      disabled={!importRepoInput.trim() || busyAction === 'gh-import'}
                      onPress={() =>
                        runAction('gh-import', async () => {
                          await client.importGithubRepo(importRepoInput.trim());
                          setImportRepoInput('');
                        })
                      }
                    >
                      <Text style={styles.smallBtnText}>{t.importGithubRepoBtn}</Text>
                    </TouchableOpacity>
                  </View>

                  {marketplaceItems.map((mod) => (
                    <View key={mod.id} style={styles.listRow}>
                      <View style={styles.rowBetween}>
                        <Text style={styles.boldText}>{mod.name}</Text>
                        <View
                          style={[
                            styles.statusBadge,
                            mod.installed || mod.can_install ? styles.badgeOk : styles.badgeWarn,
                          ]}
                        >
                          <Text
                            style={[
                              styles.statusBadgeText,
                              mod.installed || mod.can_install ? styles.badgeOkText : styles.badgeWarnText,
                            ]}
                          >
                            {mod.installed
                              ? `${mod.namespace} ✓`
                              : mod.can_install
                                ? t.hardwareCompatible
                                : t.hardwareInsufficient}
                          </Text>
                        </View>
                      </View>
                      <Text style={styles.mutedText}>
                        {mod.source.toUpperCase()} · {mod.placement} · {mod.namespace} · v{mod.version} · min {mod.hardware_requirements.min_ram_mb} MB
                      </Text>
                      <Text style={styles.mutedText}>{mod.summary || mod.description}</Text>
                      {mod.pods.length > 0 && (
                        <Text style={styles.linkMono}>
                          {t.podReposLabel}: {mod.pods.map((p) => `${p.name} (${p.role})`).join(', ')}
                        </Text>
                      )}
                      {!mod.installed && mod.blocked_reasons.length > 0 && (
                        <Text style={styles.errorText}>{mod.blocked_reasons.join(' | ')}</Text>
                      )}
                      {!mod.installed && mod.can_install && (
                        <View style={styles.nodeBtns}>
                          <TouchableOpacity
                            style={styles.primaryBtn}
                            disabled={busyAction === `inst-${mod.id}`}
                            onPress={() => runAction(`inst-${mod.id}`, () => client.installModule(mod.id))}
                          >
                            <Text style={styles.primaryBtnText}>{t.installModuleBtn}</Text>
                          </TouchableOpacity>
                        </View>
                      )}
                    </View>
                  ))}
                </View>
              )}

              {appsSubTab === 'updates' && (
                <View style={styles.card}>
                  <View style={styles.rowBetween}>
                    <Text style={styles.cardTitle}>{t.updatesTitle}</Text>
                    <TouchableOpacity
                      style={styles.smallBtn}
                      disabled={busyAction === 'check-upd'}
                      onPress={() =>
                        runAction('check-upd', async () => {
                          const res = await client.checkModuleUpdates();
                          setModuleUpdates(res.modules);
                        })
                      }
                    >
                      <Text style={styles.smallBtnText}>{t.checkUpdatesBtn}</Text>
                    </TouchableOpacity>
                  </View>

                  {moduleUpdates.length === 0 ? (
                    <Text style={styles.mutedText}>{t.noInstalledAppsHint}</Text>
                  ) : (
                    moduleUpdates.map((upd) => (
                      <View key={upd.module_id} style={styles.listRow}>
                        <View style={styles.rowBetween}>
                          <Text style={styles.boldText}>{upd.name}</Text>
                          <View
                            style={[
                              styles.statusBadge,
                              !upd.update_available || upd.can_apply_update ? styles.badgeOk : styles.badgeWarn,
                            ]}
                          >
                            <Text
                              style={[
                                styles.statusBadgeText,
                                !upd.update_available || upd.can_apply_update
                                  ? styles.badgeOkText
                                  : styles.badgeWarnText,
                              ]}
                            >
                              {!upd.update_available
                                ? `${t.upToDateLabel} (v${upd.current_version})`
                                : upd.can_apply_update
                                  ? `v${upd.current_version} → v${upd.best_compatible_version}`
                                  : `${t.updateBlockedLabel} (v${upd.latest_version})`}
                            </Text>
                          </View>
                        </View>
                        <Text style={styles.mutedText}>
                          {upd.namespace} · {upd.checked_source} · Node: {upd.target_node_id}
                        </Text>
                        {upd.blocked_reasons.length > 0 && (
                          <Text style={styles.errorText}>
                            v{upd.latest_version}: {upd.blocked_reasons.join(' | ')}
                          </Text>
                        )}
                        {upd.changelog_excerpt && (
                          <Text style={styles.mutedText}>{upd.changelog_excerpt}</Text>
                        )}
                        {upd.can_apply_update && upd.best_compatible_version && (
                          <View style={styles.nodeBtns}>
                            <TouchableOpacity
                              style={styles.primaryBtn}
                              disabled={busyAction === `upd-${upd.module_id}`}
                              onPress={() =>
                                runAction(`upd-${upd.module_id}`, () =>
                                  client.applyModuleUpdate(upd.module_id, upd.best_compatible_version ?? undefined),
                                )
                              }
                            >
                              <Text style={styles.primaryBtnText}>
                                {t.applyUpdateBtn} v{upd.best_compatible_version}
                              </Text>
                            </TouchableOpacity>
                          </View>
                        )}
                      </View>
                    ))
                  )}
                </View>
              )}
            </View>
          )}

          {tab === 'monitor' && (
            <View style={styles.section}>
              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.nodeMetricsTitle}</Text>
                {(metrics?.nodes ?? []).map((nm) => (
                  <View key={nm.node_id} style={styles.listRow}>
                    <View style={styles.rowBetween}>
                      <Text style={styles.boldText}>{nm.node_id}</Text>
                      <Text style={styles.moduleLine}>{nm.pods_count} pods</Text>
                    </View>
                    <Text style={styles.mutedText}>
                      CPU: {nm.cpu_usage_percent}% ({nm.cpu_cores} cores) · RAM: {nm.ram_used_mb}/{nm.ram_total_mb} MB · Disc: {nm.disk_used_gb}/{nm.disk_total_gb} GB
                    </Text>
                    <Text style={styles.mutedText}>Telemetry: {nm.telemetry_source}</Text>
                  </View>
                ))}
              </View>

              <View style={styles.card}>
                <Text style={styles.cardTitle}>
                  {t.namespacePodsTitle} ({metrics?.namespaces.length ?? 0})
                </Text>
                {(metrics?.namespaces ?? []).map((ns) => (
                  <View key={ns.namespace} style={styles.listRow}>
                    <View style={styles.rowBetween}>
                      <View style={{ flex: 1 }}>
                        <Text style={styles.boldText}>{ns.namespace}</Text>
                        <Text style={styles.mutedText}>
                          {ns.layer} · {ns.module_name} · {ns.pods_running}/{ns.pods_total} pods · {ns.cpu_millicores} mC · {ns.memory_mb} MB
                        </Text>
                      </View>
                      <TouchableOpacity
                        style={styles.smallBtn}
                        onPress={() => openNamespaceLogs(ns.namespace)}
                      >
                        <Text style={styles.smallBtnText}>{t.viewLogsBtn}</Text>
                      </TouchableOpacity>
                    </View>
                    {ns.pods.map((pod) => (
                      <Text key={`${ns.namespace}-${pod.name}`} style={styles.podLine}>
                        • {pod.name} [{pod.phase}] ({pod.node_id}) · {pod.cpu_millicores}m / {pod.memory_mb}Mi · restarts:{pod.restarts}
                      </Text>
                    ))}
                  </View>
                ))}
              </View>
            </View>
          )}

          {tab === 'logs' && (
            <View style={styles.section}>
              <View style={styles.card}>
                <View style={styles.rowBetween}>
                  <Text style={styles.cardTitle}>{t.logsTitle}</Text>
                  <TouchableOpacity
                    style={styles.smallBtn}
                    onPress={() => loadFilteredLogs(logNsFilter, logLevelFilter, logQueryFilter)}
                  >
                    <Text style={styles.smallBtnText}>↻</Text>
                  </TouchableOpacity>
                </View>
                <Text style={styles.mutedText}>{logsEngine}</Text>

                <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.chipRow}>
                  <TouchableOpacity
                    style={[styles.smallBtn, logNsFilter === '' && styles.roleActive]}
                    onPress={() => {
                      setLogNsFilter('');
                      loadFilteredLogs('', logLevelFilter, logQueryFilter);
                    }}
                  >
                    <Text style={styles.smallBtnText}>{t.logsAllNamespaces}</Text>
                  </TouchableOpacity>
                  {(metrics?.namespaces ?? []).map((ns) => (
                    <TouchableOpacity
                      key={ns.namespace}
                      style={[styles.smallBtn, logNsFilter === ns.namespace && styles.roleActive]}
                      onPress={() => {
                        setLogNsFilter(ns.namespace);
                        loadFilteredLogs(ns.namespace, logLevelFilter, logQueryFilter);
                      }}
                    >
                      <Text style={styles.smallBtnText}>{ns.namespace}</Text>
                    </TouchableOpacity>
                  ))}
                </ScrollView>

                <View style={styles.nodeBtns}>
                  {(['ALL', 'INFO', 'WARN', 'ERROR'] as const).map((lvl) => (
                    <TouchableOpacity
                      key={lvl}
                      style={[styles.smallBtn, logLevelFilter === lvl && styles.roleActive]}
                      onPress={() => {
                        setLogLevelFilter(lvl);
                        loadFilteredLogs(logNsFilter, lvl, logQueryFilter);
                      }}
                    >
                      <Text style={styles.smallBtnText}>{lvl}</Text>
                    </TouchableOpacity>
                  ))}
                </View>

                <TextInput
                  style={[styles.input, { marginTop: 8 }]}
                  value={logQueryFilter}
                  onChangeText={(val) => {
                    setLogQueryFilter(val);
                    loadFilteredLogs(logNsFilter, logLevelFilter, val);
                  }}
                  placeholder={t.logsSearchPlaceholder}
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />

                <View style={styles.logBox}>
                  {logs.length === 0 ? (
                    <Text style={styles.mutedText}>{t.logsEmpty}</Text>
                  ) : (
                    logs.map((entry, idx) => (
                      <Text key={`${entry.timestamp}-${idx}`} style={styles.logLine}>
                        [{entry.level}] {entry.namespace}/{entry.pod}: {entry.message}
                      </Text>
                    ))
                  )}
                </View>
              </View>
            </View>
          )}

          {tab === 'nodes' && (
            <View style={styles.section}>
              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.pairingPipelineTitle}</Text>
                <Text style={styles.mutedText}>
                  Controller: {cluster?.controller_state || '—'} · Wi-Fi: {cluster?.wifi_ssid || '—'} · Pending:{' '}
                  {nodes.filter((n) => n.state === 'REGISTERED_PENDING').length}
                </Text>
              </View>

              {nodes.map((node) => {
                const isPending = node.state === 'REGISTERED_PENDING';
                const canShutdown = node.inventory.role !== 'controller' && node.state !== 'SHUTDOWN';
                return (
                  <View key={node.inventory.node_id} style={styles.card}>
                    <View style={styles.rowBetween}>
                      <Text style={styles.cardTitle}>{node.inventory.node_id}</Text>
                      <View style={[styles.statusBadge, isPending ? styles.badgeWarn : styles.badgeOk]}>
                        <Text
                          style={[
                            styles.statusBadgeText,
                            isPending ? styles.badgeWarnText : styles.badgeOkText,
                          ]}
                        >
                          {isPending ? t.pendingApproval : node.state}
                        </Text>
                      </View>
                    </View>
                    <Text style={styles.mutedText}>
                      {node.inventory.role} · {node.inventory.arch} · {node.inventory.cpu_cores} cores ·{' '}
                      {(node.inventory.ram_mb / 1024).toFixed(1)} GB RAM · {node.inventory.disk_gb} GB
                    </Text>
                    {node.bundled_module && (
                      <Text style={styles.moduleLine}>
                        + {node.bundled_module.name} v{node.bundled_module.version}
                      </Text>
                    )}

                    <View style={styles.nodeBtns}>
                      {isPending && (
                        <TouchableOpacity
                          style={styles.primaryBtn}
                          disabled={busyAction === `approve-${node.inventory.node_id}`}
                          onPress={() =>
                            runAction(`approve-${node.inventory.node_id}`, () =>
                              client.approveNode(node.inventory.node_id),
                            )
                          }
                        >
                          <Text style={styles.primaryBtnText}>{t.approveAndInstall}</Text>
                        </TouchableOpacity>
                      )}
                      {!isPending && node.state !== 'SHUTDOWN' && (
                        <TouchableOpacity
                          style={styles.smallBtn}
                          onPress={() =>
                            runAction(`hc-${node.inventory.node_id}`, () =>
                              client.checkNodeHealth(node.inventory.node_id),
                            )
                          }
                        >
                          <Text style={styles.smallBtnText}>
                            {t.nodeHealthCheck} ({node.health_status})
                          </Text>
                        </TouchableOpacity>
                      )}
                      {canShutdown && (
                        <TouchableOpacity
                          style={styles.smallDangerBtn}
                          onPress={() =>
                            runAction(`sd-${node.inventory.node_id}`, () =>
                              client.shutdownNode(node.inventory.node_id),
                            )
                          }
                        >
                          <Text style={styles.smallDangerText}>{t.shutdownNode}</Text>
                        </TouchableOpacity>
                      )}
                    </View>
                  </View>
                );
              })}
            </View>
          )}

          {tab === 'users' && (
            <View style={styles.section}>
              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.createUserTitle}</Text>
                <TextInput
                  style={styles.input}
                  value={newUsername}
                  onChangeText={setNewUsername}
                  placeholder="username"
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={newEmail}
                  onChangeText={setNewEmail}
                  placeholder="email@bitxu.home"
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={newDisplayName}
                  onChangeText={setNewDisplayName}
                  placeholder="Nom complet"
                  placeholderTextColor={palette.inkMuted}
                />
                <View style={styles.nodeBtns}>
                  <TouchableOpacity
                    style={[styles.smallBtn, newRole === 'member' && styles.roleActive]}
                    onPress={() => setNewRole('member')}
                  >
                    <Text style={styles.smallBtnText}>member</Text>
                  </TouchableOpacity>
                  <TouchableOpacity
                    style={[styles.smallBtn, newRole === 'admin' && styles.roleActive]}
                    onPress={() => setNewRole('admin')}
                  >
                    <Text style={styles.smallBtnText}>admin</Text>
                  </TouchableOpacity>
                </View>
                <TouchableOpacity
                  style={[styles.primaryBtn, { marginTop: 10 }]}
                  onPress={() =>
                    runAction('create-user', async () => {
                      await client.createUser({
                        username: newUsername,
                        email: newEmail,
                        display_name: newDisplayName || newUsername,
                        role: newRole,
                      });
                      setNewUsername('');
                      setNewEmail('');
                      setNewDisplayName('');
                    })
                  }
                >
                  <Text style={styles.primaryBtnText}>{t.createUserBtn}</Text>
                </TouchableOpacity>
              </View>

              {users.map((u) => (
                <View key={u.id} style={styles.card}>
                  <View style={styles.rowBetween}>
                    <View>
                      <Text style={styles.boldText}>
                        {u.display_name} (@{u.username})
                      </Text>
                      <Text style={styles.mutedText}>
                        {u.email} · {u.role}
                      </Text>
                    </View>
                    {u.id !== 'admin' && (
                      <TouchableOpacity
                        style={styles.smallDangerBtn}
                        onPress={() => runAction(`del-${u.id}`, () => client.deleteUser(u.id))}
                      >
                        <Text style={styles.smallDangerText}>{t.deleteBtn}</Text>
                      </TouchableOpacity>
                    )}
                  </View>
                </View>
              ))}
            </View>
          )}

          {tab === 'ai' && (
            <View style={styles.section}>
              {/* 0-Retention LLM Gateway */}
              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.llmGatewayTitle}</Text>
                <TextInput
                  style={styles.input}
                  value={llmName}
                  onChangeText={setLlmName}
                  placeholder={t.providerNameLabel}
                  placeholderTextColor={palette.inkMuted}
                />
                <TextInput
                  style={styles.input}
                  value={llmModel}
                  onChangeText={setLlmModel}
                  placeholder={t.modelLabel}
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={llmEndpoint}
                  onChangeText={setLlmEndpoint}
                  placeholder={t.endpointLabel}
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={llmApiKey}
                  onChangeText={setLlmApiKey}
                  placeholder={t.apiKeyLabel}
                  placeholderTextColor={palette.inkMuted}
                  secureTextEntry
                  autoCapitalize="none"
                />
                <TouchableOpacity
                  style={styles.primaryBtn}
                  onPress={() =>
                    runAction('add-llm', async () => {
                      const slug = (llmName || llmModel || 'llm')
                        .toLowerCase()
                        .replace(/[^a-z0-9]+/g, '-');
                      await client.addLlmProvider({
                        id: `${slug}-${Date.now().toString(36)}`,
                        name: llmName || 'ZeroRetention LLM',
                        kind: 'cloud_zero_retention',
                        model: llmModel || 'bitxu-zr',
                        endpoint: llmEndpoint || 'mock://zero-retention',
                        api_key: llmApiKey || 'mock-key',
                      });
                      setLlmName('');
                      setLlmModel('');
                      setLlmApiKey('');
                    })
                  }
                >
                  <Text style={styles.primaryBtnText}>{t.addLlmBtn}</Text>
                </TouchableOpacity>

                <TouchableOpacity
                  style={styles.smallBtn}
                  onPress={() => runAction('activate-bolt', () => client.activateBoltPreset('e4b'))}
                >
                  <Text style={styles.smallBtnText}>{t.boltActivateBtn}</Text>
                </TouchableOpacity>
                {boltBlueprint && (
                  <View style={styles.listRow}>
                    <Text style={styles.boldText}>{t.boltBlueprintTitle}</Text>
                    <Text style={styles.linkMono}>
                      OpenAI: {boltBlueprint.controller_llm.chat_completions_endpoint} · Model: {boltBlueprint.controller_llm.model} · MCP Peers: {boltBlueprint.mcp_federation.length}
                    </Text>
                  </View>
                )}

                {llmProviders.map((p) => (
                  <View key={p.id} style={styles.listRow}>
                    <View style={styles.rowBetween}>
                      <Text style={styles.boldText}>
                        {p.name} ({p.model})
                      </Text>
                      <TouchableOpacity
                        style={styles.smallDangerBtn}
                        onPress={() => runAction(`del-llm-${p.id}`, () => client.deleteLlmProvider(p.id))}
                      >
                        <Text style={styles.smallDangerText}>{t.deleteBtn}</Text>
                      </TouchableOpacity>
                    </View>
                    <Text style={styles.mutedText}>
                      {p.endpoint} · {p.api_key_masked} · {p.zero_retention ? '0-Retention ✓' : 'Standard'}
                    </Text>
                  </View>
                ))}
              </View>

              {/* Human Approvals Queue */}
              <View style={styles.card}>
                <Text style={styles.cardTitle}>
                  {t.approvalsTitle} ({approvals.length})
                </Text>
                {approvals.length === 0 ? (
                  <Text style={styles.mutedText}>{t.approvalsEmpty}</Text>
                ) : (
                  approvals.map((a) => (
                    <View key={a.id} style={styles.listRow}>
                      <Text style={styles.boldText}>
                        {a.server_id}.{a.tool_name} [{a.risk_level}]
                      </Text>
                      <Text style={styles.mutedText}>
                        {a.source_channel} · {a.scope} · {a.reason}
                      </Text>
                      <Text style={styles.linkMono}>{JSON.stringify(a.arguments)}</Text>
                      <View style={styles.nodeBtns}>
                        <TouchableOpacity
                          style={styles.primaryBtn}
                          disabled={busyAction === `apr-${a.id}`}
                          onPress={() =>
                            runAction(`apr-${a.id}`, () => client.approveAgentAction(a.id))
                          }
                        >
                          <Text style={styles.primaryBtnText}>{t.approveBtn}</Text>
                        </TouchableOpacity>
                        <TouchableOpacity
                          style={styles.smallDangerBtn}
                          disabled={busyAction === `rej-${a.id}`}
                          onPress={() =>
                            runAction(`rej-${a.id}`, () => client.rejectAgentAction(a.id))
                          }
                        >
                          <Text style={styles.smallDangerText}>{t.rejectBtn}</Text>
                        </TouchableOpacity>
                      </View>
                    </View>
                  ))
                )}
              </View>

              {/* Agent Chat & Voice Turn */}
              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.askAgentTitle}</Text>
                <TextInput
                  style={styles.input}
                  value={agentInput}
                  onChangeText={setAgentInput}
                  placeholder={t.askAgentPlaceholder}
                  placeholderTextColor={palette.inkMuted}
                />
                <View style={styles.nodeBtns}>
                  <TouchableOpacity
                    style={styles.primaryBtn}
                    onPress={async () => {
                      const q = agentInput.trim() || 'Revisa salut del clúster i MCPs registrats';
                      try {
                        const res = await client.runAutonomousAgent({ instruction: q });
                        const trace = res.tool_trace.map((x) => `${x.server_id}.${x.tool_name}`).join(' → ');
                        setAgentOutput(
                          `${res.reply}${trace ? `\nMCP: ${trace}` : ''}${res.pending_approvals.length ? `\nPendents: ${res.pending_approvals.length}` : ''}`,
                        );
                      } catch (e) {
                        setAgentOutput(e instanceof Error ? e.message : String(e));
                      }
                    }}
                  >
                    <Text style={styles.primaryBtnText}>{t.runAutonomousBtn}</Text>
                  </TouchableOpacity>
                  <TouchableOpacity
                    style={styles.smallBtn}
                    onPress={async () => {
                      if (!agentInput.trim()) return;
                      try {
                        const res = await client.agentChat(agentInput.trim());
                        setAgentOutput(`${res.reply} (${res.provider_used})`);
                      } catch (e) {
                        setAgentOutput(e instanceof Error ? e.message : String(e));
                      }
                    }}
                  >
                    <Text style={styles.smallBtnText}>{t.sendAgentBtn}</Text>
                  </TouchableOpacity>
                  <TouchableOpacity
                    style={styles.smallBtn}
                    onPress={async () => {
                      try {
                        const res = await client.diagnoseClusterWithAgent();
                        setAgentOutput(`[${res.status}] ${res.summary}`);
                      } catch (e) {
                        setAgentOutput(e instanceof Error ? e.message : String(e));
                      }
                    }}
                  >
                    <Text style={styles.smallBtnText}>{t.diagnoseClusterBtn}</Text>
                  </TouchableOpacity>
                  <TouchableOpacity
                    style={styles.smallBtn}
                    onPress={async () => {
                      if (!agentInput.trim()) return;
                      try {
                        const res = await client.agentVoiceTurn(agentInput.trim());
                        setAgentOutput(`🎙 ${res.tts_ready_text}`);
                      } catch (e) {
                        setAgentOutput(e instanceof Error ? e.message : String(e));
                      }
                    }}
                  >
                    <Text style={styles.smallBtnText}>{t.voiceTurnBtn}</Text>
                  </TouchableOpacity>
                </View>
                {agentOutput && <Text style={styles.alertLine}>{agentOutput}</Text>}
              </View>

              {/* Auto-Registered MCP Registry & Simulator */}
              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.mcpRegistryTitle}</Text>
                {mcpServers.map((s) => (
                  <View key={s.server_id} style={styles.listRow}>
                    <View style={styles.rowBetween}>
                      <View style={{ flex: 1 }}>
                        <Text style={styles.boldText}>
                          {s.name} ({s.namespace}) · {s.tools.length} tools
                        </Text>
                        <Text style={styles.linkMono}>
                          {s.server_id} · {s.endpoint} [{s.status}]
                        </Text>
                      </View>
                      {s.server_id !== 'bitxu-os-core' && (
                        <TouchableOpacity
                          style={styles.smallDangerBtn}
                          onPress={() => runAction(`unreg-${s.server_id}`, () => client.unregisterMcpServer(s.server_id))}
                        >
                          <Text style={styles.smallDangerText}>{t.deleteBtn}</Text>
                        </TouchableOpacity>
                      )}
                    </View>
                  </View>
                ))}
                <TextInput
                  style={[styles.input, { marginTop: 8 }]}
                  value={simMcpId}
                  onChangeText={setSimMcpId}
                  placeholder="ID mòdul simulat (ex: domotica-sim)"
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={simMcpName}
                  onChangeText={setSimMcpName}
                  placeholder="Nom servei MCP (ex: Domòtica Local)"
                  placeholderTextColor={palette.inkMuted}
                />
                <TouchableOpacity
                  style={styles.smallBtn}
                  onPress={() =>
                    runAction('sim-mcp-pair', async () => {
                      await client.simulatePairMcp({
                        module_id: simMcpId || 'domotica-sim',
                        name: simMcpName || 'Servei Domòtica Simulat',
                      });
                      setSimMcpId('');
                      setSimMcpName('');
                    })
                  }
                >
                  <Text style={styles.smallBtnText}>{t.simulateMcpPairBtn}</Text>
                </TouchableOpacity>
                {mcpAnnouncements.length > 0 && (
                  <>
                    <Text style={[styles.mutedText, { marginTop: 8, fontWeight: '700' }]}>
                      {t.mcpAnnouncementsTitle}
                    </Text>
                    {mcpAnnouncements.slice(0, 5).map((ev) => (
                      <Text key={ev.event_id} style={styles.mutedText}>
                        • [{ev.action}] {ev.server_id}: {ev.summary}
                      </Text>
                    ))}
                  </>
                )}
              </View>

              {/* Connectors */}
              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.connectorsTitle}</Text>
                {connectors.map((c) => (
                  <View key={c.id} style={styles.listRow}>
                    <View style={styles.rowBetween}>
                      <View style={{ flex: 1 }}>
                        <Text style={styles.boldText}>{c.id}</Text>
                        <Text style={styles.mutedText}>
                          {c.kind} · {c.status} · {c.endpoint}
                        </Text>
                      </View>
                      <TouchableOpacity
                        style={styles.smallBtn}
                        onPress={async () => {
                          try {
                            const out = await client.invokeConnector(c.id, { query: 'bitxu' });
                            setConnectorOutput(JSON.stringify(out));
                          } catch (e) {
                            setConnectorOutput(e instanceof Error ? e.message : String(e));
                          }
                        }}
                      >
                        <Text style={styles.smallBtnText}>{t.testConnectorBtn}</Text>
                      </TouchableOpacity>
                    </View>
                  </View>
                ))}
                {connectorOutput && <Text style={styles.linkMono}>{connectorOutput}</Text>}
              </View>
            </View>
          )}

          {tab === 'backups' && (
            <View style={styles.section}>
              <View style={styles.card}>
                <View style={styles.rowBetween}>
                  <View style={{ flex: 1 }}>
                    <Text style={styles.cardTitle}>{t.meshClustersTitle}</Text>
                    <Text style={styles.mutedText}>{t.meshNoPublicPortsNote}</Text>
                  </View>
                  <TouchableOpacity
                    style={styles.smallBtn}
                    onPress={() => runAction('rep-now', () => client.replicateMeshNow({ passphrase: bkPassphrase }))}
                  >
                    <Text style={styles.smallBtnText}>{t.replicateNowBtn}</Text>
                  </TouchableOpacity>
                </View>

                {meshClusters.map((mc) => (
                  <View key={mc.peer_id} style={styles.listRow}>
                    <View style={styles.rowBetween}>
                      <View style={{ flex: 1 }}>
                        <Text style={styles.boldText}>
                          {mc.label} ({mc.location}) · {mc.no_public_ports ? '0 Ports ✓' : mc.tunnel_mode}
                        </Text>
                        <Text style={styles.mutedText}>
                          {mc.endpoint} · Apps: {mc.auto_replicate_apps.join(', ') || 'cap'}
                        </Text>
                      </View>
                      <TouchableOpacity
                        style={styles.smallBtn}
                        onPress={() => runAction(`disc-${mc.peer_id}`, () => client.discoverMeshClusterBackups(mc.peer_id))}
                      >
                        <Text style={styles.smallBtnText}>
                          {t.discoverBackupsBtn} ({mc.discovered_backup_systems.length})
                        </Text>
                      </TouchableOpacity>
                    </View>
                  </View>
                ))}

                <View style={styles.nodeBtns}>
                  {(['wireguard_mesh', 'outbound_relay', 'direct_lan'] as MeshTunnelMode[]).map((tm) => (
                    <TouchableOpacity
                      key={tm}
                      style={[styles.smallBtn, meshTunnel === tm && styles.roleActive]}
                      onPress={() => setMeshTunnel(tm)}
                    >
                      <Text style={styles.smallBtnText}>{tm}</Text>
                    </TouchableOpacity>
                  ))}
                </View>
                <TextInput
                  style={[styles.input, { marginTop: 8 }]}
                  value={meshLabel}
                  onChangeText={setMeshLabel}
                  placeholder="Nom Clúster (ex: Casa Backup Vault)"
                  placeholderTextColor={palette.inkMuted}
                />
                <TextInput
                  style={styles.input}
                  value={meshLocation}
                  onChangeText={setMeshLocation}
                  placeholder="Ubicació (ex: Casa)"
                  placeholderTextColor={palette.inkMuted}
                />
                <TextInput
                  style={styles.input}
                  value={meshEndpoint}
                  onChangeText={setMeshEndpoint}
                  placeholder="Endpoint túnel (ex: http://10.66.0.2:8080)"
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={meshAppsText}
                  onChangeText={setMeshAppsText}
                  placeholder="Apps rèplica (ex: immich,bitxu-core)"
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={meshToken}
                  onChangeText={setMeshToken}
                  placeholder="Token de malla (X-Bitxu-Mesh-Token)"
                  placeholderTextColor={palette.inkMuted}
                  secureTextEntry
                  autoCapitalize="none"
                />
                <TouchableOpacity
                  style={styles.primaryBtn}
                  onPress={() =>
                    runAction('add-mesh', async () => {
                      await client.upsertMeshCluster({
                        label: meshLabel || 'Casa Backup Vault',
                        location: meshLocation || 'Casa',
                        tunnel_mode: meshTunnel,
                        endpoint: meshEndpoint,
                        mesh_token: meshToken || undefined,
                        auto_discover_backups: true,
                        auto_replicate_apps: meshAppsText
                          .split(',')
                          .map((s) => s.trim())
                          .filter(Boolean),
                      });
                      setMeshLabel('');
                      setMeshEndpoint('');
                      setMeshToken('');
                    })
                  }
                >
                  <Text style={styles.primaryBtnText}>{t.addMeshPeerBtn}</Text>
                </TouchableOpacity>
              </View>

              <View style={styles.card}>
                <View style={styles.rowBetween}>
                  <Text style={styles.cardTitle}>{t.backupTargetsTitle}</Text>
                  <TouchableOpacity
                    style={styles.smallBtn}
                    onPress={() => runAction('sync-rack-disks', () => client.syncRackS3Disks())}
                  >
                    <Text style={styles.smallBtnText}>{t.syncRackDisksBtn}</Text>
                  </TouchableOpacity>
                </View>
                {backupTargets.map((tgt) => {
                  const pct =
                    tgt.quota_bytes && tgt.quota_bytes > 0
                      ? Math.min(100, Math.round(((tgt.used_bytes ?? 0) / tgt.quota_bytes) * 100))
                      : null;
                  const scopeBadge =
                    tgt.scope === 'online'
                      ? t.scopeOnlineLabel
                      : tgt.scope === 'mesh_peer'
                        ? t.scopeMeshLabel
                        : t.scopeLocalLabel;
                  return (
                    <View key={tgt.id} style={styles.listRow}>
                      <View style={styles.rowBetween}>
                        <View style={{ flex: 1 }}>
                          <Text style={styles.boldText}>
                            [{scopeBadge}] {tgt.name}
                          </Text>
                          <Text style={styles.mutedText}>
                            {tgt.kind} · {tgt.bucket || 'local'} {tgt.endpoint ? `· ${tgt.endpoint}` : ''}
                            {tgt.disk_meta ? ` · USB/Disk ${tgt.disk_meta.device_path}` : ''}
                          </Text>
                        </View>
                        {tgt.id !== 'local-default' && (
                          <TouchableOpacity
                            style={styles.smallDangerBtn}
                            onPress={() => runAction(`del-tgt-${tgt.id}`, () => client.deleteBackupTarget(tgt.id))}
                          >
                            <Text style={styles.smallDangerText}>{t.deleteBtn}</Text>
                          </TouchableOpacity>
                        )}
                      </View>
                      {pct !== null && (
                        <>
                          <Text style={styles.mutedText}>
                            {Math.round((tgt.used_bytes ?? 0) / 1048576)} MB /{' '}
                            {((tgt.quota_bytes ?? 0) / 1073741824).toFixed(1)} GB ({pct}% · {tgt.plan_id || 'tier'})
                          </Text>
                          {renderProgressBar(pct)}
                        </>
                      )}
                      {tgt.browser_url && (
                        <Text style={styles.linkMono}>
                          {t.openS3BrowserBtn}: {tgt.browser_url}
                        </Text>
                      )}
                    </View>
                  );
                })}

                <View style={styles.nodeBtns}>
                  <TouchableOpacity
                    style={[styles.smallBtn, bkKind === 'custom_s3' && styles.roleActive]}
                    onPress={() => setBkKind('custom_s3')}
                  >
                    <Text style={styles.smallBtnText}>custom_s3</Text>
                  </TouchableOpacity>
                  <TouchableOpacity
                    style={[styles.smallBtn, bkKind === 'bitxu_managed_s3' && styles.roleActive]}
                    onPress={() => setBkKind('bitxu_managed_s3')}
                  >
                    <Text style={styles.smallBtnText}>bitxu_managed_s3</Text>
                  </TouchableOpacity>
                </View>
                <TextInput
                  style={[styles.input, { marginTop: 8 }]}
                  value={bkName}
                  onChangeText={setBkName}
                  placeholder="Nom destí S3"
                  placeholderTextColor={palette.inkMuted}
                />
                <TextInput
                  style={styles.input}
                  value={bkEndpoint}
                  onChangeText={setBkEndpoint}
                  placeholder="https://s3.meu-domini.com"
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={bkBucket}
                  onChangeText={setBkBucket}
                  placeholder="Bucket (custom_s3)"
                  placeholderTextColor={palette.inkMuted}
                  autoCapitalize="none"
                />
                <TextInput
                  style={styles.input}
                  value={bkSecret}
                  onChangeText={setBkSecret}
                  placeholder="Secret Key / Instance Token"
                  placeholderTextColor={palette.inkMuted}
                  secureTextEntry
                  autoCapitalize="none"
                />
                <TouchableOpacity
                  style={styles.primaryBtn}
                  onPress={() =>
                    runAction('add-bk-tgt', async () => {
                      await client.createBackupTarget({
                        name: bkName || 'S3 Backup',
                        kind: bkKind,
                        endpoint: bkEndpoint,
                        bucket: bkKind === 'custom_s3' ? bkBucket : undefined,
                        secret_key: bkKind === 'custom_s3' ? bkSecret || undefined : undefined,
                        instance_token: bkKind === 'bitxu_managed_s3' ? bkSecret || undefined : undefined,
                      });
                      setBkName('');
                      setBkEndpoint('');
                      setBkSecret('');
                    })
                  }
                >
                  <Text style={styles.primaryBtnText}>{t.addTargetBtn}</Text>
                </TouchableOpacity>
              </View>

              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.backupPoliciesTitle}</Text>
                <TextInput
                  style={styles.input}
                  value={bkPassphrase}
                  onChangeText={setBkPassphrase}
                  placeholder="Passphrase Zero-Knowledge"
                  placeholderTextColor={palette.inkMuted}
                  secureTextEntry
                  autoCapitalize="none"
                />
                {[
                  { id: 'bitxu-core', name: 'Bitxu Control Plane (Core)', filesystem_name: 'bitxu-core-state' },
                  ...installedApps.map((a) => ({
                    id: a.id,
                    name: a.name,
                    filesystem_name: a.filesystem_name || `${a.id}-data`,
                  })),
                ].map((app) => {
                  const pol = backupPolicies.find((p) => p.module_id === app.id);
                  const curTarget = pol?.target_id || backupTargets[0]?.id || 'local-default';
                  const curPeriod: BackupPeriodicity = pol?.periodicity || 'daily';
                  const curEnabled = pol?.enabled ?? false;
                  return (
                    <View key={app.id} style={styles.listRow}>
                      <View style={styles.rowBetween}>
                        <Text style={styles.boldText}>{app.name}</Text>
                        <Text style={styles.mutedText}>
                          {curEnabled ? t.backupEnabledLabel : t.backupDisabledLabel} · {curPeriod}
                        </Text>
                      </View>
                      <Text style={styles.mutedText}>
                        {t.filesystemLabel}: {pol?.filesystem_name || app.filesystem_name} → {curTarget}
                        {pol?.replica_target_ids?.length ? ` + [${pol.replica_target_ids.join(', ')}]` : ''}
                      </Text>
                      {pol?.last_error && <Text style={styles.errorText}>{pol.last_error}</Text>}
                      <View style={styles.nodeBtns}>
                        {backupTargets.map((tgt) => (
                          <TouchableOpacity
                            key={`${app.id}-${tgt.id}`}
                            style={[styles.smallBtn, curTarget === tgt.id && styles.roleActive]}
                            onPress={() =>
                              runAction(`pol-${app.id}-${tgt.id}`, () =>
                                client.upsertBackupPolicy(app.id, {
                                  enabled: true,
                                  target_id: tgt.id,
                                  filesystem_name: pol?.filesystem_name || app.filesystem_name,
                                  periodicity: curPeriod,
                                  retention: pol?.retention || { keep_daily: 7, keep_weekly: 4, keep_monthly: 12 },
                                }),
                              )
                            }
                          >
                            <Text style={styles.smallBtnText}>{tgt.name}</Text>
                          </TouchableOpacity>
                        ))}
                        <TouchableOpacity
                          style={styles.smallBtn}
                          onPress={() =>
                            runAction(`tog-${app.id}`, () =>
                              client.upsertBackupPolicy(app.id, {
                                enabled: !curEnabled,
                                target_id: curTarget,
                                filesystem_name: pol?.filesystem_name || app.filesystem_name,
                                periodicity: curPeriod,
                                retention: pol?.retention || { keep_daily: 7, keep_weekly: 4, keep_monthly: 12 },
                              }),
                            )
                          }
                        >
                          <Text style={styles.smallBtnText}>{t.savePolicyBtn}</Text>
                        </TouchableOpacity>
                        <TouchableOpacity
                          style={styles.primaryBtn}
                          onPress={() =>
                            runAction(`run-bk-${app.id}`, () => client.runAppBackup(app.id, bkPassphrase))
                          }
                        >
                          <Text style={styles.primaryBtnText}>{t.runBackupNowBtn}</Text>
                        </TouchableOpacity>
                      </View>
                    </View>
                  );
                })}
              </View>

              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.backupHistoryTitle}</Text>
                {backupHistory.length === 0 ? (
                  <Text style={styles.mutedText}>0</Text>
                ) : (
                  backupHistory.slice(0, 15).map((h) => (
                    <View key={h.backup_id} style={styles.listRow}>
                      <Text style={styles.boldText}>
                        {h.module_id} ({h.filesystem_name}) → {h.target_id}
                      </Text>
                      <Text style={styles.linkMono}>
                        {h.object_key} · {h.size_bytes} B
                      </Text>
                    </View>
                  ))
                )}
              </View>
            </View>
          )}

          {tab === 'sovereignty' && (
            <View style={styles.section}>
              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.localCaTitle}</Text>
                {tlsStatus && (
                  <>
                    <Text style={styles.mutedText}>{tlsStatus.ca_subject}</Text>
                    <Text style={styles.linkMono}>
                      {t.caFingerprintLabel}: {tlsStatus.fingerprint_sha256.slice(0, 24)}...
                    </Text>
                    <Text style={styles.mutedText}>
                      {t.downloadCaLabel} {client.getCaCertUrl()}
                    </Text>
                  </>
                )}
              </View>

              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.auditChainTitle}</Text>
                {audit ? (
                  <Text style={styles.mutedText}>
                    {audit.report.valid && audit.report.chain_intact ? `✓ ${t.auditChainIntact}` : 'Alert'} ·{' '}
                    {audit.report.total_events} events · #{audit.report.head_hash.slice(0, 12)}
                  </Text>
                ) : (
                  <Text style={styles.mutedText}>—</Text>
                )}
              </View>

              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.dnsRecordsTitle}</Text>
                {dnsRecords.length === 0 ? (
                  <Text style={styles.mutedText}>0</Text>
                ) : (
                  dnsRecords.map((rec) => (
                    <Text key={`${rec.fqdn}-${rec.port}`} style={styles.linkMono}>
                      {rec.fqdn} → {rec.service_name}:{rec.port}
                    </Text>
                  ))
                )}
              </View>

              <View style={styles.card}>
                <Text style={styles.cardTitle}>{t.peersTitle}</Text>
                {instance?.standalone ? (
                  <Text style={styles.mutedText}>{t.standaloneMode}</Text>
                ) : (
                  <Text style={styles.mutedText}>Federated mode</Text>
                )}
                {matrix && matrix.entities.length > 0 && (
                  <View style={{ marginTop: 8, gap: 4 }}>
                    {matrix.entities.map((e) => (
                      <Text key={`${e.microapp_slug}-${e.ambit_id}`} style={styles.mutedText}>
                        • {e.microapp_slug}/{e.ambit_id}: {e.mode} (master: {e.master_instance_id})
                      </Text>
                    ))}
                  </View>
                )}
              </View>
            </View>
          )}
        </>
      )}
    </View>
  );
};

const styles = StyleSheet.create({
  container: { gap: 14 },
  headerCard: {
    backgroundColor: palette.surface,
    borderRadius: radius.lg,
    borderWidth: 1,
    borderColor: palette.border,
    padding: 16,
    gap: 10,
  },
  rowBetween: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    gap: 8,
  },
  serverTitle: { fontSize: 19, fontWeight: '700', color: palette.ink },
  serverMeta: { fontSize: 13, color: palette.inkMuted, marginTop: 2 },
  statusBadge: {
    paddingHorizontal: 10,
    paddingVertical: 4,
    borderRadius: radius.pill,
  },
  badgeOk: { backgroundColor: palette.emeraldLight },
  badgeWarn: { backgroundColor: palette.amberLight },
  statusBadgeText: { fontSize: 12, fontWeight: '700' },
  badgeOkText: { color: palette.emerald },
  badgeWarnText: { color: palette.amber },
  headerActions: { flexDirection: 'row', flexWrap: 'wrap', gap: 8 },
  smallBtn: {
    backgroundColor: palette.paper,
    borderWidth: 1,
    borderColor: palette.border,
    borderRadius: radius.md,
    paddingHorizontal: 10,
    paddingVertical: 7,
  },
  roleActive: {
    borderColor: palette.emerald,
    backgroundColor: palette.emeraldLight,
  },
  smallBtnText: { fontSize: 12, fontWeight: '600', color: palette.ink },
  smallDangerBtn: {
    backgroundColor: palette.dangerLight,
    borderWidth: 1,
    borderColor: palette.dangerBorder,
    borderRadius: radius.md,
    paddingHorizontal: 10,
    paddingVertical: 7,
  },
  smallDangerText: { fontSize: 12, fontWeight: '600', color: palette.danger },
  errorBox: {
    backgroundColor: palette.dangerLight,
    borderRadius: radius.md,
    borderWidth: 1,
    borderColor: palette.dangerBorder,
    padding: 12,
  },
  errorText: { fontSize: 13, color: palette.danger },
  tabBar: {
    flexDirection: 'row',
    backgroundColor: palette.surfaceMuted,
    borderRadius: radius.md,
    padding: 4,
    gap: 4,
  },
  tabItem: {
    paddingHorizontal: 11,
    paddingVertical: 8,
    alignItems: 'center',
    borderRadius: radius.sm,
  },
  tabItemActive: { backgroundColor: palette.surface },
  tabText: { fontSize: 12, fontWeight: '600', color: palette.inkMuted },
  tabTextActive: { color: palette.ink },
  section: { gap: 12 },
  metricsGrid: { flexDirection: 'row', flexWrap: 'wrap', gap: 10 },
  metricCard: {
    flexBasis: '48%',
    flexGrow: 1,
    backgroundColor: palette.surface,
    borderRadius: radius.md,
    borderWidth: 1,
    borderColor: palette.border,
    padding: 14,
  },
  metricVal: { fontSize: 22, fontWeight: '700', color: palette.emerald },
  metricLbl: { fontSize: 12, color: palette.inkMuted, marginTop: 2 },
  barTrack: {
    height: 6,
    borderRadius: radius.pill,
    backgroundColor: palette.surfaceMuted,
    overflow: 'hidden',
    marginTop: 8,
  },
  barFill: { height: '100%', borderRadius: radius.pill },
  card: {
    backgroundColor: palette.surface,
    borderRadius: radius.md,
    borderWidth: 1,
    borderColor: palette.border,
    padding: 14,
    gap: 6,
  },
  cardTitle: { fontSize: 15, fontWeight: '700', color: palette.ink },
  boldText: { fontSize: 14, fontWeight: '600', color: palette.ink },
  mutedText: { fontSize: 13, color: palette.inkMuted },
  moduleLine: { fontSize: 13, fontWeight: '600', color: palette.emerald },
  podLine: { fontSize: 12, color: palette.inkMuted, marginTop: 3, fontFamily: 'monospace' },
  alertLine: { fontSize: 13, color: palette.ink },
  listRow: { paddingVertical: 8, borderTopWidth: 1, borderTopColor: palette.border, gap: 4 },
  linkMono: { fontSize: 12, color: palette.emerald, marginTop: 2 },
  nodeBtns: { flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginTop: 6 },
  chipRow: { flexDirection: 'row', gap: 6, paddingVertical: 6 },
  logBox: {
    backgroundColor: '#070B14',
    borderRadius: radius.md,
    padding: 10,
    gap: 4,
    maxHeight: 340,
  },
  logLine: {
    fontSize: 11.5,
    color: '#E2E8F0',
    fontFamily: 'monospace',
  },
  primaryBtn: {
    backgroundColor: palette.emerald,
    borderRadius: radius.md,
    paddingVertical: 11,
    paddingHorizontal: 14,
    alignItems: 'center',
  },
  primaryBtnText: { color: '#FFFFFF', fontSize: 13, fontWeight: '700' },
  input: {
    backgroundColor: palette.paper,
    borderWidth: 1,
    borderColor: palette.border,
    borderRadius: radius.md,
    paddingHorizontal: 12,
    paddingVertical: 9,
    fontSize: 14,
    color: palette.ink,
    marginBottom: 8,
  },
});
