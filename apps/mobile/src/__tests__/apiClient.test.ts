import { afterEach, describe, expect, it, vi } from 'vitest';
import { BitxuControllerClient } from '../services/api';

describe('BitxuControllerClient JWT & Observability/Catalog endpoints', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('injects Authorization Bearer header and handles 401 cleanly', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce({
        ok: false,
        status: 401,
        text: async () => JSON.stringify({ error: 'unauthorized' }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () => JSON.stringify({ providers: [{ id: 'zr', zero_retention: true }] }),
      });
    vi.stubGlobal('fetch', fetchMock);

    const client = new BitxuControllerClient('http://127.0.0.1:8080');
    await expect(client.listLlmProviders()).rejects.toMatchObject({
      status: 401,
    });

    client.setAuthToken('jwt-token-xyz');
    const res = await client.listLlmProviders();
    expect(res.providers).toHaveLength(1);
    const secondCallInit = fetchMock.mock.calls[1][1] as RequestInit;
    expect((secondCallInit.headers as Record<string, string>).Authorization).toBe(
      'Bearer jwt-token-xyz',
    );
  });

  it('queries cluster metrics, namespace-filtered logs, installed apps, and installs pluggable modules', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            cluster: { pods_total: 8, pods_running: 8, cpu_usage_percent: 18.2 },
            namespaces: [{ namespace: 'mod-immich', pods_total: 4, pods_running: 4, pods: [] }],
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            backend: 'victorialogs',
            engine: 'VictoriaLogs + Fluent Bit',
            total: 1,
            logs: [{ namespace: 'mod-immich', pod: 'immich-server-0', level: 'INFO', message: 'Ready' }],
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () => JSON.stringify({ total: 1, apps: [{ id: 'immich', namespace: 'mod-immich' }] }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 201,
        text: async () => JSON.stringify({ installed: { manifest: { id: 'mediateca' } } }),
      });
    vi.stubGlobal('fetch', fetchMock);

    const client = new BitxuControllerClient('http://127.0.0.1:8080', 'tok');
    const metrics = await client.getClusterMetrics();
    expect(metrics.cluster.pods_total).toBe(8);
    expect(metrics.namespaces[0].namespace).toBe('mod-immich');

    const logs = await client.queryClusterLogs({ namespace: 'mod-immich', level: 'INFO', limit: 25 });
    expect(logs.total).toBe(1);
    expect(String(fetchMock.mock.calls[1][0])).toContain('/api/cluster/logs?namespace=mod-immich&level=INFO&limit=25');

    const apps = await client.listInstalledApps();
    expect(apps.total).toBe(1);

    await client.installModule('mediateca');
    expect(String(fetchMock.mock.calls[3][0])).toContain('/api/modules/install');
  });

  it('fetches GitHub autodiscovery Marketplace and checks/applies module updates', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () => JSON.stringify({ discovered_count: 1, rejected: [] }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            total: 1,
            items: [{ id: 'notes', source: 'github', placement: 'base_server', namespace: 'mod-notes' }],
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            updates_available: 1,
            compatible_updates: 1,
            modules: [{ module_id: 'hello-bitxu', current_version: '1.0.0', best_compatible_version: '1.1.0' }],
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () => JSON.stringify({ upgraded: { manifest: { version: '1.1.0' } } }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({ onboarding_completed: true, onboarding_pod_active: false }),
      });
    vi.stubGlobal('fetch', fetchMock);

    const client = new BitxuControllerClient('http://127.0.0.1:8080', 'tok');
    const sync = await client.syncGithubMarketplace();
    expect(sync.discovered_count).toBe(1);

    const mp = await client.getMarketplace({ q: 'notes' });
    expect(mp.items[0].placement).toBe('base_server');

    const upd = await client.checkModuleUpdates();
    expect(upd.updates_available).toBe(1);

    await client.applyModuleUpdate('hello-bitxu', '1.1.0');
    expect(String(fetchMock.mock.calls[3][0])).toContain('/api/updates/hello-bitxu/apply');

    const ob = await client.completeModuleOnboarding('mediateca', { library: 'Casa' });
    expect(ob.onboarding_completed).toBe(true);
    expect(String(fetchMock.mock.calls[4][0])).toContain('/api/modules/mediateca/onboarding/complete');
  });

  it('manages S3 backup targets, per-app filesystem policies, and runs backups', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            targets: [{ id: 'rack-s3', name: 'Bitxu S3 Vault', kind: 'rack_s3', prefix: 'bitxu', has_credentials: false, browser_url: 'https://s3.bitxu.home/ui', created_at: '2026-12-13T00:00:00Z' }],
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            policy: {
              module_id: 'mediateca',
              app_name: 'Mediateca Sobirana',
              filesystem_name: 'mediateca-media',
              enabled: true,
              target_id: 'rack-s3',
              periodicity: 'daily',
              schedule_hours: 24,
              retention: { keep_daily: 7, keep_weekly: 4, keep_monthly: 12 },
            },
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 201,
        text: async () =>
          JSON.stringify({
            backup: {
              backup_id: 'bkp_123',
              module_id: 'mediateca',
              filesystem_name: 'mediateca-media',
              target_id: 'rack-s3',
              object_key: 'bitxu/mediateca/mediateca-media/snap.bitxubak',
              size_bytes: 512,
              pruned_count: 0,
              created_at: '2026-12-13T00:00:00Z',
              ciphertext_sha256: 'abc',
            },
          }),
      });
    vi.stubGlobal('fetch', fetchMock);

    const client = new BitxuControllerClient('http://127.0.0.1:8080', 'tok');
    const tgts = await client.listBackupTargets();
    expect(tgts.targets[0].id).toBe('rack-s3');

    const pol = await client.upsertBackupPolicy('mediateca', {
      enabled: true,
      target_id: 'rack-s3',
      filesystem_name: 'mediateca-media',
      periodicity: 'daily',
      retention: { keep_daily: 7, keep_weekly: 4, keep_monthly: 12 },
    });
    expect(pol.policy.filesystem_name).toBe('mediateca-media');

    const run = await client.runAppBackup('mediateca', 'sovereign-pass');
    expect(run.backup.object_key).toContain('mediateca-media');
  });

  it('syncs rack USB disks, links multi-site mesh peers, and activates NVIDIA BOLT OpenAI preset', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            synced: [{ id: 'rack-s3-usb-4tb', name: 'Rack USB 4TB', kind: 'rack_s3', scope: 'local', prefix: 'bitxu', has_credentials: false, created_at: '2026-12-13T00:00:00Z' }],
            targets: [{ id: 'rack-s3-usb-4tb', name: 'Rack USB 4TB', kind: 'rack_s3', scope: 'local', prefix: 'bitxu', has_credentials: false, created_at: '2026-12-13T00:00:00Z' }],
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 201,
        text: async () =>
          JSON.stringify({
            cluster: {
              peer_id: 'casa-vault',
              label: 'Casa Backup Vault',
              location: 'Casa',
              tunnel_mode: 'wireguard_mesh',
              endpoint: 'http://10.66.0.2:8080',
              no_public_ports: true,
              has_mesh_token: true,
              discovered_backup_systems: [],
              auto_replicate_apps: ['immich'],
              auto_replicate_enabled: true,
              schedule_hours: 24,
              status: 'connected',
              created_at: '2026-12-13T00:00:00Z',
            },
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            provider: { id: 'nvidia-bolt', name: 'NVIDIA BOLT', kind: 'local_cluster', model: 'nemotron-3.5-bolt:e4b', endpoint: 'http://bolt.bitxu.home:11434/v1', api_key_masked: 'none', zero_retention: true, priority: 1, enabled: true },
            openai_endpoints: { chat_completions: '/v1/chat/completions', models: '/v1/models' },
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            architecture: 'patron_agent -> embedded_bolt_openai_api + federated_mesh_mcp',
            controller_llm: { provider_id: 'nvidia-bolt', bolt_active: true, model: 'nemotron-3.5-bolt:e4b', openai_base_url: '/v1', chat_completions_endpoint: '/v1/chat/completions', models_endpoint: '/v1/models', zero_retention: true, supports_tool_calling: true },
            mcp_federation: [{ cluster_id: 'oficina', role: 'local_controller', mcp_url: 'http://127.0.0.1:8080/mcp', no_public_ports: true }],
            patron_agent_blueprint: {},
          }),
      });
    vi.stubGlobal('fetch', fetchMock);

    const client = new BitxuControllerClient('http://127.0.0.1:8080', 'tok');
    const synced = await client.syncRackS3Disks();
    expect(synced.synced[0].scope).toBe('local');

    const peer = await client.upsertMeshCluster({
      label: 'Casa Backup Vault',
      location: 'Casa',
      tunnel_mode: 'wireguard_mesh',
      endpoint: 'http://10.66.0.2:8080',
      auto_replicate_apps: ['immich'],
    });
    expect(peer.cluster.no_public_ports).toBe(true);

    const bolt = await client.activateBoltPreset('e4b');
    expect(bolt.provider.model).toBe('nemotron-3.5-bolt:e4b');
    expect(bolt.openai_endpoints.chat_completions).toBe('/v1/chat/completions');

    const bp = await client.getMultiClusterBlueprint();
    expect(bp.controller_llm.bolt_active).toBe(true);
  });

  it('auto-registers MCP servers, simulates pairing, and runs autonomous diagnosis', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce({
        ok: true,
        status: 201,
        text: async () =>
          JSON.stringify({
            server: {
              server_id: 'mod-domotica-sim',
              module_id: 'domotica-sim',
              name: 'Domòtica Local',
              namespace: 'mod-domotica-sim',
              kind: 'simulated_module',
              endpoint: 'sim://mod-domotica-sim/mcp',
              has_auth_token: false,
              capabilities: ['health'],
              tools: [{ name: 'domotica_sim_health', description: 'Salut', mutating: false, risk_level: 'read' }],
              status: 'simulated',
              source: 'simulated_pair',
              registered_at: '2026-12-13T00:00:00Z',
            },
            announcement: {
              event_id: 'ev1',
              server_id: 'mod-domotica-sim',
              name: 'Domòtica Local',
              action: 'simulated_pair',
              tools_count: 1,
              summary: 'Registrat',
              timestamp: '2026-12-13T00:00:00Z',
            },
            agent_acknowledged: true,
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            servers: [{ server_id: 'bitxu-os-core', name: 'Bitxu OS', namespace: 'bitxu-system', kind: 'os_core', endpoint: 'http://127.0.0.1:8080/mcp', has_auth_token: false, capabilities: [], tools: [], status: 'online', source: 'system', registered_at: '2026-12-13T00:00:00Z' }],
            announcements: [],
            total_tools: 26,
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            reply: 'Tot correcte',
            mode: 'llm_tool_loop',
            provider_used: 'nvidia-bolt',
            model: 'nemotron-3.5-bolt:e4b',
            steps: 1,
            tool_trace: [{ step: 1, server_id: 'bitxu-os-core', tool_name: 'cluster_health', status: 'ok' }],
            pending_approvals: [],
            servers_consulted: ['bitxu-os-core'],
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            status: 'healthy',
            summary: '1 servidor MCP revisat',
            findings: [],
            module_mcps_checked: [],
          }),
      });
    vi.stubGlobal('fetch', fetchMock);

    const client = new BitxuControllerClient('http://127.0.0.1:8080', 'tok');
    const sim = await client.simulatePairMcp({ module_id: 'domotica-sim', name: 'Domòtica Local' });
    expect(sim.agent_acknowledged).toBe(true);

    const reg = await client.getAgentMcpRegistry();
    expect(reg.total_tools).toBe(26);

    const run = await client.runAutonomousAgent({ instruction: 'Revisa salut' });
    expect(run.tool_trace[0].tool_name).toBe('cluster_health');

    const diag = await client.diagnoseClusterWithAgent();
    expect(diag.status).toBe('healthy');
  });

  it('manages persistent human approvals and agentic file repository', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            pending_count: 1,
            approvals: [
              {
                id: 'apr-1',
                status: 'pending',
                server_id: 'bitxu-os-core',
                tool_name: 'fs_delete_file',
                risk_level: 'destructive',
                arguments: { zone: 'shared', path: 'old.txt' },
                reason: 'Cal aprovació',
                source_channel: 'telegram',
                scope: 'personal',
                created_at: '2026-12-27T00:00:00Z',
                expires_at: '2026-12-30T00:00:00Z',
              },
            ],
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            approval: {
              id: 'apr-1',
              status: 'approved',
              server_id: 'bitxu-os-core',
              tool_name: 'fs_delete_file',
              risk_level: 'destructive',
              arguments: { zone: 'shared', path: 'old.txt' },
              reason: 'Cal aprovació',
              source_channel: 'telegram',
              scope: 'personal',
              created_at: '2026-12-27T00:00:00Z',
              expires_at: '2026-12-30T00:00:00Z',
            },
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 201,
        text: async () =>
          JSON.stringify({
            backend: 'rack_s3',
            ingested_event: true,
            file: {
              scope: 'llar',
              zone: 'inbox',
              path: 'nota.md',
              key: 'llar/inbox/nota.md',
              size_bytes: 5,
              sha256: 'abc',
              mime_type: 'text/markdown; charset=utf-8',
              modified_at: '2026-12-27T00:00:00Z',
            },
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 201,
        text: async () =>
          JSON.stringify({
            token: 'tok.sig',
            url: '/api/agent/files/share/tok.sig',
            expires_at: '2026-12-27T01:00:00Z',
          }),
      });
    vi.stubGlobal('fetch', fetchMock);

    const client = new BitxuControllerClient('http://127.0.0.1:8080', 'tok');
    const list = await client.listAgentApprovals('pending');
    expect(list.pending_count).toBe(1);
    const approved = await client.approveAgentAction('apr-1', 'ok');
    expect(approved.approval.status).toBe('approved');
    const written = await client.writeAgentFile({
      scope: 'llar',
      zone: 'inbox',
      path: 'nota.md',
      content_text: 'hola!',
    });
    expect(written.ingested_event).toBe(true);
    const share = await client.createAgentFileShareLink({
      scope: 'llar',
      zone: 'inbox',
      path: 'nota.md',
    });
    expect(share.url).toContain('/api/agent/files/share/');
  });

  it('queries and pushes to the controller Llull global index', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            ok: true,
            id: 'file:llar/shared/resum.json',
            action: 'INDEX',
            index: 'bitxu-global',
            pushed_to_llull: true,
          }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () =>
          JSON.stringify({
            engine: 'llull',
            index: 'bitxu-global',
            query: 'resum',
            total_hits: 1,
            hits: [{ id: 'file:llar/shared/resum.json', score: 0.98, fields: { title: 'resum.json', module_id: 's3', scope: 'llar', zone: 'shared' } }],
          }),
      });
    vi.stubGlobal('fetch', fetchMock);

    const client = new BitxuControllerClient('http://127.0.0.1:8080', 'tok');
    const idx = await client.indexGlobalDocument({
      id: 'file:llar/shared/resum.json',
      title: 'resum.json',
      content: '167.50 EUR',
      module_id: 's3',
      scope: 'llar',
      zone: 'shared',
    });
    expect(idx.pushed_to_llull).toBe(true);
    const search = await client.globalSearch({ q: 'resum', scope: 'llar' });
    expect(search.engine).toBe('llull');
    expect(search.index).toBe('bitxu-global');
    expect(search.hits).toHaveLength(1);
  });
});
