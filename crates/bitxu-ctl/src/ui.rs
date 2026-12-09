pub fn render_dashboard_html() -> &'static str {
    r#"<!doctype html>
<html lang="ca">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Bitxu Control — Panell Sobirà</title>
  <style>
    :root {
      --bg: #070b14;
      --panel: #0f172a;
      --card: #111827;
      --border: #1e293b;
      --text: #f8fafc;
      --muted: #94a3b8;
      --accent: #f59e0b;
      --ok: #10b981;
      --warn: #f97316;
      --err: #ef4444;
    }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Inter, sans-serif;
      background: radial-gradient(circle at top, #172033 0%, var(--bg) 60%);
      color: var(--text);
      line-height: 1.5;
      min-height: 100vh;
    }
    .wrap { max-width: 1180px; margin: 0 auto; padding: 24px 18px 64px; }
    header {
      display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap;
      gap: 12px; padding-bottom: 16px; margin-bottom: 20px; border-bottom: 1px solid var(--border);
    }
    .brand { display: flex; align-items: center; gap: 10px; font-weight: 800; font-size: 18px; }
    .dot { width: 10px; height: 10px; border-radius: 999px; background: var(--accent); box-shadow: 0 0 12px var(--accent); }
    .motto { color: var(--muted); font-size: 13px; font-weight: 500; }
    .badges { display: flex; gap: 8px; flex-wrap: wrap; }
    .pill {
      font-size: 12px; font-weight: 700; padding: 4px 10px; border-radius: 999px;
      border: 1px solid var(--border); background: var(--panel); color: var(--muted);
    }
    .pill.ok { color: #a7f3d0; border-color: #065f46; background: #064e3b; }
    .pill.warn { color: #fed7aa; border-color: #9a3412; background: #431407; }
    .kpis { display: grid; gap: 12px; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); margin-bottom: 20px; }
    .kpi { background: var(--card); border: 1px solid var(--border); border-radius: 14px; padding: 14px 16px; }
    .kpi-label { font-size: 11px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.05em; font-weight: 700; }
    .kpi-val { font-size: 24px; font-weight: 800; color: var(--accent); margin-top: 2px; }
    .grid { display: grid; gap: 16px; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); }
    .card {
      background: rgba(17, 24, 39, 0.94); border: 1px solid var(--border); border-radius: 16px;
      padding: 18px; margin-bottom: 16px;
    }
    h2 { margin: 0 0 12px; font-size: 16px; letter-spacing: -0.01em; }
    label { display: block; font-size: 12px; color: var(--muted); margin-bottom: 4px; font-weight: 600; }
    input, select {
      width: 100%; padding: 9px 11px; border-radius: 8px; border: 1px solid #334155;
      background: #090e1a; color: var(--text); font-size: 13px; margin-bottom: 10px;
    }
    .row { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
    button, .btn {
      background: var(--accent); color: #090d16; border: none; border-radius: 8px;
      padding: 8px 14px; font-weight: 700; font-size: 13px; cursor: pointer; text-decoration: none;
      display: inline-block;
    }
    button.sec { background: #1e293b; color: var(--text); border: 1px solid #334155; }
    button.danger { background: #7f1d1d; color: #fecaca; }
    .list-item {
      border: 1px solid var(--border); background: #0b1120; border-radius: 10px;
      padding: 10px 12px; margin-bottom: 8px; display: flex; justify-content: space-between;
      align-items: center; gap: 10px; flex-wrap: wrap;
    }
    .meta { font-size: 12px; color: var(--muted); }
    .banner {
      padding: 10px 14px; border-radius: 10px; margin-bottom: 14px; font-size: 13px;
      border: 1px solid var(--border); background: #0f172a;
    }
    .banner.err { background: #450a0a; border-color: #ef4444; color: #fecaca; }
    .banner.ok { background: #064e3b; border-color: #10b981; color: #d1fae5; }
    .banner.warn { background: #431407; border-color: #f97316; color: #fed7aa; }
    code { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 12px; color: #fde68a; }
  </style>
</head>
<body>
  <div class="wrap">
    <header>
      <div>
        <div class="brand"><span class="dot"></span> Bitxu Control</div>
        <div class="motto">Posem les coses al seu lloc. Desconnectar està a les teves mans.</div>
      </div>
      <div class="badges" id="header-badges"></div>
      <a class="btn" href="/phone">Telèfon Minimalista</a>
    </header>

    <div id="feedback"></div>
    <div id="health-alerts"></div>
    <div class="kpis" id="kpis"></div>

    <div class="grid">
      <section class="card">
        <h2>1. Emparellament Wi-Fi del Controlador</h2>
        <p class="meta">Simula l'emparellament BLE inicial des de l'app mòbil o força una caiguda de xarxa per provar el mode recuperació.</p>
        <label for="ssid">Nom de la xarxa Wi-Fi (SSID)</label>
        <input id="ssid" type="text" value="CasaBitxu" />
        <label for="wifipass">Contrasenya Wi-Fi</label>
        <input id="wifipass" type="password" value="bitxu-local-secret" />
        <div class="row">
          <button onclick="provisionWifi()">Emparellar Wi-Fi</button>
          <button class="sec" onclick="postAction('/api/pairing/wifi-loss', {})">Simular Caiguda Wi-Fi</button>
          <button class="sec" onclick="postAction('/api/pairing/wifi-restore', {})">Restaurar Wi-Fi</button>
        </div>
      </section>

      <section class="card">
        <h2>2. Nodes Apilables (Aprovació i Recursos)</h2>
        <p class="meta">Els nous nodes es registren pendents. En aprovar-los s'agreguen CPU/RAM/disc, DNS i pods.</p>
        <div class="row" style="margin-bottom: 12px;">
          <button class="sec" onclick="registerDemoNode()">+ Simular Node Apilable (hello-bitxu v1.0.0)</button>
          <button class="sec" onclick="postAction('/api/nodes/health-check', {})">Comprovar Salut Nodes</button>
        </div>
        <div id="nodes-list"></div>
      </section>
    </div>

    <div class="grid">
      <section class="card">
        <h2>3. Mòduls Instal·lats i Control de Requisits</h2>
        <div id="modules-list"></div>
      </section>

      <section class="card">
        <h2>4. Directori d'Usuaris i DNS Intern</h2>
        <div class="row">
          <div style="flex:1; min-width: 120px;">
            <label for="u-user">Usuari</label>
            <input id="u-user" type="text" placeholder="laia" />
          </div>
          <div style="flex:1; min-width: 140px;">
            <label for="u-email">Correu</label>
            <input id="u-email" type="email" placeholder="laia@bitxu.home" />
          </div>
        </div>
        <div class="row">
          <div style="flex:1; min-width: 140px;">
            <label for="u-name">Nom</label>
            <input id="u-name" type="text" placeholder="Laia Puig" />
          </div>
          <div style="width: 120px;">
            <label for="u-role">Rol</label>
            <select id="u-role">
              <option value="member">member</option>
              <option value="admin">admin</option>
            </select>
          </div>
        </div>
        <button onclick="createUser()" style="margin-bottom: 12px;">Crear Usuari</button>
        <div id="users-list"></div>
        <h3 style="font-size:14px; margin: 14px 0 8px;">Rutes DNS Internes</h3>
        <div id="dns-list"></div>
      </section>
    </div>

    <section class="card">
      <h2>5. Auditoria d'Emparellament (Cadena de Hashes SHA-256)</h2>
      <div id="audit-summary" class="banner">Carregant traça d'auditoria...</div>
      <div id="audit-list"></div>
    </section>

    <div class="grid">
      <section class="card">
        <h2>6. Tauler de Sobirania (*.is.bitxu.com) i Backup ZK</h2>
        <div id="sovereignty-list"></div>
        <div class="row" style="margin-top:10px;">
          <button class="sec" onclick="createZkBackup()">Crear Backup Zero-Knowledge</button>
        </div>
      </section>

      <section class="card">
        <h2>7. Passarel·la LLM (0-Retention) i Agent Sobirà</h2>
        <div id="llm-list" style="margin-bottom:10px;"></div>
        <div class="row">
          <input id="agent-prompt" type="text" placeholder="Pregunta a l'Agent Sobirà..." style="flex:1; margin-bottom:0;" />
          <button onclick="askSovereignAgent()">Enviar</button>
        </div>
        <div id="agent-out" class="meta" style="margin-top:8px;"></div>
      </section>
    </div>

    <div class="grid">
      <section class="card">
        <h2>8. Instància Autònoma i Federació de Parells (Peers)</h2>
        <p class="meta">Cada instància (Casa, VPS propi o *.is.bitxu.com) opera 100% sola. Pots federar parells de manera opcional.</p>
        <div id="instance-summary" class="banner">Carregant estat d'instància...</div>
        <div id="peers-list"></div>
      </section>

      <section class="card">
        <h2>9. Packs de Sobirania</h2>
        <p class="meta">Pack Llar, Pack Pime i Pack Arquitectura amb validació agregada de maquinari i perfil.</p>
        <div class="list-item"><div><strong>Pack Llar</strong><div class="meta">Immich, Jellyfin, Navidrome, Vaultwarden, Kiosko, Patron</div></div><span class="pill">home</span></div>
        <div class="list-item"><div><strong>Pack Professional / Pime</strong><div class="meta">Authentik, Stalwart Mail, Nextcloud + Collabora, Vaultwarden, n8n, Llull</div></div><span class="pill">vps / managed</span></div>
        <div class="list-item"><div><strong>Pack Arquitectura / Custom</strong><div class="meta">WireGuard Mesh, Patron Sync Gateway, Backup ZK</div></div><span class="pill">híbrid</span></div>
      </section>
    </div>
  </div>

  <script>
    function esc(v) {
      return String(v ?? '').replace(/[&<>"']/g, function(ch) {
        return ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'})[ch];
      });
    }

    function showFeedback(ok, msg) {
      document.getElementById('feedback').innerHTML =
        '<div class="banner ' + (ok ? 'ok' : 'err') + '">' + esc(msg) + '</div>';
    }

    async function api(path, opts) {
      const res = await fetch(path, opts || {});
      const data = await res.json().catch(() => ({}));
      if (!res.ok) {
        const detail = data.reasons ? data.reasons.join(' | ') : (data.error || data.detail || res.statusText);
        throw new Error(detail);
      }
      return data;
    }

    async function postAction(path, body) {
      try {
        const res = await api(path, {
          method: 'POST',
          headers: {'content-type': 'application/json'},
          body: JSON.stringify(body || {})
        });
        showFeedback(true, 'Operació completada: ' + JSON.stringify(res));
        await refresh();
      } catch (e) {
        showFeedback(false, e.message);
        await refresh();
      }
    }

    async function provisionWifi() {
      const ssid = document.getElementById('ssid').value;
      const password = document.getElementById('wifipass').value;
      await postAction('/api/pairing/wifi', { ssid, password });
    }

    async function registerDemoNode() {
      const demo = {
        inventory: {
          node_id: 'orange-pi-media',
          hostname: 'orange-pi-media',
          role: 'stackable_node',
          arch: 'arm64',
          cpu_cores: 4.0,
          ram_mb: 4096,
          disk_gb: 500.0,
          accelerators: []
        },
        bundled_module: {
          schema_version: '1.0',
          id: 'hello-bitxu',
          name: 'Hello Bitxu',
          description: 'Mòdul de prova de la Fase 1',
          version: '1.0.0',
          vendor: 'Bitxu Labs',
          namespace: 'mod-hello-bitxu',
          repo_url: 'http://127.0.0.1:18090/hello-bitxu',
          changelog_url: 'http://127.0.0.1:18090/hello-bitxu/CHANGELOG.md',
          hardware_requirements: {
            min_cpu_cores: 0.25,
            min_ram_mb: 128,
            min_disk_gb: 1.0,
            supported_arches: ['arm64', 'amd64'],
            placement: 'dedicated_node'
          },
          chart: {
            reference: 'oci://registry.bitxu.local/modules/hello-bitxu:1.0.0',
            sha256: '1111111111111111111111111111111111111111111111111111111111111111'
          },
          dns_routes: [{
            subdomain: 'hello',
            service_name: 'hello-bitxu-web',
            port: 8080,
            tls: true
          }],
          setup_wizard: {
            enabled: true,
            path: '/setup',
            ready_probe: '/healthz',
            completion_endpoint: '/api/setup/status'
          },
          provides_mcp: false
        }
      };
      await postAction('/api/nodes/register', demo);
    }

    async function testUpgrade(moduleId, targetVer, minRamMb, minDiskGb, minCpu) {
      const manifest = {
        schema_version: '1.0',
        id: moduleId,
        name: 'Hello Bitxu',
        version: targetVer,
        vendor: 'Bitxu Labs',
        namespace: 'mod-' + moduleId,
        repo_url: 'http://127.0.0.1:18090/' + moduleId,
        changelog_url: 'http://127.0.0.1:18090/' + moduleId + '/CHANGELOG.md',
        hardware_requirements: {
          min_cpu_cores: minCpu,
          min_ram_mb: minRamMb,
          min_disk_gb: minDiskGb,
          supported_arches: ['arm64', 'amd64'],
          placement: 'dedicated_node'
        },
        chart: {
          reference: 'oci://registry.bitxu.local/modules/' + moduleId + ':' + targetVer,
          sha256: '3333333333333333333333333333333333333333333333333333333333333333'
        },
        dns_routes: [{ subdomain: 'hello', service_name: 'hello-bitxu-web', port: 8080, tls: true }],
        setup_wizard: { enabled: true, path: '/setup', ready_probe: '/healthz', completion_endpoint: '/api/setup/status' }
      };
      await postAction('/api/modules/' + encodeURIComponent(moduleId) + '/upgrade', { manifest });
    }

    async function createUser() {
      await postAction('/api/users', {
        username: document.getElementById('u-user').value,
        email: document.getElementById('u-email').value,
        display_name: document.getElementById('u-name').value,
        role: document.getElementById('u-role').value
      });
    }

    async function deleteUser(id) {
      try {
        await api('/api/users/' + encodeURIComponent(id), { method: 'DELETE' });
        showFeedback(true, 'Usuari eliminat: ' + id);
        await refresh();
      } catch (e) {
        showFeedback(false, e.message);
      }
    }

    async function createZkBackup() {
      await postAction('/api/sovereignty/backup', { passphrase: 'clau-sobirana-local' });
    }

    async function askSovereignAgent() {
      const msg = document.getElementById('agent-prompt').value || 'Estat del sistema';
      const out = document.getElementById('agent-out');
      try {
        const res = await api('/api/agent/chat', {
          method: 'POST',
          headers: {'content-type': 'application/json'},
          body: JSON.stringify({ message: msg, language: 'ca' })
        });
        out.textContent = (res.provider_used || 'Agent') + ': ' + (res.reply || '');
      } catch (e) {
        out.textContent = 'Error: ' + e.message;
      }
    }

    async function refresh() {
      const [status, health, nodesData, usersData, dnsData, auditData, sovData, llmData, instData] = await Promise.all([
        api('/api/cluster/status'),
        api('/api/cluster/health'),
        api('/api/nodes'),
        api('/api/users'),
        api('/api/dns/records'),
        api('/api/audit/pairing').catch(() => ({ events: [], report: null })),
        api('/api/sovereignty/matrix').catch(() => ({ entities: [] })),
        api('/api/llm/providers').catch(() => ({ providers: [] })),
        api('/api/instance').catch(() => null)
      ]);

      if (instData) {
        document.getElementById('instance-summary').innerHTML =
          '<strong>Instància:</strong> <code>' + esc(instData.instance_id) + '</code> · Perfil: <span class="pill ok">' + esc(instData.profile) + '</span> · Mode: <strong>' + (instData.standalone ? 'Standalone (0 dependències)' : 'Federat') + '</strong>';
        const peers = instData.peers || [];
        document.getElementById('peers-list').innerHTML = peers.length ? peers.map(p =>
          '<div class="list-item"><div><strong>' + esc(p.label) + '</strong> <code>' + esc(p.instance_id) + '</code><div class="meta">' + esc(p.endpoint) + ' (' + esc(p.tunnel) + ')</div></div><span class="pill">' + esc(p.profile) + '</span></div>'
        ).join('') : '<p class="meta">Sense parells federats (autonomia local/VPS completa).</p>';
      }

      document.getElementById('header-badges').innerHTML =
        '<span class="pill ' + (status.controller_state === 'READY' ? 'ok' : 'warn') + '">Estat: ' + esc(status.controller_state) + '</span>' +
        '<span class="pill">Deploy: ' + esc(status.deploy_backend) + '</span>' +
        '<span class="pill">Identitat: ' + esc(status.identity_backend) + '</span>' +
        '<span class="pill">DNS: *.' + esc(status.dns_domain) + '</span>';

      document.getElementById('health-alerts').innerHTML = (health.alerts || []).map(a =>
        '<div class="banner warn"><strong>Alerta (' + esc(a.severity) + '):</strong> ' + esc(a.message) + '</div>'
      ).join('');

      const s = status.summary || {};
      document.getElementById('kpis').innerHTML =
        '<div class="kpi"><div class="kpi-label">Nodes</div><div class="kpi-val">' + esc(s.nodes_total) + '</div></div>' +
        '<div class="kpi"><div class="kpi-label">CPU Cores</div><div class="kpi-val">' + esc(s.total_cpu_cores) + '</div></div>' +
        '<div class="kpi"><div class="kpi-label">RAM (MB)</div><div class="kpi-val">' + esc(s.total_ram_mb) + '</div></div>' +
        '<div class="kpi"><div class="kpi-label">Disc (GB)</div><div class="kpi-val">' + esc(s.total_disk_gb) + '</div></div>' +
        '<div class="kpi"><div class="kpi-label">Mòduls</div><div class="kpi-val">' + esc(s.modules_installed) + '</div></div>';

      const nodes = nodesData.nodes || [];
      document.getElementById('nodes-list').innerHTML = nodes.length ? nodes.map(n =>
        '<div class="list-item">' +
          '<div><strong>' + esc(n.inventory.node_id) + '</strong> <span class="pill">' + esc(n.state) + '</span> ' +
          '<span class="pill ' + (n.health_status === 'healthy' ? 'ok' : 'warn') + '">' + esc(n.health_status || 'healthy') + '</span>' +
          '<div class="meta">' + esc(n.inventory.arch) + ' · ' + esc(n.inventory.cpu_cores) + ' CPU · ' + esc(n.inventory.ram_mb) + ' MB · ' + esc(n.inventory.disk_gb) + ' GB</div></div>' +
          '<div class="row">' +
          (n.state === 'REGISTERED_PENDING'
            ? '<button onclick="postAction(\'/api/nodes/' + esc(n.inventory.node_id) + '/approve\', {})">Instal·lar / Aprovar</button>'
            : '') +
          (n.inventory.role === 'stackable_node' && n.state === 'JOINED_ACTIVE'
            ? '<button class="danger" onclick="postAction(\'/api/nodes/' + esc(n.inventory.node_id) + '/shutdown\', {})">Shutdown (Desmuntar + Apagar)</button>'
            : '') +
          '</div>' +
        '</div>'
      ).join('') : '<p class="meta">Cap node registrat encara.</p>';

      const mods = status.modules || [];
      document.getElementById('modules-list').innerHTML = mods.length ? mods.map(m =>
        '<div class="list-item">' +
          '<div><strong>' + esc(m.manifest.name) + '</strong> <code>v' + esc(m.manifest.version) + '</code>' +
          '<div class="meta">Namespace: <code>' + esc(m.manifest.namespace) + '</code> · Node: ' + esc(m.target_node_id) + '</div>' +
          (m.setup_wizard_url ? '<div class="meta">Assistent: <code>' + esc(m.setup_wizard_url) + '</code></div>' : '') +
          '</div>' +
          '<div class="row">' +
            '<button class="sec" onclick="testUpgrade(\'' + esc(m.manifest.id) + '\', \'1.1.0\', 256, 2, 0.5)">Upgrade v1.1.0</button>' +
            '<button class="danger" onclick="testUpgrade(\'' + esc(m.manifest.id) + '\', \'2.0.0\', 65536, 100, 4)">Provar v2.0.0 (64 GB)</button>' +
          '</div>' +
        '</div>'
      ).join('') : '<p class="meta">Cap mòdul instal·lat encara.</p>';

      const users = usersData.users || [];
      document.getElementById('users-list').innerHTML = users.map(u =>
        '<div class="list-item">' +
          '<div><strong>' + esc(u.display_name) + '</strong> <code>@' + esc(u.username) + '</code> <span class="pill">' + esc(u.role) + '</span>' +
          '<div class="meta">' + esc(u.email) + '</div></div>' +
          (u.id !== 'admin' ? '<button class="danger" onclick="deleteUser(\'' + esc(u.id) + '\')">Eliminar</button>' : '') +
        '</div>'
      ).join('');

      const dns = dnsData.records || [];
      document.getElementById('dns-list').innerHTML = dns.length ? dns.map(d =>
        '<div class="list-item"><code>' + esc(d.fqdn) + '</code><span class="meta">' + esc(d.service_name) + ':' + esc(d.port) + '</span></div>'
      ).join('') : '<p class="meta">Cap ruta DNS registrada.</p>';

      const rep = auditData.report;
      const evs = auditData.events || [];
      if (rep) {
        document.getElementById('audit-summary').className = 'banner ' + (rep.valid ? 'ok' : (evs.length ? 'warn' : ''));
        document.getElementById('audit-summary').innerHTML =
          '<strong>Validació:</strong> ' + (rep.valid ? 'CORRECTE (PASS)' : 'PENDENT / INCOMPLET') +
          ' · Cadena SHA-256: ' + (rep.chain_intact ? 'INTACTA' : 'TRENCADA') +
          ' · Events: ' + esc(rep.total_events) +
          ' · Head: <code>' + esc((rep.head_hash || '').slice(0, 16)) + '...</code>';
      }
      document.getElementById('audit-list').innerHTML = evs.length ? evs.slice(-12).map(ev =>
        '<div class="list-item"><div><code>#' + esc(ev.seq) + '</code> <strong>' + esc(ev.event_type) + '</strong> <span class="meta">(' + esc(ev.component) + ' · ' + esc(ev.peer_id) + ')</span></div>' +
        '<code>' + esc((ev.event_hash || '').slice(0, 12)) + '</code></div>'
      ).join('') : '<p class="meta">Cap event d\'auditoria registrat encara.</p>';

      const ents = sovData.entities || [];
      document.getElementById('sovereignty-list').innerHTML = ents.map(e =>
        '<div class="list-item"><div><strong>' + esc(e.microapp_slug) + '</strong> <span class="meta">àmbit: ' + esc(e.ambit_id) + '</span></div>' +
        '<span class="pill">' + esc(e.mode) + ' (Mestre: ' + esc(e.active_master) + ')</span></div>'
      ).join('');

      const provs = llmData.providers || [];
      document.getElementById('llm-list').innerHTML = provs.length ? provs.map(p =>
        '<div class="list-item"><div><strong>' + esc(p.name) + '</strong> <code>' + esc(p.model) + '</code></div>' +
        '<span class="pill ok">' + (p.zero_retention ? '0-Retention' : 'Estàndard') + '</span></div>'
      ).join('') : '<p class="meta">Cap proveïdor LLM registrat.</p>';
    }

    refresh().catch(e => showFeedback(false, e.message));
  </script>
</body>
</html>
"#
}
