import React, { useCallback, useEffect, useMemo, useState } from 'react';
import {
  ActivityIndicator,
  StyleSheet,
  Text,
  TextInput,
  TouchableOpacity,
  View,
} from 'react-native';
import { Dictionary } from '../i18n';
import {
  AgentConnectorItem,
  ApiError,
  AuditResponse,
  BitxuControllerClient,
  BitxuUserItem,
  ClusterHealthResponse,
  ClusterStatusResponse,
  DnsRecordItem,
  InstanceInfoResponse,
  LlmProviderItem,
  ManagedNodeItem,
  SovereigntyMatrixResponse,
  TlsStatusResponse,
} from '../services/api';
import { palette, radius } from '../theme';
import { MinimalistPhoneScreen } from './MinimalistPhoneScreen';

type DashboardTab = 'overview' | 'nodes' | 'users' | 'ai' | 'sovereignty';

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
  const [nodes, setNodes] = useState<ManagedNodeItem[]>([]);
  const [users, setUsers] = useState<BitxuUserItem[]>([]);
  const [dnsRecords, setDnsRecords] = useState<DnsRecordItem[]>([]);
  const [audit, setAudit] = useState<AuditResponse | null>(null);
  const [matrix, setMatrix] = useState<SovereigntyMatrixResponse | null>(null);
  const [tlsStatus, setTlsStatus] = useState<TlsStatusResponse | null>(null);
  const [llmProviders, setLlmProviders] = useState<LlmProviderItem[]>([]);
  const [connectors, setConnectors] = useState<AgentConnectorItem[]>([]);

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

  const refreshAll = useCallback(async () => {
    setErrorMsg(null);
    try {
      const [instRes, clRes, hlRes, nodesRes, usersRes, dnsRes, auditRes, matRes, tlsRes, llmRes, connRes] =
        await Promise.all([
          client.getInstanceInfo(),
          client.getClusterStatus(),
          client.getClusterHealth(),
          client.listNodes(),
          client.listUsers(),
          client.listDnsRecords(),
          client.getPairingAudit(),
          client.getSovereigntyMatrix(),
          client.getTlsStatus(),
          client.listLlmProviders(),
          client.listAgentConnectors(),
        ]);
      setAuthNeeded(false);
      setInstance(instRes);
      setCluster(clRes);
      setHealth(hlRes);
      setNodes(nodesRes.nodes);
      setUsers(usersRes.users);
      setDnsRecords(dnsRes.records);
      setAudit(auditRes);
      setMatrix(matRes);
      setTlsStatus(tlsRes);
      setLlmProviders(llmRes.providers);
      setConnectors(connRes.connectors);
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        setAuthNeeded(true);
      } else {
        setErrorMsg(err instanceof Error ? err.message : String(err));
      }
    } finally {
      setLoading(false);
    }
  }, [client]);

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
      <View style={styles.tabBar}>
        {(
          [
            ['overview', t.tabOverview],
            ['nodes', t.tabNodes],
            ['users', t.tabUsers],
            ['ai', t.tabAi],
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
      </View>

      {loading ? (
        <ActivityIndicator size="large" color={palette.emerald} style={{ marginVertical: 24 }} />
      ) : (
        <>
          {tab === 'overview' && cluster && (
            <View style={styles.section}>
              <View style={styles.metricsGrid}>
                <View style={styles.metricCard}>
                  <Text style={styles.metricVal}>{cluster.summary.nodes_total}</Text>
                  <Text style={styles.metricLbl}>{t.nodesLabel}</Text>
                </View>
                <View style={styles.metricCard}>
                  <Text style={styles.metricVal}>{cluster.summary.total_cpu_cores}</Text>
                  <Text style={styles.metricLbl}>{t.cpuLabel}</Text>
                </View>
                <View style={styles.metricCard}>
                  <Text style={styles.metricVal}>
                    {(cluster.summary.total_ram_mb / 1024).toFixed(1)} GB
                  </Text>
                  <Text style={styles.metricLbl}>{t.ramLabel}</Text>
                </View>
                <View style={styles.metricCard}>
                  <Text style={styles.metricVal}>{cluster.summary.total_disk_gb} GB</Text>
                  <Text style={styles.metricLbl}>{t.diskLabel}</Text>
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
                  {t.modulesLabel} ({cluster.modules.length})
                </Text>
                {cluster.modules.length === 0 ? (
                  <Text style={styles.mutedText}>0</Text>
                ) : (
                  cluster.modules.map((m) => (
                    <View key={m.manifest.id} style={styles.listRow}>
                      <Text style={styles.boldText}>
                        {m.manifest.name} v{m.manifest.version}
                      </Text>
                      <Text style={styles.mutedText}>Node: {m.target_node_id}</Text>
                      {m.setup_wizard_url && (
                        <Text style={styles.linkMono}>
                          {t.setupWizardLink}: {m.setup_wizard_url}
                        </Text>
                      )}
                    </View>
                  ))
                )}
              </View>
            </View>
          )}

          {tab === 'nodes' && (
            <View style={styles.section}>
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
                      if (!agentInput.trim()) return;
                      try {
                        const res = await client.agentChat(agentInput.trim());
                        setAgentOutput(`${res.reply} (${res.provider_used})`);
                      } catch (e) {
                        setAgentOutput(e instanceof Error ? e.message : String(e));
                      }
                    }}
                  >
                    <Text style={styles.primaryBtnText}>{t.sendAgentBtn}</Text>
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
    flex: 1,
    paddingVertical: 8,
    alignItems: 'center',
    borderRadius: radius.sm,
  },
  tabItemActive: { backgroundColor: palette.surface },
  tabText: { fontSize: 11, fontWeight: '600', color: palette.inkMuted },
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
  alertLine: { fontSize: 13, color: palette.ink },
  listRow: { paddingVertical: 6, borderTopWidth: 1, borderTopColor: palette.border },
  linkMono: { fontSize: 12, color: palette.emerald, marginTop: 2 },
  nodeBtns: { flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginTop: 6 },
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
