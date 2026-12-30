pub fn render_dashboard_html() -> &'static str {
    r##"<!doctype html>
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
    .wrap { max-width: 1220px; margin: 0 auto; padding: 22px 18px 64px; }
    header {
      display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap;
      gap: 12px; padding-bottom: 14px; margin-bottom: 16px; border-bottom: 1px solid var(--border);
    }
    .brand { display: flex; align-items: center; gap: 10px; font-weight: 800; font-size: 18px; }
    .dot { width: 10px; height: 10px; border-radius: 999px; background: var(--accent); box-shadow: 0 0 12px var(--accent); }
    .motto { color: var(--muted); font-size: 13px; font-weight: 500; }
    .badges { display: flex; gap: 8px; flex-wrap: wrap; }
    .pill {
      font-size: 11px; font-weight: 700; padding: 3px 9px; border-radius: 999px;
      border: 1px solid var(--border); background: var(--panel); color: var(--muted);
    }
    .pill.ok { color: #a7f3d0; border-color: #065f46; background: #064e3b; }
    .pill.warn { color: #fed7aa; border-color: #9a3412; background: #431407; }
    .pill.err { color: #fecaca; border-color: #991b1b; background: #450a0a; }
    .pill.accent { color: #fde68a; border-color: #b45309; background: #451a03; }
    .tabs {
      display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 18px;
      background: var(--panel); padding: 6px; border-radius: 12px; border: 1px solid var(--border);
    }
    .tab-btn {
      background: transparent; color: var(--muted); border: none; border-radius: 8px;
      padding: 8px 14px; font-size: 13px; font-weight: 700; cursor: pointer;
    }
    .tab-btn.active { background: var(--accent); color: #090d16; }
    .kpis { display: grid; gap: 12px; grid-template-columns: repeat(auto-fit, minmax(175px, 1fr)); margin-bottom: 18px; }
    .kpi { background: var(--card); border: 1px solid var(--border); border-radius: 14px; padding: 14px 16px; }
    .kpi-label { font-size: 11px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.05em; font-weight: 700; }
    .kpi-val { font-size: 22px; font-weight: 800; color: var(--accent); margin-top: 2px; }
    .kpi-sub { font-size: 11.5px; color: var(--muted); margin-top: 2px; }
    .bar-track { height: 7px; border-radius: 999px; background: #1e293b; overflow: hidden; margin-top: 8px; }
    .bar-fill { height: 100%; background: var(--ok); transition: width 0.25s; }
    .bar-fill.warn { background: var(--accent); }
    .bar-fill.err { background: var(--err); }
    .grid { display: grid; gap: 16px; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); }
    .apps-grid { display: grid; gap: 12px; grid-template-columns: repeat(auto-fit, minmax(290px, 1fr)); }
    .card {
      background: rgba(17, 24, 39, 0.94); border: 1px solid var(--border); border-radius: 16px;
      padding: 18px; margin-bottom: 16px;
    }
    h2 { margin: 0 0 10px; font-size: 16px; letter-spacing: -0.01em; }
    h3 { margin: 0 0 8px; font-size: 14px; color: #e2e8f0; }
    label { display: block; font-size: 12px; color: var(--muted); margin-bottom: 4px; font-weight: 600; }
    input, select {
      width: 100%; padding: 8px 10px; border-radius: 8px; border: 1px solid #334155;
      background: #090e1a; color: var(--text); font-size: 13px; margin-bottom: 10px;
    }
    .row { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
    button, .btn {
      background: var(--accent); color: #090d16; border: none; border-radius: 8px;
      padding: 7px 13px; font-weight: 700; font-size: 12.5px; cursor: pointer; text-decoration: none;
      display: inline-block;
    }
    button:disabled { opacity: 0.45; cursor: not-allowed; }
    button.sec, .btn.sec { background: #1e293b; color: var(--text); border: 1px solid #334155; }
    button.ok { background: #065f46; color: #d1fae5; border: 1px solid #10b981; }
    button.danger { background: #7f1d1d; color: #fecaca; }
    .list-item {
      border: 1px solid var(--border); background: #0b1120; border-radius: 10px;
      padding: 10px 12px; margin-bottom: 8px; display: flex; justify-content: space-between;
      align-items: center; gap: 10px; flex-wrap: wrap;
    }
    .ns-box {
      border: 1px solid var(--border); background: #0b1120; border-radius: 12px;
      padding: 14px; margin-bottom: 12px;
    }
    .pod-row {
      display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 8px;
      padding: 7px 10px; border-top: 1px solid #1e293b; font-size: 12.5px;
    }
    .pipeline { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 8px; margin: 12px 0; }
    .stage {
      border: 1px solid var(--border); border-radius: 10px; padding: 9px 11px; background: #090e1a;
      font-size: 12px; color: var(--muted);
    }
    .stage.done { border-color: #065f46; background: #064e3b; color: #d1fae5; }
    .stage.active { border-color: var(--accent); background: #451a03; color: #fde68a; }
    .log-box {
      background: #04070f; border: 1px solid var(--border); border-radius: 12px;
      padding: 12px; font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 12px; max-height: 460px; overflow-y: auto; line-height: 1.55;
    }
    .log-line { padding: 3px 0; border-bottom: 1px solid #0f172a; word-break: break-word; }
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
      <div class="row" id="active-profile-chip" style="gap:8px; background:var(--panel); border:1px solid var(--border); padding:4px 10px; border-radius:999px;">
        <span id="hdr-prof-av" onclick="openProfilesTab()" title="Gestionar perfils" style="width:26px;height:26px;border-radius:999px;background:#f59e0b;color:#070b14;display:inline-flex;align-items:center;justify-content:center;font-weight:800;font-size:12px;overflow:hidden;cursor:pointer;">A</span>
        <select id="hdr-prof-sel" onchange="switchActiveProfile(this.value)" style="width:auto;margin:0;padding:3px 6px;border:none;background:transparent;color:var(--text);font-weight:600;font-size:12.5px;"></select>
      </div>
      <div class="row">
        <button class="sec" onclick="refresh()">↻ Actualitzar</button>
        <a class="btn" href="/phone">Telèfon Minimalista</a>
      </div>
    </header>

    <div id="auth-box" class="card" style="display:none;">
      <h2>Sessió JWT Requerida</h2>
      <div class="row">
        <input id="auth-user" type="text" placeholder="Usuari (ex: admin)" style="flex:1; margin-bottom:0;" />
        <input id="auth-pass" type="password" placeholder="Contrasenya" style="flex:1; margin-bottom:0;" />
        <button onclick="loginJwt()">Entrar</button>
      </div>
    </div>

    <div id="feedback"></div>
    <div id="health-alerts"></div>
    <div class="kpis" id="kpis"></div>

    <nav class="tabs">
      <button class="tab-btn active" data-tab="apps" onclick="switchTab('apps', this)">Hub d'Apps</button>
      <button class="tab-btn" data-tab="profiles" onclick="switchTab('profiles', this)">Perfils</button>
      <button class="tab-btn" data-tab="monitor" onclick="switchTab('monitor', this)">Monitorització (Namespaces & Pods)</button>
      <button class="tab-btn" data-tab="logs" onclick="switchTab('logs', this)">Logs Unificats</button>
      <button class="tab-btn" data-tab="pairing" onclick="switchTab('pairing', this)">Emparellament i Nodes</button>
      <button class="tab-btn" data-tab="backups" onclick="switchTab('backups', this)">Backups i S3</button>
      <button class="tab-btn" data-tab="governance" onclick="switchTab('governance', this)">Usuaris, IA i Sobirania</button>
    </nav>

    <!-- TAB: PROFILES -->
    <div id="panel-profiles" style="display:none;">
      <div class="banner" style="margin-bottom:16px;">
        Els perfils d'usuari, les fotos d'avatar, les preferències per defecte i la popularitat de reproducció per perfil es desen centralitzadament al servidor Bitxu. El perfil <strong>admin</strong> agrega les reproduccions globals (tots els perfils + les pròpies), mentre que la resta de perfils mantenen el seu comptador aïllat.
      </div>
      <section class="card" style="margin-bottom:16px;">
        <h2>Crear Nou Perfil</h2>
        <div class="row" style="gap:18px; align-items:flex-start; flex-wrap:wrap; margin-bottom:12px;">
          <div style="display:flex; flex-direction:column; align-items:center; gap:6px; min-width:90px;">
            <div id="p-preview" style="width:72px;height:72px;border-radius:999px;background:#F0A830;color:#070b14;display:flex;align-items:center;justify-content:center;font-weight:800;font-size:28px;overflow:hidden;border:2px solid #F0A830;">?</div>
            <span class="meta">Vista prèvia</span>
          </div>
          <div style="flex:1; min-width:260px;">
            <div class="row" style="flex-wrap:wrap; gap:10px; margin-bottom:10px;">
              <div style="flex:1; min-width:160px;"><label for="p-name">Nom visible</label><input id="p-name" type="text" placeholder="Maria Puig" oninput="onProfileNameInput()" /></div>
              <div style="flex:1; min-width:140px;"><label for="p-user">Usuari</label><input id="p-user" type="text" placeholder="maria" oninput="this.dataset.touched='1'" /></div>
              <div style="min-width:180px;">
                <label for="p-color">Color d'accent</label>
                <div class="row" style="gap:6px; align-items:center;">
                  <input id="p-color" type="color" value="#F0A830" oninput="updateCreateProfilePreview()" style="width:44px;padding:2px;height:36px;margin:0;" />
                  <button type="button" title="#F0A830" onclick="pickCreateAccent('#F0A830')" style="width:22px;height:22px;padding:0;border-radius:999px;background:#F0A830;border:1px solid #fff3;"></button>
                  <button type="button" title="#38BDF8" onclick="pickCreateAccent('#38BDF8')" style="width:22px;height:22px;padding:0;border-radius:999px;background:#38BDF8;border:1px solid #fff3;"></button>
                  <button type="button" title="#34D399" onclick="pickCreateAccent('#34D399')" style="width:22px;height:22px;padding:0;border-radius:999px;background:#34D399;border:1px solid #fff3;"></button>
                  <button type="button" title="#F472B6" onclick="pickCreateAccent('#F472B6')" style="width:22px;height:22px;padding:0;border-radius:999px;background:#F472B6;border:1px solid #fff3;"></button>
                  <button type="button" title="#A78BFA" onclick="pickCreateAccent('#A78BFA')" style="width:22px;height:22px;padding:0;border-radius:999px;background:#A78BFA;border:1px solid #fff3;"></button>
                  <button type="button" title="#FB7185" onclick="pickCreateAccent('#FB7185')" style="width:22px;height:22px;padding:0;border-radius:999px;background:#FB7185;border:1px solid #fff3;"></button>
                </div>
              </div>
              <div style="flex:1; min-width:210px;">
                <label for="p-avatar">Foto d'usuari (PNG/JPG/WebP, màx. 2 MB)</label>
                <div class="row" style="gap:6px; align-items:center;">
                  <input id="p-avatar" type="file" accept="image/png,image/jpeg,image/webp" onchange="updateCreateProfilePreview()" style="margin:0;flex:1;" />
                  <button type="button" id="p-avatar-clear" class="sec" onclick="clearCreateAvatar()" style="display:none;padding:6px 10px;">Netejar foto</button>
                </div>
              </div>
            </div>
            <div class="row" style="flex-wrap:wrap; gap:10px; align-items:flex-end; margin-bottom:10px;">
              <div style="min-width:120px;">
                <label for="p-pref-lang">Idioma</label>
                <select id="p-pref-lang"><option value="ca">Català</option><option value="es">Español</option><option value="en">English</option></select>
              </div>
              <div style="min-width:165px;">
                <label for="p-pref-sort">Ordre música per defecte</label>
                <select id="p-pref-sort"><option value="popularity">Popularitat</option><option value="recent">Recents</option><option value="az">A–Z</option><option value="za">Z–A</option></select>
              </div>
              <div style="min-width:165px;">
                <label for="p-pref-qmode">Mode reproducció</label>
                <select id="p-pref-qmode"><option value="direct">Mode Directe</option><option value="queue">Mode Cua · Festa</option></select>
              </div>
              <label style="display:flex;align-items:center;gap:6px;margin:0 0 8px 0;cursor:pointer;">
                <input id="p-pref-shuffle" type="checkbox" style="width:auto;margin:0;" /> Aleatori per defecte
              </label>
              <div style="flex:1; min-width:180px;">
                <label for="p-pref-note">Etiqueta / Nota</label>
                <input id="p-pref-note" type="text" placeholder="ex: Principal, Sala d'estar, Infantil..." />
              </div>
            </div>
            <div class="row" style="justify-content:space-between; align-items:center; flex-wrap:wrap; gap:10px;">
              <label style="display:flex;align-items:center;gap:6px;margin:0;cursor:pointer;">
                <input id="p-activate-now" type="checkbox" style="width:auto;margin:0;" /> Activar aquest perfil en crear-lo
              </label>
              <button onclick="createProfile()">Crear Perfil</button>
            </div>
          </div>
        </div>
      </section>
      <section class="card">
        <h2>Perfils Configurats</h2>
        <div id="profiles-list" class="apps-grid"></div>
      </section>
    </div>

    <!-- TAB 1: APP HUB + CATALOG -->
    <div id="panel-apps">
      <section class="card">
        <div class="row" style="justify-content:space-between; margin-bottom:10px;">
          <div>
            <h2>Aplicacions Agregades al Servidor</h2>
            <p class="meta" style="margin:0;">Totes les aplicacions instal·lades al seu propi Namespace aïllat (<code>mod-*</code>), accessibles per DNS intern.</p>
          </div>
          <span class="pill accent" id="apps-count-pill">0 instal·lades</span>
        </div>
        <div id="installed-apps-grid" class="apps-grid"></div>
      </section>

      <section class="card">
        <div class="row" style="justify-content:space-between; margin-bottom:10px;">
          <div>
            <h2>Actualitzacions i Control de Requisits</h2>
            <p class="meta" style="margin:0;">Comprova noves versions SemVer, changelogs i bloquejos del Hardware Gate abans de desplegar.</p>
          </div>
          <div class="row">
            <span class="pill accent" id="updates-count-pill">0 pendents</span>
            <button class="sec" onclick="checkUpdates()">Comprovar Actualitzacions</button>
          </div>
        </div>
        <div id="updates-list" class="apps-grid"></div>
      </section>

      <section class="card">
        <div class="row" style="justify-content:space-between; margin-bottom:10px;">
          <div>
            <h2>Marketplace Bitxu (Oficial + GitHub Autodiscovery)</h2>
            <p class="meta" style="margin:0;">Qualsevol repositori GitHub públic amb nom <code>bitxu-mod-&lt;id&gt;</code> i topic <code>bitxu-module</code> apareix automàticament aquí.</p>
          </div>
          <button onclick="syncGithubMarketplace()">Autodiscovery GitHub (bitxu-mod-*)</button>
        </div>
        <div class="row" style="margin-bottom:10px;">
          <input id="mp-q" type="text" placeholder="Cercar app, etiqueta o substitut (ex: photos, notes)..." style="flex:2; min-width:180px; margin-bottom:0;" oninput="loadMarketplace()" />
          <select id="mp-cat" style="flex:1; min-width:130px; margin-bottom:0;" onchange="loadMarketplace()">
            <option value="all">Totes les categories</option>
            <option value="media">Media</option>
            <option value="files">Files</option>
            <option value="mail">Mail</option>
            <option value="subscriptions">Subscripcions</option>
            <option value="security">Seguretat</option>
            <option value="automation">Automatització</option>
            <option value="agentic">Agèntica</option>
            <option value="ai">IA</option>
          </select>
          <input id="mp-import-repo" type="text" placeholder="owner/bitxu-mod-id" style="flex:1; min-width:160px; margin-bottom:0;" />
          <button class="sec" onclick="importGithubRepo()">Importar Repo</button>
        </div>
        <div id="catalog-apps-grid" class="apps-grid"></div>
        <hr style="border:none; border-top:1px solid var(--border); margin:18px 0 14px;" />
        <div class="row" style="justify-content:space-between; margin-bottom:8px;">
          <div>
            <h3 style="margin:0 0 2px;">Targetes Físiques &amp; Servidors Preconfigurats <span class="pill accent">Coming Soon</span></h3>
            <p class="meta" style="margin:0;">Marketplace obert de maquinari + software (Bitxu i fabricants de tercers via Stripe Connect): endolla una targeta certificada al servidor local i llesta.</p>
          </div>
        </div>
        <div class="apps-grid">
          <div class="ns-box">
            <div class="row" style="justify-content:space-between;"><strong>Bitxu Core · Servidor Local</strong><span class="pill accent">Coming Soon</span></div>
            <div class="meta" style="margin:4px 0;">Xassís modular ARM64 · Badies PoE/GbE · <code>Bitxu OS</code> pregravat</div>
            <div class="meta">Base sobirana per casa o oficina amb zero ports oberts.</div>
          </div>
          <div class="ns-box">
            <div class="row" style="justify-content:space-between;"><strong>Immich · Targeta 5 TB</strong><span class="pill accent">Coming Soon</span></div>
            <div class="meta" style="margin:4px 0;">Substitueix <strong>Google Photos / iCloud</strong> · 5 TB SSD/NVMe</div>
            <div class="meta">Còpia automàtica del mòbil en qualitat original i cerca IA local.</div>
          </div>
          <div class="ns-box">
            <div class="row" style="justify-content:space-between;"><strong>S3 Vault Multi-Disc Local</strong><span class="pill accent">Coming Soon</span></div>
            <div class="meta" style="margin:4px 0;">Badia 2–4× SATA/NVMe · RAID local · <code>bitxu-mod-s3</code></div>
            <div class="meta">Múltiples discs durs per a còpies S3 xifrades en local a velocitat LAN.</div>
          </div>
          <div class="ns-box">
            <div class="row" style="justify-content:space-between;"><strong>Bitxu Cine (Jellyfin)</strong><span class="pill accent">Coming Soon</span></div>
            <div class="meta" style="margin:4px 0;">Substitueix <strong>Netflix / Disney+</strong> · 4–8 TB HDD/SSD</div>
            <div class="meta">Catàleg propi de pel·lícules i sèries amb transcodificació i mode offline.</div>
          </div>
          <div class="ns-box">
            <div class="row" style="justify-content:space-between;"><strong>Bitxu Música (Navidrome)</strong><span class="pill accent">Coming Soon</span></div>
            <div class="meta" style="margin:4px 0;">Substitueix <strong>Spotify / Apple Music</strong> · 1–2 TB NVMe</div>
            <div class="meta">Catàleg de música FLAC propi amb apps mòbils Subsonic i zero anuncis.</div>
          </div>
          <div class="ns-box">
            <div class="row" style="justify-content:space-between;"><strong>Facturació Local · Pime</strong><span class="pill accent">Coming Soon</span></div>
            <div class="meta" style="margin:4px 0;">Substitueix <strong>Holded / QuickBooks</strong> · Fabricant tercer</div>
            <div class="meta">Facturació, impostos i SEPA preintegrats en targeta certificada.</div>
          </div>
          <div class="ns-box">
            <div class="row" style="justify-content:space-between;"><strong>Nòmines &amp; RRHH Local · Pime</strong><span class="pill accent">Coming Soon</span></div>
            <div class="meta" style="margin:4px 0;">Substitueix <strong>Factorial / Personio</strong> · Fabricant tercer</div>
            <div class="meta">Nòmines, contractes i expedients xifrats amb SSO/MFA local.</div>
          </div>
          <div class="ns-box">
            <div class="row" style="justify-content:space-between;"><strong>IA Local · Targeta NPU/GPU</strong><span class="pill accent">Coming Soon</span></div>
            <div class="meta" style="margin:4px 0;">Substitueix <strong>ChatGPT Plus / Claude Pro</strong> · 16 GB RAM</div>
            <div class="meta">Inferència local (<code>llm-local</code> + MCP) sense tokens ni dades al núvol.</div>
          </div>
        </div>
      </section>

      <section class="card">
        <h2>Packs de Sobirania</h2>
        <div id="packs-list" class="apps-grid"></div>
      </section>
    </div>

    <!-- TAB 2: RESOURCE MONITORING BY NODE & NAMESPACE -->
    <div id="panel-monitor" style="display:none;">
      <section class="card">
        <h2>Consum de Recursos per Node</h2>
        <div id="nodes-metrics-grid" class="apps-grid"></div>
      </section>

      <section class="card">
        <div class="row" style="justify-content:space-between; margin-bottom:10px;">
          <div>
            <h2>Namespaces i Pods del Clúster</h2>
            <p class="meta" style="margin:0;">Estàndard Bitxu: <code>bitxu-system</code> per a la base i un Namespace <code>mod-&lt;id&gt;</code> per a cada app amb tots els seus pods agrupats.</p>
          </div>
          <span class="pill ok" id="pods-summary-pill">0 pods</span>
        </div>
        <div id="namespaces-monitor-list"></div>
      </section>
    </div>

    <!-- TAB 3: UNIFIED LOGS (VICTORIALOGS + FLUENT BIT) -->
    <div id="panel-logs" style="display:none;">
      <section class="card">
        <div class="row" style="justify-content:space-between; margin-bottom:10px;">
          <div>
            <h2>Logs Unificats del Clúster</h2>
            <p class="meta" style="margin:0;">Motor: <code id="logs-engine-label">VictoriaLogs + Fluent Bit</code></p>
          </div>
          <button class="sec" onclick="loadLogs()">Refrescar Logs</button>
        </div>
        <div class="row" style="margin-bottom:10px;">
          <div style="flex:1; min-width:160px;">
            <label for="log-ns">Namespace</label>
            <select id="log-ns" onchange="loadLogs()"><option value="">Tots els Namespaces</option></select>
          </div>
          <div style="flex:1; min-width:140px;">
            <label for="log-pod">Pod</label>
            <input id="log-pod" type="text" placeholder="ex: immich-server" oninput="loadLogs()" />
          </div>
          <div style="width:130px;">
            <label for="log-level">Nivell</label>
            <select id="log-level" onchange="loadLogs()">
              <option value="ALL">Tots</option>
              <option value="INFO">INFO</option>
              <option value="WARN">WARN</option>
              <option value="ERROR">ERROR</option>
            </select>
          </div>
          <div style="flex:1; min-width:160px;">
            <label for="log-q">Cerca</label>
            <input id="log-q" type="text" placeholder="Paraula clau..." oninput="loadLogs()" />
          </div>
        </div>
        <div id="logs-output" class="log-box">Carregant logs...</div>
      </section>
    </div>

    <!-- TAB 4: VISUAL PAIRING & NODES -->
    <div id="panel-pairing" style="display:none;">
      <section class="card">
        <h2>Flux Visual d'Emparellament Zero-Touch</h2>
        <div id="pairing-pipeline" class="pipeline"></div>
        <div class="grid" style="margin-top:12px;">
          <div>
            <h3>Controlador BLE → Wi-Fi</h3>
            <label for="ssid">Nom de la xarxa Wi-Fi (SSID)</label>
            <input id="ssid" type="text" value="CasaBitxu" />
            <label for="wifipass">Contrasenya Wi-Fi</label>
            <input id="wifipass" type="password" value="bitxu-local-secret" />
            <div class="row">
              <button onclick="provisionWifi()">Emparellar Wi-Fi</button>
              <button class="sec" onclick="postAction('/api/pairing/wifi-loss', {})">Simular Caiguda Wi-Fi</button>
              <button class="sec" onclick="postAction('/api/pairing/wifi-restore', {})">Restaurar Wi-Fi</button>
            </div>
          </div>
          <div>
            <h3>Descobriment i Aprovació de Nodes Apilables</h3>
            <p class="meta">Quan endolles un node nou, es registra en cua pendent. Aprova'l per incorporar CPU/RAM/disc i desplegar el seu Namespace.</p>
            <div class="row" style="margin-bottom:10px;">
              <button class="sec" onclick="registerDemoNode()">+ Simular Node (Orange Pi Media)</button>
              <button class="sec" onclick="postAction('/api/nodes/health-check', {})">Comprovar Salut Nodes</button>
            </div>
            <div id="nodes-list"></div>
          </div>
        </div>
      </section>

      <section class="card">
        <h2>Auditoria d'Emparellament (Cadena SHA-256)</h2>
        <div id="audit-summary" class="banner">Carregant traça...</div>
        <div id="audit-list"></div>
      </section>
    </div>

    <!-- TAB 5: USERS, AI & SOVEREIGNTY -->
    <div id="panel-governance" style="display:none;">
      <div class="grid">
        <section class="card">
          <h2>Directori d'Usuaris i DNS Intern</h2>
          <div class="row">
            <div style="flex:1;"><label for="u-user">Usuari</label><input id="u-user" type="text" placeholder="laia" /></div>
            <div style="flex:1;"><label for="u-email">Correu</label><input id="u-email" type="email" placeholder="laia@bitxu.home" /></div>
          </div>
          <div class="row">
            <div style="flex:1;"><label for="u-name">Nom</label><input id="u-name" type="text" placeholder="Laia Puig" /></div>
            <div style="width:120px;"><label for="u-role">Rol</label><select id="u-role"><option value="member">member</option><option value="admin">admin</option></select></div>
          </div>
          <button onclick="createUser()" style="margin-bottom:10px;">Crear Usuari</button>
          <div id="users-list"></div>
          <h3 style="margin-top:12px;">Rutes DNS Internes</h3>
          <div id="dns-list"></div>
        </section>

        <section class="card">
          <h2>Passarel·la LLM (0-Retention), BOLT i Patró Multi-Clúster</h2>
          <div class="row" style="margin-bottom:10px;">
            <button onclick="activateBoltPreset('e4b')">Activar NVIDIA BOLT (Cluster Default)</button>
            <span class="meta">API OpenAI: <code>/v1/chat/completions</code> · <code>/v1/models</code> · MCP: <code>/mcp</code></span>
          </div>
          <div id="llm-list" style="margin-bottom:10px;"></div>
          <div id="bolt-blueprint-box" class="banner" style="margin-bottom:10px;">Carregant blueprint Patró...</div>
          <h3>Connectors Agèntics (unpaired per defecte)</h3>
          <div id="connectors-list" style="margin-bottom:10px;"></div>
          <div class="row">
            <input id="agent-prompt" type="text" placeholder="Ordre per a l'Agent Autònom o pregunta..." style="flex:1; margin-bottom:0;" />
            <button onclick="runAutonomousAgent()">Executar Agent (MCP)</button>
            <button class="sec" onclick="askSovereignAgent()">Xat Simple</button>
            <button class="sec" onclick="diagnoseCluster()">Diagnosticar Clúster</button>
          </div>
          <div id="agent-out" class="meta" style="margin-top:8px;"></div>
        </section>
      </div>

      <section class="card">
        <div class="row" style="justify-content:space-between; margin-bottom:10px;">
          <div>
            <h2>Registre Auto-Descobribles MCP (OS Core + Mòduls + Malla)</h2>
            <p class="meta" style="margin:0;">Cada mòdul nou s'autoregistra i es presenta a l'Agent en instal·lar-se o arrancar (<code>POST /api/agent/mcp/announce</code>).</p>
          </div>
        </div>
        <div id="mcp-registry-list" style="margin-bottom:10px;"></div>
        <div class="row" style="margin-bottom:10px;">
          <input id="sim-mcp-id" type="text" placeholder="ID mòdul simulat (ex: domotica-sim)" style="flex:1; margin-bottom:0;" />
          <input id="sim-mcp-name" type="text" placeholder="Nom (ex: Domòtica Local)" style="flex:1; margin-bottom:0;" />
          <button class="sec" onclick="simulatePairMcp()">Simular Emparellament MCP</button>
        </div>
        <h3>Presentacions i Anuncis recents davant l'Agent</h3>
        <div id="mcp-announcements-list" style="margin-bottom:10px;"></div>
      </section>

      <section class="card">
        <h2>Aprovacions Humanes i Repositori de Fitxers Agèntic</h2>
        <div id="agent-approvals-list" style="margin-bottom:10px;"></div>
        <div id="agent-files-list" style="margin-bottom:10px;"></div>
      </section>

      <section class="card">
        <h2>Instància Autònoma, Anywhere (*.is.bitxu.com) i CA Domèstica</h2>
        <div id="instance-summary" class="banner">Carregant...</div>
        <div id="tls-summary" class="meta" style="margin-bottom:10px;"></div>
        <div id="sovereignty-list" style="margin-bottom:10px;"></div>
        <div id="peers-list" style="margin-bottom:10px;"></div>
        <button class="sec" onclick="createZkBackup()">Crear Backup Zero-Knowledge</button>
      </section>
    </div>

    <!-- TAB 6: BACKUPS & S3 -->
    <div id="panel-backups" style="display:none;">
      <section class="card">
        <div class="row" style="justify-content:space-between; margin-bottom:10px;">
          <div>
            <h2>Malla Multi-Ubicació (Casa ↔ Oficina · 0 Ports Oberts)</h2>
            <p class="meta" style="margin:0;">Connecta clústers sense obrir ports al router via WireGuard Mesh o Relé sortint (<code>relay.is.bitxu.com:51820</code>) i replica còpies automàticament.</p>
          </div>
          <button onclick="replicateMeshNow()">Replicar Ara</button>
        </div>
        <div id="mesh-clusters-list" style="margin-bottom:12px;"></div>
        <details>
          <summary style="cursor:pointer; color:#38bdf8; font-weight:600; margin-bottom:10px;">+ Connectar Clúster Parell (ex: Casa ↔ Oficina)</summary>
          <div class="row">
            <input id="mesh-label" type="text" placeholder="Nom (ex: Casa Backup Vault)" style="flex:1;" />
            <input id="mesh-location" type="text" placeholder="Ubicació (ex: Casa)" style="flex:1;" />
            <select id="mesh-tunnel" style="flex:1;">
              <option value="wireguard_mesh">WireGuard Mesh (0 ports oberts)</option>
              <option value="outbound_relay">Relé Sortint (relay.is.bitxu.com)</option>
              <option value="direct_lan">LAN / VPN Directa</option>
            </select>
          </div>
          <div class="row">
            <input id="mesh-endpoint" type="text" placeholder="Endpoint túnel (ex: http://10.66.0.2:8080)" style="flex:2;" />
            <input id="mesh-token" type="password" placeholder="Token de malla (X-Bitxu-Mesh-Token)" style="flex:1;" />
            <input id="mesh-apps" type="text" placeholder="Apps a replicar (ex: immich,bitxu-core)" style="flex:1;" />
            <button onclick="addMeshCluster()">Connectar Clúster</button>
          </div>
        </details>
      </section>

      <section class="card">
        <div class="row" style="justify-content:space-between; margin-bottom:10px;">
          <div>
            <h2>Sistemes de Backup Registrats (Local / Online / Mesh Peer)</h2>
            <p class="meta" style="margin:0;">Totes les còpies es xifren localment (Zero-Knowledge). Pots assignar cada app a un disc USB local, núvol online o un altre clúster.</p>
          </div>
          <button class="sec" onclick="syncRackDisks()">Sincronitzar Discs USB del Rack</button>
        </div>
        <div id="backup-targets-list" style="margin-bottom:14px;"></div>
        <details>
          <summary style="cursor:pointer; color:#38bdf8; font-weight:600; margin-bottom:10px;">+ Afegir nou destí S3 o Bitxu Managed S3</summary>
          <div class="row">
            <select id="bkt-kind" style="flex:1; min-width:160px;">
              <option value="custom_s3">S3 Propi (Gratuït)</option>
              <option value="bitxu_managed_s3">Bitxu Managed S3 (Quota / Stripe)</option>
            </select>
            <input id="bkt-name" type="text" placeholder="Nom (ex: S3 Casa o Vault Cloud)" style="flex:1;" />
            <input id="bkt-endpoint" type="text" placeholder="Endpoint URL (ex: https://s3.meu-domini.com)" style="flex:2;" />
          </div>
          <div class="row">
            <input id="bkt-bucket" type="text" placeholder="Bucket (per S3 Propi)" style="flex:1;" />
            <input id="bkt-prefix" type="text" placeholder="Prefix (ex: bitxu)" style="flex:1;" />
            <input id="bkt-ak" type="text" placeholder="Access Key" style="flex:1;" />
            <input id="bkt-sk" type="password" placeholder="Secret Key / Instance Token" style="flex:1;" />
            <button onclick="addBackupTarget()">Guardar Destí</button>
          </div>
        </details>
      </section>

      <section class="card">
        <div class="row" style="justify-content:space-between; margin-bottom:10px;">
          <div>
            <h2>Polítiques de Backup per App i Filesystem</h2>
            <p class="meta" style="margin:0;">Cada aplicació declara el seu <code>filesystem_name</code>. Escull quines apps tenen còpia, a quin destí i la retenció.</p>
          </div>
          <input id="bk-passphrase" type="password" value="clau-sobirana-local" placeholder="Contrasenya Zero-Knowledge" style="max-width:230px; margin-bottom:0;" />
        </div>
        <div id="backup-policies-list"></div>
      </section>

      <section class="card">
        <h2>Historial Recent i Rèpliques Multi-Ubicació</h2>
        <div id="backup-history-list" style="margin-bottom:12px;"></div>
        <h3>Còpies Rebudes d'Altres Clústers (Vault Parell)</h3>
        <div id="mesh-received-list"></div>
      </section>

      <section class="card">
        <div class="row" style="justify-content:space-between; margin-bottom:10px;">
          <div>
            <h2>Facturació Stripe, Subscripció (Dia 25 / Risc Zero) i Factures PDF</h2>
            <p class="meta" style="margin:0;">Només per a còpies de seguretat externes (Hetzner Storage Box 5 / 10 / 20 TB). Si es cancel·la o no es paga, les teves apps locals segueixen 100% operatives.</p>
          </div>
          <div class="row">
            <select id="billing-target-sel" style="margin-bottom:0; min-width:170px;"></select>
            <button class="sec" onclick="refreshManagedBilling()">Refrescar Estat i Factures</button>
          </div>
        </div>
        <div id="managed-billing-summary" class="meta">Selecciona un destí Bitxu Managed S3 per gestionar la subscripció, obrir el Portal Stripe o descarregar factures PDF.</div>
        <div class="row" style="margin-top:10px;">
          <button onclick="openManagedPortal()">Obrir Portal Stripe (targeta / NIF / baixa)</button>
          <button class="sec" onclick="createManagedSnapshot()">Crear Snapshot Hetzner</button>
        </div>
        <div id="managed-invoices-list" style="margin-top:12px;"></div>
      </section>
    </div>
  </div>

  <script>
    let jwtToken = sessionStorage.getItem('bitxu_jwt') || '';
    function esc(v) {
      return String(v ?? '').replace(/[&<>"']/g, function(ch) {
        return ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'})[ch];
      });
    }
    function pctClass(p) { return p >= 85 ? 'err' : (p >= 65 ? 'warn' : ''); }
    function showFeedback(ok, msg) {
      document.getElementById('feedback').innerHTML =
        '<div class="banner ' + (ok ? 'ok' : 'err') + '">' + esc(msg) + '</div>';
    }
    function switchTab(id, btn) {
      ['apps','profiles','monitor','logs','pairing','backups','governance'].forEach(t => {
        document.getElementById('panel-' + t).style.display = (t === id) ? 'block' : 'none';
      });
      document.querySelectorAll('.tab-btn').forEach(b => b.classList.remove('active'));
      if (btn) btn.classList.add('active');
      if (id === 'logs') loadLogs();
    }
    function openProfilesTab() {
      switchTab('profiles', document.querySelector('.tab-btn[data-tab="profiles"]'));
    }
    function openNamespaceLogs(ns) {
      const sel = document.getElementById('log-ns');
      if (![...sel.options].some(o => o.value === ns)) {
        const opt = document.createElement('option');
        opt.value = ns; opt.textContent = ns;
        sel.appendChild(opt);
      }
      sel.value = ns;
      switchTab('logs', document.querySelector('.tab-btn[data-tab="logs"]'));
    }
    async function api(path, opts) {
      const o = opts || {};
      o.headers = Object.assign({}, o.headers || {});
      if (jwtToken) o.headers['Authorization'] = 'Bearer ' + jwtToken;
      const res = await fetch(path, o);
      if (res.status === 401) {
        document.getElementById('auth-box').style.display = 'block';
        throw new Error('Autenticació JWT requerida');
      }
      const data = await res.json().catch(() => ({}));
      if (!res.ok) {
        const detail = data.reasons ? data.reasons.join(' | ') : (data.error || data.detail || res.statusText);
        throw new Error(detail);
      }
      return data;
    }
    async function loginJwt() {
      try {
        const res = await api('/api/auth/login', {
          method: 'POST',
          headers: {'content-type':'application/json'},
          body: JSON.stringify({
            username: document.getElementById('auth-user').value,
            password: document.getElementById('auth-pass').value
          })
        });
        jwtToken = res.token;
        sessionStorage.setItem('bitxu_jwt', jwtToken);
        document.getElementById('auth-box').style.display = 'none';
        await refresh();
      } catch (e) { showFeedback(false, e.message); }
    }
    async function postAction(path, body, method) {
      try {
        const m = method || 'POST';
        const reqInit = { method: m };
        if (m !== 'GET' && m !== 'HEAD') {
          reqInit.headers = {'content-type': 'application/json'};
          reqInit.body = JSON.stringify(body || {});
        }
        const res = await api(path, reqInit);
        showFeedback(true, 'Operació completada: ' + JSON.stringify(res).slice(0, 180));
        await refresh();
      } catch (e) { showFeedback(false, e.message); await refresh(); }
    }
    async function installModule(moduleId) {
      await postAction('/api/modules/install', { module_id: moduleId });
    }
    async function completeModuleOnboarding(moduleId) {
      await postAction('/api/modules/' + encodeURIComponent(moduleId) + '/onboarding/complete', {});
    }
    async function uninstallModule(moduleId) {
      await postAction('/api/modules/' + encodeURIComponent(moduleId), {}, 'DELETE');
    }
    async function syncGithubMarketplace() {
      await postAction('/api/marketplace/sync', {});
    }
    async function importGithubRepo() {
      const repo = document.getElementById('mp-import-repo').value;
      await postAction('/api/marketplace/import-repo', { repo });
      document.getElementById('mp-import-repo').value = '';
    }
    async function applyModuleUpdate(moduleId, targetVersion) {
      const body = targetVersion ? { target_version: targetVersion } : {};
      await postAction('/api/updates/' + encodeURIComponent(moduleId) + '/apply', body);
    }
    async function loadMarketplace() {
      try {
        const q = document.getElementById('mp-q').value;
        const cat = document.getElementById('mp-cat').value;
        const params = new URLSearchParams();
        if (q) params.set('q', q);
        if (cat && cat !== 'all') params.set('category', cat);
        const mpData = await api('/api/marketplace?' + params.toString());
        renderMarketplaceItems(mpData.items || []);
      } catch (_) {}
    }
    function renderMarketplaceItems(items) {
      document.getElementById('catalog-apps-grid').innerHTML = items.length ? items.map(m => {
        const podsHtml = (m.pods || []).length
          ? '<div class="meta" style="margin-top:4px;">Pods i repos: ' + (m.pods || []).map(p => '<code>' + esc(p.name) + '</code>').join(', ') + '</div>'
          : '';
        const srcBadge = m.source === 'github' ? '<span class="pill accent">GitHub ★' + esc(m.stars || 0) + '</span>' : '<span class="pill">Oficial</span>';
        const gatePill = m.installed
          ? '<span class="pill ok">Instal·lada</span>'
          : (m.can_install ? '<span class="pill ok">Compatible</span>' : '<span class="pill err">Bloquejada</span>');
        const blockedHtml = (!m.installed && !m.can_install && (m.blocked_reasons || []).length)
          ? '<div class="meta" style="color:#fecaca; margin-top:4px;">' + esc(m.blocked_reasons.join(' | ')) + '</div>'
          : '';
        const wizPill = (m.setup_wizard && m.setup_wizard.ephemeral_pod) ? '<span class="pill">Wizard efímer</span>' : '';
        return '<div class="ns-box">' +
          '<div class="row" style="justify-content:space-between;"><strong>' + esc(m.name) + '</strong><div class="row">' + srcBadge + gatePill + wizPill + '</div></div>' +
          '<div class="meta" style="margin:4px 0;"><code>' + esc(m.namespace) + '</code> · v' + esc(m.version) + ' · <span class="pill">' + esc(m.placement) + '</span> · min ' + esc(m.hardware_requirements.min_ram_mb) + ' MB</div>' +
          '<div class="meta">' + esc(m.summary || m.description || '') + '</div>' +
          podsHtml +
          blockedHtml +
          (!m.installed ? '<div class="row" style="margin-top:8px;"><button ' + (m.can_install ? '' : 'disabled ') + 'onclick="installModule(\'' + esc(m.id) + '\')">Instal·lar al Clúster</button></div>' : '') +
        '</div>';
      }).join('') : '<p class="meta">Cap mòdul coincideix amb el filtre.</p>';
    }
    async function checkUpdates() {
      try {
        const upd = await api('/api/updates/check');
        renderUpdates(upd);
      } catch (e) { showFeedback(false, e.message); }
    }
    function renderUpdates(upd) {
      const mods = (upd && upd.modules) || [];
      const availCount = Number((upd && upd.updates_available) || 0);
      document.getElementById('updates-count-pill').textContent = availCount + ' disponibles';
      document.getElementById('updates-list').innerHTML = mods.length ? mods.map(u => {
        const pill = !u.update_available
          ? '<span class="pill ok">Al dia (v' + esc(u.current_version) + ')</span>'
          : (u.can_apply_update
              ? '<span class="pill accent">v' + esc(u.current_version) + ' → v' + esc(u.best_compatible_version) + '</span>'
              : '<span class="pill err">v' + esc(u.latest_version) + ' bloquejada</span>');
        const blocked = (u.blocked_reasons || []).length
          ? '<div class="meta" style="color:#fecaca; margin-top:4px;">v' + esc(u.latest_version) + ' bloquejada: ' + esc(u.blocked_reasons.join(' | ')) + '</div>'
          : '';
        const cl = u.changelog_excerpt
          ? '<div class="meta" style="margin-top:4px; white-space:pre-line;">' + esc(u.changelog_excerpt) + '</div>'
          : '';
        const btn = u.can_apply_update
          ? '<div class="row" style="margin-top:8px;"><button onclick="applyModuleUpdate(\'' + esc(u.module_id) + '\', \'' + esc(u.best_compatible_version) + '\')">Actualitzar a v' + esc(u.best_compatible_version) + '</button></div>'
          : '';
        return '<div class="ns-box">' +
          '<div class="row" style="justify-content:space-between;"><strong>' + esc(u.name) + '</strong>' + pill + '</div>' +
          '<div class="meta"><code>' + esc(u.namespace) + '</code> · Font: ' + esc(u.checked_source) + ' · Node: ' + esc(u.target_node_id) + '</div>' +
          blocked + cl + btn +
        '</div>';
      }).join('') : '<p class="meta">Instal·la algun mòdul per gestionar-ne les actualitzacions.</p>';
    }
    async function provisionWifi() {
      await postAction('/api/pairing/wifi', {
        ssid: document.getElementById('ssid').value,
        password: document.getElementById('wifipass').value
      });
    }
    async function registerDemoNode() {
      const demo = {
        inventory: {
          node_id: 'orange-pi-media', hostname: 'orange-pi-media', role: 'stackable_node',
          arch: 'arm64', cpu_cores: 4.0, ram_mb: 4096, disk_gb: 500.0, accelerators: []
        },
        bundled_module: {
          schema_version: '1.0', id: 'hello-bitxu', name: 'Hello Bitxu',
          description: 'Mòdul pluggable de prova', version: '1.0.0', vendor: 'Bitxu Labs',
          namespace: 'mod-hello-bitxu', repo_url: 'http://127.0.0.1:18090/hello-bitxu',
          changelog_url: 'http://127.0.0.1:18090/hello-bitxu/CHANGELOG.md',
          hardware_requirements: {
            min_cpu_cores: 0.25, min_ram_mb: 128, min_disk_gb: 1.0,
            supported_arches: ['arm64', 'amd64'], placement: 'dedicated_node'
          },
          chart: {
            reference: 'oci://registry.bitxu.local/modules/hello-bitxu:1.0.0',
            sha256: '1111111111111111111111111111111111111111111111111111111111111111'
          },
          dns_routes: [{ subdomain: 'hello', service_name: 'hello-bitxu-web', port: 8080, tls: true }],
          setup_wizard: { enabled: true, path: '/setup', ready_probe: '/healthz', completion_endpoint: '/api/setup/status' },
          provides_mcp: false
        }
      };
      await postAction('/api/nodes/register', demo);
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
      await postAction('/api/users/' + encodeURIComponent(id), {}, 'DELETE');
    }
    function fileToDataUrl(file) {
      return new Promise((resolve, reject) => {
        const r = new FileReader();
        r.onload = () => resolve(r.result);
        r.onerror = () => reject(r.error);
        r.readAsDataURL(file);
      });
    }
    function slugifyUsername(name) {
      return String(name || '')
        .normalize('NFD').replace(/[\u0300-\u036f]/g, '')
        .toLowerCase()
        .replace(/[^a-z0-9_-]+/g, '-')
        .replace(/^[-_]+|[-_]+$/g, '')
        .slice(0, 40);
    }
    function onProfileNameInput() {
      const userEl = document.getElementById('p-user');
      const nameEl = document.getElementById('p-name');
      if (userEl && !userEl.dataset.touched) {
        userEl.value = slugifyUsername(nameEl ? nameEl.value : '');
      }
      updateCreateProfilePreview();
    }
    function pickCreateAccent(hex) {
      const colEl = document.getElementById('p-color');
      if (colEl) colEl.value = hex;
      updateCreateProfilePreview();
    }
    function clearCreateAvatar() {
      const fileInput = document.getElementById('p-avatar');
      if (fileInput) fileInput.value = '';
      updateCreateProfilePreview();
    }
    async function updateCreateProfilePreview() {
      const prev = document.getElementById('p-preview');
      const col = (document.getElementById('p-color') && document.getElementById('p-color').value) || '#F0A830';
      const name = ((document.getElementById('p-name') && document.getElementById('p-name').value) || (document.getElementById('p-user') && document.getElementById('p-user').value) || '?').trim();
      const fileInput = document.getElementById('p-avatar');
      const clearBtn = document.getElementById('p-avatar-clear');
      if (!prev) return;
      prev.style.borderColor = col;
      prev.style.background = col;
      if (fileInput && fileInput.files && fileInput.files[0]) {
        if (clearBtn) clearBtn.style.display = 'inline-block';
        try {
          const url = await fileToDataUrl(fileInput.files[0]);
          prev.innerHTML = '<img src="' + esc(url) + '" alt="" style="width:100%;height:100%;object-fit:cover;" />';
          return;
        } catch (_) {}
      } else if (clearBtn) {
        clearBtn.style.display = 'none';
      }
      prev.textContent = (name[0] || '?').toUpperCase();
    }
    async function createProfile() {
      try {
        const fileInput = document.getElementById('p-avatar');
        let avatar_base64 = null;
        if (fileInput && fileInput.files && fileInput.files[0]) {
          avatar_base64 = await fileToDataUrl(fileInput.files[0]);
        }
        const payload = {
          username: document.getElementById('p-user').value,
          display_name: document.getElementById('p-name').value,
          accent_color: document.getElementById('p-color').value,
          avatar_base64,
          preferences: {
            language: document.getElementById('p-pref-lang').value,
            music_sort: document.getElementById('p-pref-sort').value,
            queue_mode: document.getElementById('p-pref-qmode').value,
            shuffle: Boolean(document.getElementById('p-pref-shuffle').checked),
            note: document.getElementById('p-pref-note').value.trim()
          }
        };
        const created = await api('/api/profiles', {
          method: 'POST',
          headers: {'content-type':'application/json'},
          body: JSON.stringify(payload)
        });
        if (document.getElementById('p-activate-now').checked && created && created.profile && created.profile.id) {
          await api('/api/profiles/active', {
            method: 'PUT',
            headers: {'content-type':'application/json'},
            body: JSON.stringify({ profile_id: created.profile.id })
          });
        }
        document.getElementById('p-name').value = '';
        const uEl = document.getElementById('p-user');
        uEl.value = '';
        delete uEl.dataset.touched;
        if (fileInput) fileInput.value = '';
        document.getElementById('p-pref-note').value = '';
        document.getElementById('p-pref-shuffle').checked = false;
        document.getElementById('p-activate-now').checked = false;
        updateCreateProfilePreview();
        showFeedback(true, 'Perfil creat correctament: ' + ((created && created.profile && created.profile.display_name) || payload.username));
        await refresh();
      } catch (e) {
        showFeedback(false, e.message);
        await refresh();
      }
    }
    async function switchActiveProfile(profileId) {
      await postAction('/api/profiles/active', { profile_id: profileId }, 'PUT');
    }
    async function uploadProfileAvatar(profileId, input) {
      if (!input || !input.files || !input.files[0]) return;
      const data_url = await fileToDataUrl(input.files[0]);
      await postAction('/api/profiles/' + encodeURIComponent(profileId) + '/avatar', { data_url }, 'PUT');
      input.value = '';
    }
    async function deleteProfileAvatar(profileId) {
      await postAction('/api/profiles/' + encodeURIComponent(profileId) + '/avatar', {}, 'DELETE');
    }
    async function saveProfileChanges(profileId) {
      const nameEl = document.getElementById('pname-' + profileId);
      const colEl = document.getElementById('pcol-' + profileId);
      const langEl = document.getElementById('plang-' + profileId);
      const sortEl = document.getElementById('psort-' + profileId);
      const qmodeEl = document.getElementById('pqmode-' + profileId);
      const shufEl = document.getElementById('pshuf-' + profileId);
      const noteEl = document.getElementById('pnote-' + profileId);
      if (!nameEl) return;
      await postAction('/api/profiles/' + encodeURIComponent(profileId), {
        display_name: nameEl.value,
        accent_color: colEl ? colEl.value : undefined,
        preferences: {
          language: langEl ? langEl.value : 'ca',
          music_sort: sortEl ? sortEl.value : 'popularity',
          queue_mode: qmodeEl ? qmodeEl.value : 'direct',
          shuffle: Boolean(shufEl && shufEl.checked),
          note: noteEl ? noteEl.value.trim() : ''
        }
      }, 'PUT');
    }
    async function deleteProfile(profileId) {
      if (!confirm('Segur que vols eliminar el perfil "' + profileId + '"?')) return;
      await postAction('/api/profiles/' + encodeURIComponent(profileId), {}, 'DELETE');
    }
    function renderProfilesUI(profilesData) {
      const list = (profilesData && profilesData.profiles) || [];
      const activeId = (profilesData && profilesData.active_profile_id) || (list[0] && list[0].id);
      const sel = document.getElementById('hdr-prof-sel');
      const av = document.getElementById('hdr-prof-av');
      if (sel) {
        sel.innerHTML = list.map(p =>
          '<option value="' + esc(p.id) + '"' + (p.id === activeId ? ' selected' : '') + '>' + esc(p.display_name) + '</option>'
        ).join('');
      }
      const cur = list.find(p => p.id === activeId) || list[0];
      if (av && cur) {
        av.style.background = cur.accent_color || '#F0A830';
        av.innerHTML = cur.has_avatar && cur.avatar_url
          ? '<img src="' + esc(cur.avatar_url) + '" alt="" style="width:100%;height:100%;object-fit:cover;" />'
          : esc((cur.display_name || cur.username || '?')[0].toUpperCase());
      }
      const grid = document.getElementById('profiles-list');
      if (!grid) return;
      grid.innerHTML = list.map(p => {
        const isAct = p.id === activeId;
        const prefs = p.preferences || {};
        const lang = prefs.language || 'ca';
        const sort = prefs.music_sort || 'popularity';
        const qmode = prefs.queue_mode === 'queue' || prefs.queue_mode === true ? 'queue' : 'direct';
        const shuf = Boolean(prefs.shuffle);
        const note = prefs.note || '';
        const col = p.accent_color || '#F0A830';
        const avatarHtml = p.has_avatar && p.avatar_url
          ? '<img src="' + esc(p.avatar_url) + '" alt="" style="width:64px;height:64px;border-radius:999px;object-fit:cover;border:2px solid ' + esc(col) + ';" />'
          : '<div style="width:64px;height:64px;border-radius:999px;background:' + esc(col) + ';color:#070b14;display:flex;align-items:center;justify-content:center;font-weight:800;font-size:24px;border:2px solid ' + esc(col) + ';">' + esc((p.display_name || p.username || '?')[0].toUpperCase()) + '</div>';
        return '<div class="ns-box">' +
          '<div class="row" style="align-items:center; justify-content:space-between; margin-bottom:10px; gap:10px;">' +
            '<div class="row" style="align-items:center; gap:12px;">' + avatarHtml +
              '<div>' +
                '<div style="font-size:15px;"><strong>' + esc(p.display_name) + '</strong></div>' +
                '<div class="meta"><code>@' + esc(p.username) + '</code>' + (note ? ' <span class="pill" style="margin-left:4px;">' + esc(note) + '</span>' : '') + '</div>' +
              '</div>' +
            '</div>' +
            (isAct ? '<span class="pill ok">Actiu</span>' : '<button class="sec" onclick="switchActiveProfile(\'' + esc(p.id) + '\')">Activar</button>') +
          '</div>' +
          '<div class="row" style="gap:8px; margin-bottom:8px; flex-wrap:wrap;">' +
            '<label class="btn" style="margin:0;cursor:pointer;font-size:11.5px;padding:5px 10px;">Canviar foto<input type="file" accept="image/png,image/jpeg,image/webp" onchange="uploadProfileAvatar(\'' + esc(p.id) + '\', this)" style="display:none;" /></label>' +
            (p.has_avatar ? '<button class="sec" style="font-size:11.5px;padding:5px 10px;" onclick="deleteProfileAvatar(\'' + esc(p.id) + '\')">Treure foto</button>' : '') +
          '</div>' +
          '<div class="row" style="gap:8px; margin-bottom:8px; align-items:flex-end;">' +
            '<div style="flex:1;"><label for="pname-' + esc(p.id) + '">Nom visible</label><input id="pname-' + esc(p.id) + '" type="text" value="' + esc(p.display_name) + '" style="margin:0;" /></div>' +
            '<div style="width:52px;"><label for="pcol-' + esc(p.id) + '">Color</label><input id="pcol-' + esc(p.id) + '" type="color" value="' + esc(col) + '" style="padding:2px;height:36px;margin:0;" /></div>' +
          '</div>' +
          '<div class="row" style="gap:8px; margin-bottom:8px; flex-wrap:wrap; align-items:flex-end;">' +
            '<div style="flex:1;min-width:95px;"><label for="plang-' + esc(p.id) + '">Idioma</label><select id="plang-' + esc(p.id) + '" style="margin:0;">' +
              '<option value="ca"' + (lang === 'ca' ? ' selected' : '') + '>Català</option>' +
              '<option value="es"' + (lang === 'es' ? ' selected' : '') + '>Español</option>' +
              '<option value="en"' + (lang === 'en' ? ' selected' : '') + '>English</option>' +
            '</select></div>' +
            '<div style="flex:1;min-width:115px;"><label for="psort-' + esc(p.id) + '">Ordre música</label><select id="psort-' + esc(p.id) + '" style="margin:0;">' +
              '<option value="popularity"' + (sort === 'popularity' ? ' selected' : '') + '>Popularitat</option>' +
              '<option value="recent"' + (sort === 'recent' ? ' selected' : '') + '>Recents</option>' +
              '<option value="az"' + (sort === 'az' ? ' selected' : '') + '>A–Z</option>' +
              '<option value="za"' + (sort === 'za' ? ' selected' : '') + '>Z–A</option>' +
            '</select></div>' +
            '<div style="flex:1;min-width:115px;"><label for="pqmode-' + esc(p.id) + '">Mode</label><select id="pqmode-' + esc(p.id) + '" style="margin:0;">' +
              '<option value="direct"' + (qmode === 'direct' ? ' selected' : '') + '>Directe</option>' +
              '<option value="queue"' + (qmode === 'queue' ? ' selected' : '') + '>Cua · Festa</option>' +
            '</select></div>' +
          '</div>' +
          '<div class="row" style="gap:8px; margin-bottom:10px; align-items:flex-end; flex-wrap:wrap;">' +
            '<div style="flex:1;min-width:130px;"><label for="pnote-' + esc(p.id) + '">Nota</label><input id="pnote-' + esc(p.id) + '" type="text" value="' + esc(note) + '" placeholder="Etiqueta opcional..." style="margin:0;" /></div>' +
            '<label style="display:flex;align-items:center;gap:6px;margin:0 0 8px 0;cursor:pointer;font-size:12px;"><input id="pshuf-' + esc(p.id) + '" type="checkbox"' + (shuf ? ' checked' : '') + ' style="width:auto;margin:0;" /> Aleatori</label>' +
          '</div>' +
          '<div class="row" style="justify-content:space-between; align-items:center; gap:6px;">' +
            '<button class="sec" onclick="saveProfileChanges(\'' + esc(p.id) + '\')">Desar canvis</button>' +
            (list.length > 1 ? '<button class="danger" onclick="deleteProfile(\'' + esc(p.id) + '\')">Eliminar</button>' : '') +
          '</div>' +
        '</div>';
      }).join('');
    }
    async function createZkBackup() {
      await postAction('/api/sovereignty/backup', { passphrase: 'clau-sobirana-local' });
    }
    async function addBackupTarget() {
      const kind = document.getElementById('bkt-kind').value;
      const secretVal = document.getElementById('bkt-sk').value.trim();
      const body = {
        kind,
        name: document.getElementById('bkt-name').value.trim(),
        endpoint: document.getElementById('bkt-endpoint').value.trim(),
        bucket: document.getElementById('bkt-bucket').value.trim() || null,
        prefix: document.getElementById('bkt-prefix').value.trim() || 'bitxu',
        access_key: document.getElementById('bkt-ak').value.trim() || null,
        secret_key: kind === 'custom_s3' ? (secretVal || null) : null,
        instance_token: kind === 'bitxu_managed_s3' ? (secretVal || null) : null
      };
      await postAction('/api/backups/targets', body);
    }
    async function saveAppPolicy(modId) {
      const safe = modId.replace(/[^a-zA-Z0-9_-]/g, '_');
      const repSel = document.getElementById('pol-rep-' + safe);
      const repId = repSel ? repSel.value : '';
      const body = {
        enabled: document.getElementById('pol-en-' + safe).checked,
        target_id: document.getElementById('pol-tgt-' + safe).value,
        replica_target_ids: repId ? [repId] : [],
        auto_replicate: Boolean(repId),
        filesystem_name: document.getElementById('pol-fs-' + safe).value.trim(),
        periodicity: document.getElementById('pol-per-' + safe).value,
        retention: {
          keep_daily: Number(document.getElementById('pol-d-' + safe).value || 7),
          keep_weekly: Number(document.getElementById('pol-w-' + safe).value || 4),
          keep_monthly: Number(document.getElementById('pol-m-' + safe).value || 12)
        }
      };
      await postAction('/api/backups/policies/' + encodeURIComponent(modId), body, 'PUT');
    }
    async function runAppBackupNow(modId) {
      const passphrase = document.getElementById('bk-passphrase').value;
      await postAction('/api/backups/run/' + encodeURIComponent(modId), { passphrase });
    }
    async function syncRackDisks() {
      await postAction('/api/backups/rack-s3/sync-disks', {});
    }
    async function activateBoltPreset(variant) {
      await postAction('/api/llm/providers/bolt-preset', { variant: variant || 'e4b' });
    }
    async function addMeshCluster() {
      const apps = document.getElementById('mesh-apps').value
        .split(',')
        .map(s => s.trim())
        .filter(Boolean);
      const body = {
        label: document.getElementById('mesh-label').value.trim(),
        location: document.getElementById('mesh-location').value.trim() || 'Casa',
        tunnel_mode: document.getElementById('mesh-tunnel').value,
        endpoint: document.getElementById('mesh-endpoint').value.trim(),
        mesh_token: document.getElementById('mesh-token').value.trim() || null,
        auto_replicate_apps: apps,
        auto_discover_backups: true
      };
      await postAction('/api/mesh/clusters', body);
    }
    async function saveMeshReplication(peerId, appsList) {
      const safe = peerId.replace(/[^a-zA-Z0-9_-]/g, '_');
      const selected = [];
      appsList.forEach(a => {
        const cb = document.getElementById('mesh-app-' + safe + '-' + a.replace(/[^a-zA-Z0-9_-]/g, '_'));
        if (cb && cb.checked) selected.push(a);
      });
      await postAction('/api/mesh/clusters/' + encodeURIComponent(peerId) + '/replication', {
        apps: selected,
        auto_replicate_enabled: selected.length > 0
      }, 'PUT');
    }
    async function replicateMeshNow() {
      const passphrase = document.getElementById('bk-passphrase').value;
      await postAction('/api/mesh/replicate-now', { passphrase });
    }
    async function upgradeManagedPlan(targetId) {
      const safe = targetId.replace(/[^a-zA-Z0-9_-]/g, '_');
      const planId = document.getElementById('plan-sel-' + safe).value;
      try {
        const res = await api('/api/backups/managed/checkout', {
          method: 'POST', headers: {'content-type':'application/json'},
          body: JSON.stringify({ target_id: targetId, plan_id: planId })
        });
        showFeedback(true, 'Stripe Checkout preparat: ' + (res.checkout_url || JSON.stringify(res)));
      } catch (e) { showFeedback(false, e.message); }
    }
    async function refreshManagedBilling() {
      const sel = document.getElementById('billing-target-sel');
      const targetId = sel ? sel.value : '';
      const sumEl = document.getElementById('managed-billing-summary');
      const invEl = document.getElementById('managed-invoices-list');
      if (!targetId) {
        sumEl.textContent = 'Cap destí Bitxu Managed S3 configurat encara.';
        invEl.innerHTML = '';
        return;
      }
      try {
        const [sub, inv] = await Promise.all([
          api('/api/backups/managed/subscription?target_id=' + encodeURIComponent(targetId)),
          api('/api/backups/managed/invoices?target_id=' + encodeURIComponent(targetId))
        ]);
        const isGrace = sub.subscription_status === 'past_due_grace';
        const badgeCls = isGrace ? 'warn' : (sub.subscription_status === 'active' ? 'ok' : 'err');
        const nextCharge = sub.next_charge_at ? new Date(sub.next_charge_at).toISOString().slice(0, 10) : '—';
        const graceHtml = isGrace
          ? '<div class="banner warn" style="margin-top:8px;">Període de gràcia actiu fins <strong>' + esc(sub.grace_deadline_at || '') + '</strong>. Regularitza el pagament al Portal Stripe; les teves apps locals segueixen 100% operatives.</div>'
          : '';
        sumEl.innerHTML =
          '<span class="pill ' + badgeCls + '">' + esc(sub.subscription_status) + '</span> ' +
          '<strong>' + esc(sub.plan_name || sub.plan_id) + '</strong> · ' +
          'Propera càrrega (dia ' + esc(sub.pre_billing_anchor_day || 25) + '): <code>' + esc(nextCharge) + '</code> · ' +
          'Hetzner: <code>' + esc(sub.storage_box_type || 'sense caixa') + '</code> (' + esc(sub.storage_box_location || sub.eu_region || 'fsn1') + ')' +
          graceHtml;
        const list = inv.invoices || [];
        invEl.innerHTML = list.length ? list.map(i =>
          '<div class="list-item"><div><strong>' + esc(i.number || i.invoice_id) + '</strong> <span class="pill ' + (i.status === 'paid' ? 'ok' : 'warn') + '">' + esc(i.status) + '</span>' +
          '<div class="meta">' + esc(((i.amount_paid_cents || i.amount_due_cents || 0) / 100).toFixed(2)) + ' ' + esc((i.currency || 'eur').toUpperCase()) + ' · ' + esc(String(i.created_at || '').slice(0, 10)) + '</div></div>' +
          '<div class="row">' +
            '<button class="sec" onclick="downloadManagedInvoicePdf(\'' + esc(targetId) + '\',\'' + esc(i.invoice_id) + '\')">Descarregar PDF</button>' +
            (i.hosted_invoice_url ? '<a class="btn sec" href="' + esc(i.hosted_invoice_url) + '" target="_blank" rel="noopener">Veure a Stripe</a>' : '') +
          '</div></div>'
        ).join('') : '<p class="meta">Encara no hi ha factures emeses.</p>';
      } catch (e) { showFeedback(false, e.message); }
    }
    async function openManagedPortal() {
      const targetId = document.getElementById('billing-target-sel').value;
      if (!targetId) return;
      try {
        const res = await api('/api/backups/managed/portal', {
          method: 'POST', headers: {'content-type':'application/json'},
          body: JSON.stringify({ target_id: targetId, return_url: window.location.href })
        });
        showFeedback(true, 'Portal Stripe preparat: ' + (res.portal_url || JSON.stringify(res)));
        if (res.portal_url && res.mode === 'stripe_live') window.open(res.portal_url, '_blank', 'noopener');
      } catch (e) { showFeedback(false, e.message); }
    }
    async function downloadManagedInvoicePdf(targetId, invoiceId) {
      try {
        const headers = jwtToken ? { 'Authorization': 'Bearer ' + jwtToken } : {};
        const resp = await fetch('/api/backups/managed/invoices/' + encodeURIComponent(invoiceId) + '/pdf?target_id=' + encodeURIComponent(targetId), { headers });
        if (!resp.ok) throw new Error('Error descarregant PDF (' + resp.status + ')');
        const blob = await resp.blob();
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url; a.download = 'bitxu-invoice-' + invoiceId + '.pdf';
        document.body.appendChild(a); a.click(); document.body.removeChild(a);
        URL.revokeObjectURL(url);
      } catch (e) { showFeedback(false, e.message); }
    }
    async function createManagedSnapshot() {
      const targetId = document.getElementById('billing-target-sel').value;
      if (!targetId) return;
      await postAction('/api/backups/managed/snapshots', { target_id: targetId, description: 'manual-ui' });
    }
    async function askSovereignAgent() {
      const msg = document.getElementById('agent-prompt').value || 'Estat del sistema';
      const out = document.getElementById('agent-out');
      try {
        const res = await api('/api/agent/chat', {
          method: 'POST', headers: {'content-type':'application/json'},
          body: JSON.stringify({ message: msg, language: 'ca' })
        });
        out.textContent = (res.provider_used || 'Agent') + ': ' + (res.reply || '');
      } catch (e) { out.textContent = 'Error: ' + e.message; }
    }
    async function runAutonomousAgent() {
      const msg = document.getElementById('agent-prompt').value || 'Revisa salut del clúster i MCPs registrats';
      const out = document.getElementById('agent-out');
      try {
        const res = await api('/api/agent/run', {
          method: 'POST', headers: {'content-type':'application/json'},
          body: JSON.stringify({ instruction: msg })
        });
        const trace = (res.tool_trace || []).map(t => t.server_id + '.' + t.tool_name + ' [' + t.status + ']').join(' -> ');
        const pend = (res.pending_approvals || []).length;
        out.innerHTML = '<strong>' + esc(res.model || res.provider_used) + ':</strong> ' + esc(res.reply || '') +
          (trace ? '<div class="meta">Traça MCP: <code>' + esc(trace) + '</code></div>' : '') +
          (pend ? '<div class="meta" style="color:#fcd34d;">Pendents d\'aprovació explícita: ' + esc(pend) + '</div>' : '');
      } catch (e) { out.textContent = 'Error: ' + e.message; }
    }
    async function diagnoseCluster() {
      const out = document.getElementById('agent-out');
      try {
        const res = await api('/api/agent/diagnose', {
          method: 'POST', headers: {'content-type':'application/json'},
          body: JSON.stringify({})
        });
        out.innerHTML = '<strong>Diagnòstic (' + esc(res.status) + '):</strong> ' + esc(res.summary || '');
      } catch (e) { out.textContent = 'Error: ' + e.message; }
    }
    async function simulatePairMcp() {
      await postAction('/api/agent/mcp/simulate-pair', {
        module_id: document.getElementById('sim-mcp-id').value.trim() || 'domotica-sim',
        name: document.getElementById('sim-mcp-name').value.trim() || 'Servei Domòtica Simulat'
      });
    }
    async function loadLogs() {
      try {
        const ns = document.getElementById('log-ns').value;
        const pod = document.getElementById('log-pod').value;
        const lvl = document.getElementById('log-level').value;
        const q = document.getElementById('log-q').value;
        const params = new URLSearchParams();
        if (ns) params.set('namespace', ns);
        if (pod) params.set('pod', pod);
        if (lvl && lvl !== 'ALL') params.set('level', lvl);
        if (q) params.set('q', q);
        params.set('limit', '120');
        const data = await api('/api/cluster/logs?' + params.toString());
        document.getElementById('logs-engine-label').textContent = (data.engine || 'VictoriaLogs') + ' [' + (data.backend || 'ok') + ']';
        const logs = data.logs || [];
        document.getElementById('logs-output').innerHTML = logs.length ? logs.map(l => {
          const cls = l.level === 'ERROR' ? 'err' : (l.level === 'WARN' ? 'warn' : 'ok');
          const ts = String(l.timestamp || '').slice(11, 19);
          return '<div class="log-line">' +
            '<span class="meta">' + esc(ts) + '</span> ' +
            '<span class="pill ' + cls + '">' + esc(l.level) + '</span> ' +
            '<code>' + esc(l.namespace) + '/' + esc(l.pod) + '</code> ' +
            '<span class="meta">[' + esc(l.node) + ']</span> ' +
            esc(l.message) +
          '</div>';
        }).join('') : '<div class="meta">Cap registre coincideix amb els filtres actuals.</div>';
      } catch (e) {
        document.getElementById('logs-output').innerHTML = '<div class="banner err">' + esc(e.message) + '</div>';
      }
    }

    async function refresh() {
      const [status, health, metrics, appsData, catalogData, mpData, updatesData, nodesData, usersData, profilesData, dnsData, auditData, sovData, llmData, connData, mcpRegData, instData, tlsData, bkTargetsData, bkPoliciesData, bkHistoryData, meshData, meshRxData, boltBpData, approvalsData, agentFilesData] = await Promise.all([
        api('/api/cluster/status'),
        api('/api/cluster/health'),
        api('/api/cluster/metrics').catch(() => null),
        api('/api/apps').catch(() => ({ apps: [], total: 0 })),
        api('/api/catalog').catch(() => ({ modules: [], packs: [] })),
        api('/api/marketplace').catch(() => ({ items: [] })),
        api('/api/updates/check').catch(() => ({ updates_available: 0, modules: [] })),
        api('/api/nodes'),
        api('/api/users'),
        api('/api/profiles').catch(() => ({ active_profile_id: null, profiles: [] })),
        api('/api/dns/records'),
        api('/api/audit/pairing').catch(() => ({ events: [], report: null })),
        api('/api/sovereignty/matrix').catch(() => ({ entities: [] })),
        api('/api/llm/providers').catch(() => ({ providers: [] })),
        api('/api/agent/connectors').catch(() => ({ connectors: [] })),
        api('/api/agent/mcp-registry').catch(() => ({ servers: [], announcements: [], total_tools: 0 })),
        api('/api/instance').catch(() => null),
        api('/api/tls/status').catch(() => null),
        api('/api/backups/targets').catch(() => ({ targets: [] })),
        api('/api/backups/policies').catch(() => ({ policies: [] })),
        api('/api/backups/history').catch(() => ({ history: [] })),
        api('/api/mesh/clusters').catch(() => ({ clusters: [] })),
        api('/api/mesh/backups/list').catch(() => ({ replicas: [] })),
        api('/api/agent/multi-cluster-blueprint').catch(() => null),
        api('/api/agent/approvals?status=pending').catch(() => ({ approvals: [], pending_count: 0 })),
        api('/api/agent/files?scope=personal&zone=all').catch(() => ({ files: [], backend: 'local_sovereign' }))
      ]);

      document.getElementById('auth-box').style.display = 'none';
      document.getElementById('header-badges').innerHTML =
        '<span class="pill ' + (status.controller_state === 'READY' ? 'ok' : 'warn') + '">' + esc(status.controller_state) + '</span>' +
        '<span class="pill">Deploy: ' + esc(status.deploy_backend) + '</span>' +
        '<span class="pill">DNS: *.' + esc(status.dns_domain) + '</span>';

      document.getElementById('health-alerts').innerHTML = (health.alerts || []).map(a =>
        '<div class="banner warn"><strong>Alerta (' + esc(a.severity) + '):</strong> ' + esc(a.message) + '</div>'
      ).join('');

      const cm = (metrics && metrics.cluster) || {};
      const cpuPct = Number(cm.cpu_usage_percent || 0);
      const ramPct = Number(cm.ram_usage_percent || 0);
      const diskPct = Number(cm.disk_usage_percent || 0);
      document.getElementById('kpis').innerHTML =
        '<div class="kpi"><div class="kpi-label">CPU Clúster</div><div class="kpi-val">' + esc(cpuPct) + '%</div>' +
          '<div class="kpi-sub">' + esc(cm.cpu_cores_total || 0) + ' cores · ' + esc(cm.nodes_total || 0) + ' nodes</div>' +
          '<div class="bar-track"><div class="bar-fill ' + pctClass(cpuPct) + '" style="width:' + Math.min(100, cpuPct) + '%"></div></div></div>' +
        '<div class="kpi"><div class="kpi-label">Memòria RAM</div><div class="kpi-val">' + esc(ramPct) + '%</div>' +
          '<div class="kpi-sub">' + esc(cm.ram_used_mb || 0) + ' / ' + esc(cm.ram_total_mb || 0) + ' MB</div>' +
          '<div class="bar-track"><div class="bar-fill ' + pctClass(ramPct) + '" style="width:' + Math.min(100, ramPct) + '%"></div></div></div>' +
        '<div class="kpi"><div class="kpi-label">Disc Consumit</div><div class="kpi-val">' + esc(cm.disk_used_gb || 0) + ' GB</div>' +
          '<div class="kpi-sub">' + esc(diskPct) + '% de ' + esc(cm.disk_total_gb || 0) + ' GB</div>' +
          '<div class="bar-track"><div class="bar-fill ' + pctClass(diskPct) + '" style="width:' + Math.min(100, diskPct) + '%"></div></div></div>' +
        '<div class="kpi"><div class="kpi-label">Pods Actius</div><div class="kpi-val">' + esc(cm.pods_running || 0) + '/' + esc(cm.pods_total || 0) + '</div>' +
          '<div class="kpi-sub">' + esc(cm.namespaces_total || 0) + ' namespaces · ' + esc(cm.modules_installed || 0) + ' apps</div></div>';

      // Tab 1: Apps Hub + Pluggable Catalog
      const apps = appsData.apps || [];
      document.getElementById('apps-count-pill').textContent = apps.length + ' instal·lades';
      document.getElementById('installed-apps-grid').innerHTML = apps.length ? apps.map(a => {
        const obBadge = a.onboarding_pod_active
          ? '<span class="pill warn">Pod Onboarding actiu</span>'
          : (a.onboarding_completed ? '<span class="pill ok">Onboarding completat ✓</span>' : '');
        return '<div class="ns-box">' +
          '<div class="row" style="justify-content:space-between;"><strong>' + esc(a.name) + '</strong><div class="row">' + obBadge + '<span class="pill ok">' + esc(a.pods_running) + '/' + esc(a.pods_total) + ' pods</span></div></div>' +
          '<div class="meta" style="margin:4px 0;">Namespace: <code>' + esc(a.namespace) + '</code> · v' + esc(a.version) + ' · Node: ' + esc(a.target_node_id) + (a.filesystem_name ? ' · FS: <code>' + esc(a.filesystem_name) + '</code>' : '') + '</div>' +
          '<div class="meta">CPU: ' + esc(a.cpu_millicores) + ' mC · RAM: ' + esc(a.memory_mb) + ' MB · Disc: ' + esc(a.disk_gb) + ' GB</div>' +
          '<div class="row" style="margin-top:10px;">' +
            (a.app_url ? '<a class="btn sec" href="' + esc(a.app_url) + '" target="_blank">Obrir App</a>' : '') +
            (a.setup_wizard_url ? '<a class="btn sec" href="' + esc(a.setup_wizard_url) + '" target="_blank">Wizard Onboarding</a>' : '') +
            (a.onboarding_pod_active ? '<button class="sec" onclick="completeModuleOnboarding(\'' + esc(a.id) + '\')">Completar Onboarding</button>' : '') +
            '<button class="sec" onclick="openNamespaceLogs(\'' + esc(a.namespace) + '\')">Logs</button>' +
            '<button class="danger" onclick="uninstallModule(\'' + esc(a.id) + '\')">Desinstal·lar</button>' +
          '</div>' +
        '</div>';
      }).join('') : '<p class="meta">Cap aplicació instal·lada encara. El servidor base arrenca net; escull quines apps vols afegir al catàleg.</p>';

      renderUpdates(updatesData);
      renderMarketplaceItems(mpData.items || []);

      const packs = catalogData.packs || [];
      document.getElementById('packs-list').innerHTML = packs.map(p =>
        '<div class="ns-box">' +
          '<div class="row" style="justify-content:space-between;"><strong>' + esc(p.name) + '</strong>' +
          '<span class="pill ' + (p.can_install ? 'ok' : 'warn') + '">' + (p.can_install ? 'Disponible' : 'Requereix més RAM/Disc') + '</span></div>' +
          '<div class="meta" style="margin:4px 0;">' + esc(p.tagline) + '</div>' +
          '<div class="meta">Substitueix: ' + esc((p.replaces || []).join(', ')) + '</div>' +
        '</div>'
      ).join('');

      // Tab 2: Node & Namespace Monitoring
      const nodeMetrics = (metrics && metrics.nodes) || [];
      document.getElementById('nodes-metrics-grid').innerHTML = nodeMetrics.length ? nodeMetrics.map(n =>
        '<div class="ns-box">' +
          '<div class="row" style="justify-content:space-between;"><strong>' + esc(n.node_id) + '</strong><span class="pill ok">' + esc(n.pods_count) + ' pods</span></div>' +
          '<div class="meta">CPU: ' + esc(n.cpu_usage_percent) + '% (' + esc(n.cpu_cores) + ' cores) · RAM: ' + esc(n.ram_used_mb) + '/' + esc(n.ram_total_mb) + ' MB</div>' +
          '<div class="meta">Disc: ' + esc(n.disk_used_gb) + '/' + esc(n.disk_total_gb) + ' GB · Font: <code>' + esc(n.telemetry_source) + '</code></div>' +
        '</div>'
      ).join('') : '<p class="meta">Sense nodes actius.</p>';

      const namespaces = (metrics && metrics.namespaces) || [];
      document.getElementById('pods-summary-pill').textContent = (cm.pods_running || 0) + '/' + (cm.pods_total || 0) + ' pods';
      const nsSel = document.getElementById('log-ns');
      const prevNs = nsSel.value;
      nsSel.innerHTML = '<option value="">Tots els Namespaces</option>' + namespaces.map(ns =>
        '<option value="' + esc(ns.namespace) + '">' + esc(ns.namespace) + ' (' + esc(ns.pods_total) + ' pods)</option>'
      ).join('');
      if (prevNs) nsSel.value = prevNs;

      document.getElementById('namespaces-monitor-list').innerHTML = namespaces.map(ns =>
        '<div class="ns-box">' +
          '<div class="row" style="justify-content:space-between; margin-bottom:6px;">' +
            '<div><strong>Namespace: <code>' + esc(ns.namespace) + '</code></strong> <span class="pill">' + esc(ns.layer) + '</span> <span class="meta">' + esc(ns.module_name) + '</span></div>' +
            '<div class="row"><span class="meta">' + esc(ns.pods_running) + '/' + esc(ns.pods_total) + ' pods · ' + esc(ns.cpu_millicores) + ' mC · ' + esc(ns.memory_mb) + ' MB</span>' +
            '<button class="sec" onclick="openNamespaceLogs(\'' + esc(ns.namespace) + '\')">Logs</button></div>' +
          '</div>' +
          (ns.pods || []).map(p =>
            '<div class="pod-row">' +
              '<div><strong>' + esc(p.name) + '</strong> <span class="meta">(' + esc(p.node_id) + ')</span></div>' +
              '<div class="row"><span class="pill ' + (p.ready ? 'ok' : 'warn') + '">' + esc(p.phase) + '</span>' +
              '<span class="meta">' + esc(p.cpu_millicores) + ' mC · ' + esc(p.memory_mb) + ' MB · restarts: ' + esc(p.restarts) + '</span></div>' +
            '</div>'
          ).join('') +
        '</div>'
      ).join('');

      // Tab 4: Visual Pairing & Nodes
      const cState = status.controller_state || 'UNPROVISIONED_BLE';
      const pipeStages = [
        ['1. Mode BLE', cState === 'UNPROVISIONED_BLE' || cState === 'RECOVERY_BLE' ? 'active' : 'done'],
        ['2. Wi-Fi Connectat', status.wifi_ssid ? 'done' : ''],
        ['3. K3s + DNS Actiu', cState === 'READY' ? 'done' : ''],
        ['4. Nodes & Packs', (nodesData.nodes || []).some(n => n.state === 'REGISTERED_PENDING') ? 'active' : (apps.length ? 'done' : '')]
      ];
      document.getElementById('pairing-pipeline').innerHTML = pipeStages.map(st =>
        '<div class="stage ' + st[1] + '"><strong>' + esc(st[0]) + '</strong></div>'
      ).join('');

      const nodes = nodesData.nodes || [];
      document.getElementById('nodes-list').innerHTML = nodes.length ? nodes.map(n =>
        '<div class="list-item">' +
          '<div><strong>' + esc(n.inventory.node_id) + '</strong> <span class="pill">' + esc(n.state) + '</span> ' +
          '<span class="pill ' + (n.health_status === 'healthy' ? 'ok' : 'warn') + '">' + esc(n.health_status || 'healthy') + '</span>' +
          '<div class="meta">' + esc(n.inventory.arch) + ' · ' + esc(n.inventory.cpu_cores) + ' CPU · ' + esc(n.inventory.ram_mb) + ' MB · ' + esc(n.inventory.disk_gb) + ' GB</div></div>' +
          '<div class="row">' +
          (n.state === 'REGISTERED_PENDING' ? '<button onclick="postAction(\'/api/nodes/' + esc(n.inventory.node_id) + '/approve\', {})">Instal·lar / Aprovar</button>' : '') +
          (n.inventory.role === 'stackable_node' && n.state === 'JOINED_ACTIVE' ? '<button class="danger" onclick="postAction(\'/api/nodes/' + esc(n.inventory.node_id) + '/shutdown\', {})">Shutdown</button>' : '') +
          '</div>' +
        '</div>'
      ).join('') : '<p class="meta">Cap node registrat.</p>';

      const rep = auditData.report;
      const evs = auditData.events || [];
      if (rep) {
        document.getElementById('audit-summary').className = 'banner ' + (rep.valid ? 'ok' : (evs.length ? 'warn' : ''));
        document.getElementById('audit-summary').innerHTML =
          '<strong>Validació:</strong> ' + (rep.valid ? 'CORRECTE (PASS)' : 'PENDENT') +
          ' · SHA-256: ' + (rep.chain_intact ? 'INTACTA' : 'TRENCADA') + ' · Events: ' + esc(rep.total_events);
      }
      document.getElementById('audit-list').innerHTML = evs.slice(-10).map(ev =>
        '<div class="list-item"><div><code>#' + esc(ev.seq) + '</code> <strong>' + esc(ev.event_type) + '</strong> <span class="meta">(' + esc(ev.peer_id) + ')</span></div>' +
        '<code>' + esc((ev.event_hash || '').slice(0, 12)) + '</code></div>'
      ).join('');

      // Tab 5: Governance
      renderProfilesUI(profilesData);
      document.getElementById('users-list').innerHTML = (usersData.users || []).map(u =>
        '<div class="list-item"><div><strong>' + esc(u.display_name) + '</strong> <code>@' + esc(u.username) + '</code> <span class="pill">' + esc(u.role) + '</span></div>' +
        (u.id !== 'admin' ? '<button class="danger" onclick="deleteUser(\'' + esc(u.id) + '\')">Eliminar</button>' : '') + '</div>'
      ).join('');
      document.getElementById('dns-list').innerHTML = (dnsData.records || []).map(d =>
        '<div class="list-item"><code>' + esc(d.fqdn) + '</code><span class="meta">' + esc(d.service_name) + ':' + esc(d.port) + '</span></div>'
      ).join('') || '<p class="meta">Cap ruta DNS registrada.</p>';
      document.getElementById('llm-list').innerHTML = (llmData.providers || []).map(p =>
        '<div class="list-item"><div><strong>' + esc(p.name) + '</strong> <code>' + esc(p.model) + '</code> <span class="meta">' + esc(p.endpoint) + '</span></div>' +
        '<span class="pill ok">' + (p.zero_retention ? '0-Retention' : 'Estàndard') + '</span></div>'
      ).join('') || '<p class="meta">Cap proveïdor LLM configurat.</p>';
      if (boltBpData) {
        const bp = boltBpData.controller_llm || {};
        document.getElementById('bolt-blueprint-box').innerHTML =
          '<strong>Patró + BOLT:</strong> Model <code>' + esc(bp.model) + '</code> · OpenAI API <code>' + esc(bp.chat_completions_endpoint) + '</code> · Clústers federats MCP: <strong>' + esc((boltBpData.mcp_federation || []).length) + '</strong>';
      }
      document.getElementById('connectors-list').innerHTML = (connData.connectors || []).map(c =>
        '<div class="list-item"><div><strong>' + esc(c.id) + '</strong> <span class="meta">' + esc(c.endpoint) + '</span></div>' +
        '<span class="pill ' + (c.status === 'paired' ? 'ok' : 'warn') + '">' + esc(c.status) + '</span></div>'
      ).join('');
      document.getElementById('mcp-registry-list').innerHTML = (mcpRegData.servers || []).map(s =>
        '<div class="list-item"><div><strong>' + esc(s.name) + '</strong> <code>' + esc(s.server_id) + '</code> <span class="pill">' + esc(s.namespace) + '</span> <span class="pill accent">' + esc((s.tools || []).length) + ' eines</span>' +
        '<div class="meta">' + esc(s.endpoint) + ' · font: ' + esc(s.source) + '</div></div>' +
        '<div class="row"><span class="pill ' + (s.status === 'online' ? 'ok' : 'warn') + '">' + esc(s.status) + '</span>' +
        (s.server_id !== 'bitxu-os-core' ? '<button class="danger" onclick="postAction(\'/api/agent/mcp-registry/' + esc(s.server_id) + '\', {}, \'DELETE\')">Baixa</button>' : '') +
        '</div></div>'
      ).join('') || '<p class="meta">Cap servidor MCP registrat.</p>';
      document.getElementById('mcp-announcements-list').innerHTML = (mcpRegData.announcements || []).slice(0, 8).map(ev =>
        '<div class="list-item"><div><strong>' + esc(ev.action) + '</strong> <code>' + esc(ev.server_id) + '</code> <span class="meta">' + esc(ev.summary) + '</span></div>' +
        '<span class="pill">' + esc(ev.tools_count) + ' eines</span></div>'
      ).join('') || '<p class="meta">Cap anunci recent.</p>';
      document.getElementById('agent-approvals-list').innerHTML = (approvalsData.approvals || []).map(a =>
        '<div class="list-item"><div><strong>' + esc(a.server_id + '.' + a.tool_name) + '</strong> <span class="pill warn">' + esc(a.risk_level) + '</span>' +
        '<div class="meta">' + esc(a.source_channel) + ' · ' + esc(a.scope) + ' · ' + esc(a.reason) + '</div></div>' +
        '<div class="row"><button onclick="postAction(\'/api/agent/approvals/' + esc(a.id) + '/approve\', {})">Aprovar</button>' +
        '<button class="danger" onclick="postAction(\'/api/agent/approvals/' + esc(a.id) + '/reject\', {})">Rebutjar</button></div></div>'
      ).join('') || '<p class="meta">Cap acció pendent d\'aprovació.</p>';
      document.getElementById('agent-files-list').innerHTML = (agentFilesData.files || []).map(f =>
        '<div class="list-item"><div><strong>/' + esc(f.zone + '/' + f.path) + '</strong> <span class="meta">' + esc(f.size_bytes) + ' B · ' + esc(agentFilesData.backend || '') + '</span></div>' +
        '<span class="pill">' + esc(f.scope) + '</span></div>'
      ).join('') || '<p class="meta">Cap fitxer al Repositori Agèntic.</p>';
      if (instData) {
        document.getElementById('instance-summary').innerHTML =
          '<strong>Instància:</strong> <code>' + esc(instData.instance_id) + '</code> · Perfil: <span class="pill ok">' + esc(instData.profile) + '</span> · ' +
          (instData.standalone ? '100% Autònoma (sense dependències cloud)' : 'Federada');
        document.getElementById('peers-list').innerHTML = (instData.peers || []).map(p =>
          '<div class="list-item"><strong>' + esc(p.label) + '</strong><code>' + esc(p.endpoint) + '</code></div>'
        ).join('') || '<p class="meta">Sense parells federats.</p>';
      }
      if (tlsData) {
        document.getElementById('tls-summary').innerHTML = 'CA: <code>' + esc(tlsData.ca_subject) + '</code> · Fingerprint: <code>' + esc(String(tlsData.fingerprint_sha256 || '').slice(0, 20)) + '...</code> · <a class="btn sec" href="/api/tls/ca.crt">Descarregar CA (.crt)</a>';
      }
      document.getElementById('sovereignty-list').innerHTML = (sovData.entities || []).map(e =>
        '<div class="list-item"><div><strong>' + esc(e.microapp_slug) + '</strong> <span class="meta">' + esc(e.ambit_id) + '</span></div><span class="pill">' + esc(e.mode) + '</span></div>'
      ).join('');

      // Tab 6: Multi-Site Mesh & Backups & S3
      const backupApps = [{ id: 'bitxu-core', name: 'Bitxu Control Plane (Core)', filesystem_name: 'bitxu-core-state' }].concat(apps);
      const appIds = backupApps.map(a => a.id);
      const meshClusters = meshData.clusters || [];
      document.getElementById('mesh-clusters-list').innerHTML = meshClusters.length ? meshClusters.map(mc => {
        const safe = esc(mc.peer_id).replace(/[^a-zA-Z0-9_-]/g, '_');
        const cbs = appIds.map(aid => {
          const chk = (mc.auto_replicate_apps || []).includes(aid) ? ' checked' : '';
          return '<label class="meta" style="margin-right:8px;"><input id="mesh-app-' + safe + '-' + aid.replace(/[^a-zA-Z0-9_-]/g, '_') + '" type="checkbox" style="width:auto;"' + chk + ' /> ' + esc(aid) + '</label>';
        }).join('');
        return '<div class="ns-box">' +
          '<div class="row" style="justify-content:space-between;">' +
            '<div><strong>' + esc(mc.label) + '</strong> <span class="pill">' + esc(mc.location) + '</span> <span class="pill ok">' + (mc.no_public_ports ? '0 Ports Oberts ✓' : esc(mc.tunnel_mode)) + '</span></div>' +
            '<div class="row">' +
              '<button class="sec" onclick="postAction(\'/api/mesh/clusters/' + esc(mc.peer_id) + '/discover-backups\', {})">Descobrir Vaults (' + esc((mc.discovered_backup_systems || []).length) + ')</button>' +
              '<button class="sec" onclick="saveMeshReplication(\'' + esc(mc.peer_id) + '\', ' + JSON.stringify(appIds).replace(/"/g, '&quot;') + ')">Desar Rèplica Auto</button>' +
              '<button class="danger" onclick="postAction(\'/api/mesh/clusters/' + esc(mc.peer_id) + '\', {}, \'DELETE\')">Desvincular</button>' +
            '</div>' +
          '</div>' +
          '<div class="meta">Túnel: <code>' + esc(mc.tunnel_mode) + '</code> · Endpoint: <code>' + esc(mc.endpoint) + '</code>' + (mc.relay_endpoint ? ' · Relé: <code>' + esc(mc.relay_endpoint) + '</code>' : '') + '</div>' +
          '<div style="margin-top:6px;">Apps amb rèplica automàtica: ' + cbs + '</div>' +
        '</div>';
      }).join('') : '<p class="meta">Cap clúster parell connectat encara (ex: Oficina ↔ Casa).</p>';

      const targets = bkTargetsData.targets || [];
      const bSel = document.getElementById('billing-target-sel');
      if (bSel) {
        const mgTargets = targets.filter(t => t.kind === 'bitxu_managed_s3');
        const prevVal = bSel.value;
        bSel.innerHTML = mgTargets.length
          ? mgTargets.map(t => '<option value="' + esc(t.id) + '">' + esc(t.name) + '</option>').join('')
          : '<option value="">Sense Bitxu Managed S3</option>';
        if (prevVal && mgTargets.some(t => t.id === prevVal)) bSel.value = prevVal;
      }
      document.getElementById('backup-targets-list').innerHTML = targets.map(t => {
        const safe = esc(t.id).replace(/[^a-zA-Z0-9_-]/g, '_');
        const scopeLabel = t.scope === 'online' ? '[ONLINE]' : (t.scope === 'mesh_peer' ? '[MESH PEER]' : '[LOCAL]');
        let quotaHtml = '';
        if (t.quota_bytes) {
          const used = Number(t.used_bytes || 0);
          const q = Number(t.quota_bytes);
          const pct = Math.min(100, Math.round((used / q) * 100));
          quotaHtml = '<div class="meta">Quota: ' + Math.round(used / 1048576) + ' MB / ' + Math.round(q / 1073741824 * 10) / 10 + ' GB (' + pct + '% · ' + esc(t.plan_id || (t.disk_meta ? t.disk_meta.transport : '')) + ')</div>' +
            '<div class="bar-track" style="max-width:340px;"><div class="bar-fill ' + pctClass(pct) + '" style="width:' + pct + '%"></div></div>';
        }
        const diskBadge = t.disk_meta ? '<span class="pill ok">' + esc((t.disk_meta.transport || 'USB').toUpperCase()) + ' ' + esc(t.disk_meta.device_path || '') + '</span>' : '';
        const browserBtn = t.browser_url ? '<a class="btn sec" href="' + esc(t.browser_url) + '" target="_blank">Obrir Navegador S3</a>' : '';
        const mgBtns = t.kind === 'bitxu_managed_s3'
          ? '<select id="plan-sel-' + safe + '" style="margin-bottom:0;"><option value="tier-5tb">5 TB · 24 € · bx21</option><option value="tier-10tb">10 TB · 45 € · bx31</option><option value="tier-20tb">20 TB · 89 € · bx41</option></select>' +
            '<button class="sec" onclick="upgradeManagedPlan(\'' + esc(t.id) + '\')">Stripe Pla</button>' +
            '<button class="sec" onclick="postAction(\'/api/backups/targets/' + esc(t.id) + '/quota\', {}, \'GET\')">Quota</button>'
          : '';
        const delBtn = t.id !== 'local-default' ? '<button class="danger" onclick="postAction(\'/api/backups/targets/' + esc(t.id) + '\', {}, \'DELETE\')">Eliminar</button>' : '';
        return '<div class="ns-box"><div class="row" style="justify-content:space-between;"><div><span class="pill">' + esc(scopeLabel) + '</span> <strong>' + esc(t.name) + '</strong> <span class="pill accent">' + esc(t.kind) + '</span> ' + diskBadge +
          (t.bucket ? ' <code>' + esc(t.bucket) + '</code>' : '') + '<div class="meta">' + esc(t.endpoint || 'Disc local del controlador') + '</div>' + quotaHtml +
          '</div><div class="row">' + browserBtn + mgBtns + delBtn + '</div></div></div>';
      }).join('');

      const polMap = {};
      (bkPoliciesData.policies || []).forEach(p => { polMap[p.module_id] = p; });
      document.getElementById('backup-policies-list').innerHTML = backupApps.map(a => {
        const p = polMap[a.id] || { enabled: false, target_id: 'local-default', replica_target_ids: [], filesystem_name: a.filesystem_name || (a.id + '-data'), periodicity: 'daily', retention: { keep_daily: 7, keep_weekly: 4, keep_monthly: 12 } };
        const safe = esc(a.id).replace(/[^a-zA-Z0-9_-]/g, '_');
        const tgtOpts = targets.map(t => {
          const sl = t.scope === 'online' ? '[ONLINE]' : (t.scope === 'mesh_peer' ? '[MESH]' : '[LOCAL]');
          return '<option value="' + esc(t.id) + '"' + (p.target_id === t.id ? ' selected' : '') + '>' + esc(sl + ' ' + t.name) + '</option>';
        }).join('');
        const curRep = (p.replica_target_ids && p.replica_target_ids[0]) || '';
        const repOpts = '<option value="">Sense rèplica creuada</option>' + targets.filter(t => t.id !== p.target_id).map(t =>
          '<option value="' + esc(t.id) + '"' + (curRep === t.id ? ' selected' : '') + '>Rèplica -> ' + esc(t.name) + '</option>'
        ).join('');
        const perOpts = ['hourly','daily','weekly'].map(v => '<option value="' + v + '"' + (p.periodicity === v ? ' selected' : '') + '>' + v + '</option>').join('');
        return '<div class="ns-box">' +
          '<div class="row" style="justify-content:space-between; margin-bottom:8px;">' +
            '<div><strong>' + esc(a.name) + '</strong> <code>' + esc(a.id) + '</code> ' + (p.last_status ? '<span class="pill ' + (p.last_status === 'ok' ? 'ok' : 'err') + '">' + esc(p.last_status) + '</span>' : '') + '</div>' +
            '<label class="meta"><input id="pol-en-' + safe + '" type="checkbox" style="width:auto;"' + (p.enabled ? ' checked' : '') + ' /> Actiu</label>' +
          '</div>' +
          '<div class="row">' +
            '<input id="pol-fs-' + safe + '" type="text" value="' + esc(p.filesystem_name) + '" placeholder="filesystem_name" style="flex:1; min-width:120px; margin-bottom:0;" />' +
            '<select id="pol-tgt-' + safe + '" style="flex:1; min-width:150px; margin-bottom:0;">' + tgtOpts + '</select>' +
            '<select id="pol-rep-' + safe + '" style="flex:1; min-width:140px; margin-bottom:0;">' + repOpts + '</select>' +
            '<select id="pol-per-' + safe + '" style="width:105px; margin-bottom:0;">' + perOpts + '</select>' +
            '<input id="pol-d-' + safe + '" type="number" value="' + esc((p.retention && p.retention.keep_daily) || 7) + '" style="width:60px; margin-bottom:0;" title="Diaris" />' +
            '<input id="pol-w-' + safe + '" type="number" value="' + esc((p.retention && p.retention.keep_weekly) || 4) + '" style="width:60px; margin-bottom:0;" title="Setmanals" />' +
            '<input id="pol-m-' + safe + '" type="number" value="' + esc((p.retention && p.retention.keep_monthly) || 12) + '" style="width:60px; margin-bottom:0;" title="Mensuals" />' +
            '<button class="sec" onclick="saveAppPolicy(\'' + esc(a.id) + '\')">Desar</button>' +
            '<button onclick="runAppBackupNow(\'' + esc(a.id) + '\')">Backup Ara</button>' +
          '</div>' +
          (p.last_error ? '<div class="meta" style="color:#fecaca; margin-top:6px;">Error: ' + esc(p.last_error) + '</div>' : '') +
        '</div>';
      }).join('');

      const hist = bkHistoryData.history || [];
      document.getElementById('backup-history-list').innerHTML = hist.length ? hist.slice(0, 20).map(h =>
        '<div class="list-item"><div><strong>' + esc(h.module_id) + '</strong> (<code>' + esc(h.filesystem_name) + '</code>) -> <code>' + esc(h.target_id) + '</code>' +
        ((h.replicated_to && h.replicated_to.length) ? ' + Rèpliques: <code>' + esc(h.replicated_to.join(', ')) + '</code>' : '') +
        '<div class="meta">' + esc(h.object_key) + '</div></div>' +
        '<span class="pill ok">' + esc(h.size_bytes) + ' B</span></div>'
      ).join('') : '<p class="meta">Cap còpia executada encara.</p>';

      const rx = meshRxData.replicas || [];
      document.getElementById('mesh-received-list').innerHTML = rx.length ? rx.slice(0, 15).map(r =>
        '<div class="list-item"><div><strong>' + esc(r.source_cluster) + ' / ' + esc(r.module_id) + '</strong> (<code>' + esc(r.filesystem_name) + '</code>)<div class="meta">' + esc(r.rack_s3_key || r.local_path) + '</div></div>' +
        '<span class="pill ok">' + esc(r.size_bytes) + ' B</span></div>'
      ).join('') : '<p class="meta">Cap rèplica rebuda d\'altres ubicacions encara.</p>';
    }

    refresh().catch(e => showFeedback(false, e.message));
  </script>
</body>
</html>
"##
}

pub fn render_minimalist_phone_html() -> &'static str {
    r#"<!doctype html>
<html lang="ca">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1" />
  <title>Bitxu Phone — Només l'Essencial</title>
  <style>
    :root { --bg: #050811; --card: #0f172a; --border: #1e293b; --text: #f8fafc; --muted: #94a3b8; --accent: #f59e0b; }
    * { box-sizing: border-box; }
    body { margin: 0; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; background: var(--bg); color: var(--text); }
    .phone { max-width: 440px; margin: 0 auto; min-height: 100vh; padding: 18px 14px 42px; }
    header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px; padding-bottom: 10px; border-bottom: 1px solid var(--border); }
    .title { font-size: 18px; font-weight: 800; }
    .pill { font-size: 11px; padding: 3px 9px; border-radius: 999px; border: 1px solid var(--border); color: var(--muted); }
    .dock { display: grid; grid-template-columns: repeat(5, 1fr); gap: 6px; margin-bottom: 16px; }
    .dock button { background: var(--card); color: var(--text); border: 1px solid var(--border); border-radius: 12px; padding: 10px 4px; font-size: 12px; font-weight: 700; cursor: pointer; }
    .dock button.active { border-color: var(--accent); color: var(--accent); }
    .card { background: var(--card); border: 1px solid var(--border); border-radius: 14px; padding: 14px; margin-bottom: 12px; }
    h2 { margin: 0 0 8px; font-size: 15px; }
    .muted { color: var(--muted); font-size: 12.5px; }
    input, textarea { width: 100%; background: #070b14; color: var(--text); border: 1px solid #334155; border-radius: 10px; padding: 10px; font-size: 14px; margin-bottom: 8px; }
    .btn { background: var(--accent); color: #070b14; border: none; border-radius: 10px; padding: 9px 14px; font-weight: 800; font-size: 13px; cursor: pointer; text-decoration: none; display: inline-block; }
    .item { border-top: 1px solid var(--border); padding: 8px 0; font-size: 13px; }
  </style>
</head>
<body>
  <div class="phone">
    <header>
      <div class="title">Bitxu Phone</div>
      <span class="pill">Essencial · Pluggable</span>
    </header>
    <nav class="dock">
      <button class="active" onclick="showTab('agent', this)">Agent</button>
      <button onclick="showTab('mail', this)">Correu</button>
      <button onclick="showTab('tel', this)">Telèfon</button>
      <button onclick="showTab('wa', this)">WhatsApp</button>
      <button onclick="showTab('apps', this)">Apps</button>
    </nav>

    <section id="tab-agent" class="card">
      <h2>Agent Sobirà</h2>
      <p class="muted">Conversa amb el teu agent connectat a la Passarel·la 0-Retention i MCP propi.</p>
      <textarea id="agent-msg" rows="2" placeholder="Què tinc pendent avui?"></textarea>
      <button class="btn" onclick="askAgent()">Enviar a l'Agent</button>
      <div id="agent-reply" class="item muted"></div>
    </section>

    <section id="tab-mail" class="card" style="display:none">
      <h2>Correu Sobirà (SMTP)</h2>
      <div id="mail-status" class="muted">Carregant estat del connector SMTP...</div>
    </section>

    <section id="tab-tel" class="card" style="display:none">
      <h2>Telèfon</h2>
      <p class="muted">Trucades directes sense notificacions invasives ni seguiment.</p>
      <input id="dial" type="tel" placeholder="+34 600 000 000" />
      <button class="btn" onclick="alert('Trucada iniciada a ' + document.getElementById('dial').value)">Trucar</button>
    </section>

    <section id="tab-wa" class="card" style="display:none">
      <h2>Missatgeria</h2>
      <div id="wa-status" class="muted">Carregant estat dels connectors...</div>
    </section>

    <section id="tab-apps" class="card" style="display:none">
      <h2>Apps i Continguts Instal·lats</h2>
      <p class="muted">La Mediateca i les Subscripcions s'instal·len com a mòduls pluggables al Hub d'Apps.</p>
      <div id="installed-apps-feed" class="muted">Carregant...</div>
      <div style="margin-top:10px;"><a class="btn" href="/">Obrir Hub d'Apps</a></div>
    </section>
  </div>

  <script>
    function esc(v) {
      return String(v ?? '').replace(/[&<>"']/g, function(ch) {
        return ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'})[ch];
      });
    }
    function showTab(id, btn) {
      ['agent','mail','tel','wa','apps'].forEach(t => {
        document.getElementById('tab-' + t).style.display = (t === id) ? 'block' : 'none';
      });
      document.querySelectorAll('.dock button').forEach(b => b.classList.remove('active'));
      if (btn) btn.classList.add('active');
    }
    async function askAgent() {
      const msg = document.getElementById('agent-msg').value;
      const out = document.getElementById('agent-reply');
      out.textContent = 'Pensant...';
      try {
        const res = await fetch('/api/agent/chat', {
          method: 'POST', headers: {'content-type': 'application/json'},
          body: JSON.stringify({ message: msg, language: 'ca' })
        });
        const data = await res.json();
        out.innerHTML = '<strong>' + esc(data.provider_used || 'Agent') + ':</strong> ' + esc(data.reply || data.error);
      } catch (e) { out.textContent = e.message; }
    }
    async function loadData() {
      try {
        const [connRes, appsRes] = await Promise.all([
          fetch('/api/agent/connectors').then(r => r.json()).catch(() => ({connectors: []})),
          fetch('/api/apps').then(r => r.json()).catch(() => ({apps: []}))
        ]);
        const conns = connRes.connectors || [];
        const smtp = conns.find(c => c.id === 'smtp');
        const wa = conns.find(c => c.id === 'whatsapp');
        document.getElementById('mail-status').textContent = smtp ? ('SMTP: ' + smtp.status + ' (' + smtp.endpoint + ')') : 'SMTP disponible';
        document.getElementById('wa-status').textContent = wa ? ('WhatsApp: ' + wa.status + ' (' + wa.endpoint + ')') : 'WhatsApp no configurat';
        const apps = (appsRes.apps || []).map(a =>
          '<div class="item"><strong>' + esc(a.name) + '</strong> <code>' + esc(a.namespace) + '</code> (' + esc(a.pods_running) + '/' + esc(a.pods_total) + ' pods)' +
          (a.app_url ? ' — <a href="' + esc(a.app_url) + '" target="_blank" style="color:#f59e0b">Obrir</a>' : '') + '</div>'
        );
        document.getElementById('installed-apps-feed').innerHTML = apps.join('') || 'Cap app pluggable instal·lada encara (Mediateca/Subscripcions opcionals).';
      } catch (_) {}
    }
    loadData();
  </script>
</body>
</html>
"#
}
