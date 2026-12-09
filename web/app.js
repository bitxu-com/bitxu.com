(function () {
  const I18N = {
    ca: {
      navTopologies: "Topologies",
      navPacks: "Packs",
      navOss: "Open Source",
      navArch: "Arquitectura",
      langAria: "Idioma",
      eyebrow: "Sobirania Digital Modular · Casa, VPS o Núvol Híbrid",
      h1: "Posem les coses al seu lloc. Desconnectar està a les teves mans.",
      heroSub: "La teva infraestructura privada, modular i governada per intel·ligència artificial. Corre al teu saló sobre hardware apilable, en un VPS propi en 3 minuts o en híbrid sota *.is.bitxu.com. Sense dependències ni lloguers captius.",
      ctaPrimary: "Explorar els 3 Packs",
      ctaSecondary: "Com funciona sota el capó",
      topoTitle: "Un sol pla de control. Tres entorns independents.",
      topoHome: "Només Casa (*.bitxu.home)",
      topoVps: "Només VPS Propi (*.empresa.cat)",
      topoHybrid: "Híbrid Federat (Casa ↔ VPS / Anywhere)",
      probTitle: "Ja no ets propietari de res",
      probLead: "bitXu trenca el lloguer digital sense obligar-te a ser administrador de sistemes.",
      probCards: [
        ["Lloguer permanent", "Pagues cada mes pels teus records, música i documents. Si deixes de pagar, tot desapareix."],
        ["Memòria captiva d'IA", "Els assistents aprenen de tu però el context pertany al fabricant. Si canvies de model, tornes a zero."],
        ["Dependència forçada", "T'obliguen a triar entre aïllar-te o regalar les teves dades. Amb bitXu cada instància és autònoma al 100%."]
      ],
      packsTitle: "3 Packs de Sobirania instal·lables en un clic",
      packsLead: "Cada Pack valida automàticament la CPU, RAM, disc i perfil abans de desplegar.",
      calcTitle: "Calculadora bitXu Cloud: Lloguer per Espai i Cost Estimat per Usuari",
      calcSubtitle: "bitXu Cloud es lloga per capacitat d'espai (GB), sense límits ni llicències per usuari. Calculat exclusivament per a l'entorn bitXu Cloud.",
      calcLabel: "Usuaris estimats",
      calcGbLabel: "Consum estimat per usuari",
      calcBtTitle: "Núvol Big Tech",
      calcBtNote: "20 €/usuari/mes fix (oficina, correu, disc i contrasenyes; pagues per cada persona afegida).",
      calcBxTitle: "bitXu Cloud (lloguer per espai)",
      calcSaveTitle: "Estalvi Estimat amb bitXu Cloud",
      calcPerUserSuffix: "/usuari/mes (estimat)",
      calcBtPerUserSuffix: "/usuari/mes",
      calcTotalPrefix: "Total espai:",
      calcBtTotalPrefix: "Total llicències:",
      calcSavedSuffix: "estalviats",
      calcGbNeededLbl: "Consum estimat total (GB necessaris)",
      calcGbAvailLbl: "Espai contractat a bitXu Cloud",
      calcGbFreeLbl: "Espai lliure restant",
      calcOverheadLbl: "SO/K3s/BD base",
      calcUsablePerUserLbl: "disponibles per usuari",
      calcUsedLbl: "ocupat",
      calcDisclaimer: "Nota important — Només bitXu Cloud: aquests costos corresponen exclusivament al lloguer d'espai i serveis a l'entorn bitXu Cloud. El clúster local no hi està inclòs: si decideixes comprar una màquina o nodes locals per sincronitzar o tenir còpia sobirana a casa/oficina, el cost d'aquest maquinari va a part i no forma part d'aquest càlcul.",
      replTitle: "Què apagues i què encens amb bitXu",
      replLead: "Motors Open Source reals empaquetats com a Mòduls Bitxu amb SSO unificat i namespaces aïllats.",
      replThArea: "Àmbit",
      replThOss: "Motor Open Source",
      compTitle: "Núvol Big Tech vs. Ecosistema bitXu",
      compThDim: "Dimensió",
      compThBt: "Núvol Tradicional (Big Tech)",
      compThBx: "Ecosistema bitXu",
      compRows: [
        ["Propietat de les dades", "Llogades i subjectes a canvis de preu", "100% teves al teu hardware o VPS"],
        ["Privacitat", "Escaneig per perfilat i publicitat", "Zero espies. DNS intern + TLS + xifratge"],
        ["Intel·ligència Artificial", "Memòria captiva; els xats entrenen models", "Proveïdors 0-retention + memòria pròpia MCP"],
        ["Escalabilitat", "Plans mensuals cada cop més cars", "Mòduls apilables o VPS sense lloguer per usuari"],
        ["Accés remot", "Depenent de comptes corporatius", "Autònom o Anywhere federat (*.is.bitxu.com)"]
      ],
      horizonTitle: "L'horitzó: el telèfon essencial",
      horizonCopy: "Quan les teves fotos, correu, automatitzacions i memòria viuen a bitXu, ja no necessites un telèfon ple de distraccions rastrejant-te 24/7. L'últim pas és un dispositiu senzill amb accés directe al teu Agent Sobirà, correu, telèfon, missatgeria i continguts.",
      techTitle: "Sota el capó (enginyeria transparent)",
      techH1: "Arquitectura Agnòstica de Destí",
      techP1: "Pla de control en Rust (bitxu-ctl), orquestració lleugera K3s, Control de Requisits abans de cada actualització, Sync Log Single-Writer per master_instance_id, patron-core + llull-search i perfils LLDAP+OIDC / Authentik.",
      techH2: "Desplegament VPS en 1 comanda",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain empresa.cat --pack pack-pime",
      footer: "bitXu.com — Posem les coses al seu lloc. Desconnectar està a les teves mans.",
      docTitle: "bitXu.com — Sobirania Digital Modular",
      decimalSep: ",",
      moUnit: "€/mes",
      yrUnit: "€/any"
    },
    es: {
      navTopologies: "Topologías",
      navPacks: "Packs",
      navOss: "Open Source",
      navArch: "Arquitectura",
      langAria: "Idioma",
      eyebrow: "Soberanía Digital Modular · Casa, VPS o Nube Híbrida",
      h1: "Ponemos las cosas en su sitio. Desconectar está en tus manos.",
      heroSub: "Tu infraestructura privada, modular y gobernada por inteligencia artificial. Corre en tu salón sobre hardware apilable, en un VPS propio en 3 minutos o en híbrido bajo *.is.bitxu.com. Sin dependencias ni alquileres cautivos.",
      ctaPrimary: "Explorar los 3 Packs",
      ctaSecondary: "Cómo funciona bajo el capó",
      topoTitle: "Un solo plano de control. Tres entornos independientes.",
      topoHome: "Solo Casa (*.bitxu.home)",
      topoVps: "Solo VPS Propio (*.empresa.es)",
      topoHybrid: "Híbrido Federado (Casa ↔ VPS / Anywhere)",
      probTitle: "Ya no eres dueño de nada",
      probLead: "bitXu rompe el alquiler digital sin exigir que seas ingeniero de sistemas.",
      probCards: [
        ["Alquiler permanente", "Pagas cada mes por tus recuerdos, música y documentos. Si dejas de pagar, desaparecen."],
        ["Memoria cautiva de IA", "Los asistentes aprenden de ti pero tu contexto pertenece al fabricante. Si cambias de IA, empiezas de cero."],
        ["Dependencia forzada", "Te obligan a elegir entre aislarte o regalar tus datos. Con bitXu cada instancia es 100% autónoma."]
      ],
      packsTitle: "3 Packs de Soberanía instalables en un clic",
      packsLead: "Cada Pack valida CPU, RAM, disco y perfil de despliegue antes de instalarse.",
      calcTitle: "Calculadora bitXu Cloud: Alquiler por Espacio y Coste Estimado por Usuario",
      calcSubtitle: "bitXu Cloud se alquila por capacidad de espacio (GB), sin licencias por usuario. Calculado exclusivamente para el entorno bitXu Cloud.",
      calcLabel: "Usuarios estimados",
      calcGbLabel: "Consumo estimado por usuario",
      calcBtTitle: "Nube Big Tech",
      calcBtNote: "20 €/usuario/mes fijo (oficina, correo, disco y contraseñas; pagas por cada persona).",
      calcBxTitle: "bitXu Cloud (alquiler por espacio)",
      calcSaveTitle: "Ahorro Estimado con bitXu Cloud",
      calcPerUserSuffix: "/usuario/mes (estimado)",
      calcBtPerUserSuffix: "/usuario/mes",
      calcTotalPrefix: "Total espacio:",
      calcBtTotalPrefix: "Total licencias:",
      calcSavedSuffix: "ahorrados",
      calcGbNeededLbl: "Consumo estimado total (GB necesarios)",
      calcGbAvailLbl: "Espacio contratado en bitXu Cloud",
      calcGbFreeLbl: "Espacio libre restante",
      calcOverheadLbl: "SO/K3s/BD base",
      calcUsablePerUserLbl: "disponibles por usuario",
      calcUsedLbl: "ocupado",
      calcDisclaimer: "Nota importante — Solo bitXu Cloud: estos costes corresponden exclusivamente al alquiler de espacio y servicios en el entorno bitXu Cloud. El clúster local no está incluido: si decides comprar una máquina o nodos locales para sincronizar, el coste de ese hardware es independiente y no está incluido en este cálculo.",
      replTitle: "Qué apagas y qué enciendes con bitXu",
      replLead: "Motores Open Source reales empaquetados como Módulos Bitxu con SSO unificado y namespaces aislados.",
      replThArea: "Ámbito",
      replThOss: "Motor Open Source",
      compTitle: "La Nube Big Tech vs. Ecosistema bitXu",
      compThDim: "Dimensión",
      compThBt: "Nube Tradicional (Big Tech)",
      compThBx: "Ecosistema bitXu",
      compRows: [
        ["Propiedad de los datos", "Alquilados y sujetos a cambios de precio", "100% tuyos en tu hardware o VPS"],
        ["Privacidad", "Escaneo constante para perfilado y publicidad", "Cero espías. DNS interno + TLS + cifrado"],
        ["Inteligencia Artificial", "Memoria cautiva; tus chats entrenan sus modelos", "Proveedores 0-retention + memoria propia MCP"],
        ["Escalabilidad", "Planes mensuales cada vez más caros", "Módulos apilables o VPS sin alquiler por usuario"],
        ["Acceso remoto", "Dependiente de cuentas corporativas", "Autónomo o Anywhere federado (*.is.bitxu.com)"]
      ],
      horizonTitle: "El horizonte: el teléfono esencial",
      horizonCopy: "Cuando tus fotos, correo, automatizaciones y memoria viven en bitXu, ya no necesitas un smartphone rastreándote 24/7. El destino final es un dispositivo esencial con acceso directo a tu Agente Soberano, correo, teléfono, mensajería y contenidos.",
      techTitle: "Bajo el capó (ingeniería transparente)",
      techH1: "Arquitectura Agnóstica de Destino",
      techP1: "Plano de control en Rust (bitxu-ctl), orquestación ligera K3s, Control de Requisitos antes de cada actualización, Sync Log Single-Writer por master_instance_id, patron-core + llull-search y perfiles LLDAP+OIDC / Authentik.",
      techH2: "Despliegue VPS en 1 comando",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain empresa.es --pack pack-pime",
      footer: "bitXu.com — Ponemos las cosas en su sitio. Desconectar está en tus manos.",
      docTitle: "bitXu.com — Soberanía Digital Modular",
      decimalSep: ",",
      moUnit: "€/mes",
      yrUnit: "€/año"
    },
    en: {
      navTopologies: "Topologies",
      navPacks: "Packs",
      navOss: "Open Source",
      navArch: "Architecture",
      langAria: "Language",
      eyebrow: "Modular Digital Sovereignty · Home, VPS or Hybrid Cloud",
      h1: "Put things in their rightful place. Disconnecting is in your hands.",
      heroSub: "Your private, modular infrastructure governed by AI. Run it on stackable home hardware, on your own VPS in 3 minutes, or federated under *.is.bitxu.com. Zero lock-in or mandatory cloud dependencies.",
      ctaPrimary: "Explore the 3 Packs",
      ctaSecondary: "Under the hood",
      topoTitle: "One control plane. Three independent topologies.",
      topoHome: "Home Only (*.bitxu.home)",
      topoVps: "Own VPS Only (*.company.com)",
      topoHybrid: "Federated Hybrid (Home ↔ VPS / Anywhere)",
      probTitle: "You own nothing anymore",
      probLead: "bitXu ends digital rent-seeking without requiring a dedicated sysadmin.",
      probCards: [
        ["Permanent rent", "You pay every month for your photos, music, and docs. Stop paying, and they vanish."],
        ["Captive AI memory", "Assistants learn from you, yet your memory belongs to the vendor. Switch models and start over."],
        ["Forced coupling", "Big Tech forces an all-or-nothing cloud trade-off. Every bitXu instance runs 100% standalone."]
      ],
      packsTitle: "3 Sovereignty Packs in one click",
      packsLead: "Every Pack checks aggregate CPU, RAM, storage, and profile constraints before installation.",
      calcTitle: "bitXu Cloud Calculator: Storage-Based Rental & Estimated Cost per User",
      calcSubtitle: "bitXu Cloud is rented strictly by storage space (GB) with unlimited users. Calculated exclusively for the bitXu Cloud environment.",
      calcLabel: "Estimated users",
      calcGbLabel: "Estimated consumption per user",
      calcBtTitle: "Big Tech Cloud",
      calcBtNote: "Fixed €20/user/mo (office, email, drive & passwords; billed per seat).",
      calcBxTitle: "bitXu Cloud (rented by space)",
      calcSaveTitle: "Estimated Savings with bitXu Cloud",
      calcPerUserSuffix: "/user/mo (est.)",
      calcBtPerUserSuffix: "/user/mo",
      calcTotalPrefix: "Total space:",
      calcBtTotalPrefix: "Total seats:",
      calcSavedSuffix: "saved",
      calcGbNeededLbl: "Total estimated consumption (required GB)",
      calcGbAvailLbl: "Space rented on bitXu Cloud",
      calcGbFreeLbl: "Free space remaining",
      calcOverheadLbl: "OS/K3s/DB base",
      calcUsablePerUserLbl: "usable per user",
      calcUsedLbl: "used",
      calcDisclaimer: "Important notice — bitXu Cloud only: these costs cover storage capacity and services inside the bitXu Cloud environment only. Your local cluster is NOT included: if you buy local hardware or nodes to sync data at home/office, that hardware cost is separate and not part of this estimate.",
      replTitle: "What you turn off vs. what you turn on",
      replLead: "Real Open Source engines packaged as isolated Bitxu Modules with unified SSO.",
      replThArea: "Domain",
      replThOss: "Open Source Engine",
      compTitle: "Big Tech Cloud vs. bitXu Ecosystem",
      compThDim: "Dimension",
      compThBt: "Traditional Cloud (Big Tech)",
      compThBx: "bitXu Ecosystem",
      compRows: [
        ["Data ownership", "Rented and subject to price hikes", "100% yours on your own hardware or VPS"],
        ["Privacy", "Continuous scanning for profiling and ads", "Zero trackers. Internal DNS + TLS + encryption"],
        ["Artificial Intelligence", "Captive memory; chats train vendor models", "0-retention providers + your own MCP memory"],
        ["Scalability", "Increasing per-seat monthly subscriptions", "Stackable modules or VPS with zero per-seat fees"],
        ["Remote access", "Locked into vendor cloud accounts", "Standalone or federated Anywhere (*.is.bitxu.com)"]
      ],
      horizonTitle: "The horizon: the essential phone",
      horizonCopy: "Once your files, email, workflows, and AI memory live in bitXu, you no longer need a distracting tracker in your pocket. Keep only what matters: your Sovereign Agent, mail, voice calls, messaging, and personal media.",
      techTitle: "Under the hood (open architecture)",
      techH1: "Target-Agnostic Architecture",
      techP1: "Rust control plane (bitxu-ctl), lightweight K3s orchestration, pre-upgrade Hardware Gate, Single-Writer Sync Log per master_instance_id, patron-core + llull-search, and LLDAP+OIDC / Authentik profiles.",
      techH2: "1-command VPS bootstrap",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain company.com --pack pack-pime",
      footer: "bitXu.com — Put things in their rightful place. Disconnecting is in your hands.",
      docTitle: "bitXu.com — Modular Digital Sovereignty",
      decimalSep: ".",
      moUnit: "€/mo",
      yrUnit: "€/yr"
    }
  };

  const STORAGE_KEY = "bitxu_lang";
  const SUPPORTED_LANGS = ["ca", "es", "en"];

  function normalizeLang(raw) {
    if (typeof raw !== "string") return null;
    const base = raw.trim().toLowerCase().split(/[-_]/)[0];
    return SUPPORTED_LANGS.includes(base) ? base : null;
  }

  function readStoredLang() {
    try {
      return normalizeLang(window.localStorage.getItem(STORAGE_KEY));
    } catch (_err) {
      return null;
    }
  }

  function saveLang(code) {
    try {
      window.localStorage.setItem(STORAGE_KEY, code);
    } catch (_err) {
      // Ignorem errors d'accés al storage (ex. navegació privada estricta)
    }
  }

  function detectBrowserLang() {
    const candidates = [];
    if (typeof navigator !== "undefined") {
      if (Array.isArray(navigator.languages)) {
        candidates.push(...navigator.languages);
      }
      if (navigator.language) candidates.push(navigator.language);
      if (navigator.userLanguage) candidates.push(navigator.userLanguage);
    }
    for (const candidate of candidates) {
      const normalized = normalizeLang(candidate);
      if (normalized) return normalized;
    }
    return "en";
  }

  function resolveInitialLang() {
    const stored = readStoredLang();
    if (stored) return stored;
    const detected = detectBrowserLang();
    saveLang(detected);
    return detected;
  }

  let lang = resolveInitialLang();
  let topo = "home";

  function setText(id, val) {
    const el = document.getElementById(id);
    if (el) el.textContent = val;
  }

  function render() {
    const t = I18N[lang];
    document.documentElement.lang = lang;
    document.title = t.docTitle;
    setText("t-nav-topologies", t.navTopologies);
    setText("t-nav-packs", t.navPacks);
    setText("t-nav-oss", t.navOss);
    setText("t-nav-arch", t.navArch);
    const langSwitchEl = document.getElementById("lang-switch");
    if (langSwitchEl && langSwitchEl.setAttribute) {
      langSwitchEl.setAttribute("aria-label", t.langAria);
    }
    setText("t-eyebrow", t.eyebrow);
    setText("t-h1", t.h1);
    setText("t-hero-sub", t.heroSub);
    setText("t-cta-primary", t.ctaPrimary);
    setText("t-cta-secondary", t.ctaSecondary);
    setText("t-topo-title", t.topoTitle);
    setText("btn-topo-home", t.topoHome);
    setText("btn-topo-vps", t.topoVps);
    setText("btn-topo-hybrid", t.topoHybrid);
    setText("t-prob-title", t.probTitle);
    setText("t-prob-lead", t.probLead);
    t.probCards.forEach((pair, idx) => {
      setText("prob-h-" + idx, pair[0]);
      setText("prob-p-" + idx, pair[1]);
    });
    setText("t-packs-title", t.packsTitle);
    setText("t-packs-lead", t.packsLead);
    setText("t-calc-title", t.calcTitle);
    setText("t-calc-subtitle", t.calcSubtitle);
    setText("t-calc-label", t.calcLabel);
    setText("t-calc-gb-label", t.calcGbLabel);
    setText("t-calc-bt-title", t.calcBtTitle);
    setText("t-calc-bt-note", t.calcBtNote);
    setText("t-calc-bx-title", t.calcBxTitle);
    setText("t-calc-save-title", t.calcSaveTitle);
    setText("t-calc-gb-needed-lbl", t.calcGbNeededLbl);
    setText("t-calc-gb-avail-lbl", t.calcGbAvailLbl);
    setText("t-calc-gb-free-lbl", t.calcGbFreeLbl);
    setText("t-calc-disclaimer", t.calcDisclaimer);
    setText("t-repl-title", t.replTitle);
    setText("t-repl-lead", t.replLead);
    setText("t-repl-th-area", t.replThArea);
    setText("t-repl-th-oss", t.replThOss);
    setText("t-comp-title", t.compTitle);
    setText("t-comp-th-dim", t.compThDim);
    setText("t-comp-th-bt", t.compThBt);
    setText("t-comp-th-bx", t.compThBx);
    setText("t-horizon-title", t.horizonTitle);
    setText("t-horizon-copy", t.horizonCopy);
    setText("t-tech-title", t.techTitle);
    setText("t-tech-h1", t.techH1);
    setText("t-tech-p1", t.techP1);
    setText("t-tech-h2", t.techH2);
    setText("t-tech-cmd", t.techCmd);
    setText("t-footer", t.footer);

    document.querySelectorAll(".lang-switch button").forEach((b) => {
      b.classList.toggle("active", b.dataset.lang === lang);
    });
    ["home", "vps", "hybrid"].forEach((k) => {
      const btn = document.getElementById("btn-topo-" + k);
      if (btn) btn.classList.toggle("active", k === topo);
    });

    const td = window.BITXU_CATALOG.topologies[topo];
    setText("topo-domain", td.domain[lang]);
    setText("topo-ble", td.ble ? "BLE: ON" : "BLE: OFF");
    setText("topo-summary", td.summary[lang]);
    document.getElementById("topo-steps").innerHTML = td.steps[lang]
      .map((s) => '<span class="chip ok">' + s + "</span>")
      .join("");

    document.getElementById("packs-grid").innerHTML = window.BITXU_CATALOG.packs
      .map(
        (p) =>
          '<article class="card">' +
          '<div class="chip-row" style="margin-top:0;margin-bottom:10px;">' +
          p.profiles.map((pr) => '<span class="chip">' + pr + "</span>").join("") +
          '<span class="chip ok">' + p.identity[lang] + "</span>" +
          "</div>" +
          "<h3>" + p.name[lang] + "</h3>" +
          "<p>" + p.tagline[lang] + "</p>" +
          '<ul class="pack-list">' +
          p.modules.map((m) => "<li><strong>" + m.name[lang] + "</strong></li>").join("") +
          "</ul>" +
          '<div class="chip-row"><span class="chip">' + p.specs[lang] + "</span></div>" +
          "</article>"
      )
      .join("");

    document.getElementById("repl-tbody").innerHTML = window.BITXU_CATALOG.replacements
      .map(
        (r) =>
          "<tr>" +
          "<td><strong>" + r.area[lang] + "</strong></td>" +
          "<td>" + r.bigtech + "</td>" +
          "<td><strong>" + r.bitxu[lang] + "</strong></td>" +
          "<td><code>" + r.oss + "</code></td>" +
          "</tr>"
      )
      .join("");

    document.getElementById("comp-tbody").innerHTML = t.compRows
      .map(
        (row) =>
          "<tr>" +
          "<td>" + row[0] + "</td>" +
          "<td>" + row[1] + "</td>" +
          "<td><strong>" + row[2] + "</strong></td>" +
          "</tr>"
      )
      .join("");

    updateCalc();
  }

  const SYSTEM_OVERHEAD_GB = 40;
  const BIGTECH_PER_USER = 20;

  function selectSpacePlan(neededGb) {
    if (neededGb <= 250) {
      return { name: "bitXu Cloud 250 GB", capacityGb: 250, price: 19 };
    }
    if (neededGb <= 500) {
      return { name: "bitXu Cloud 500 GB", capacityGb: 500, price: 29 };
    }
    if (neededGb <= 1000) {
      return { name: "bitXu Cloud 1 TB", capacityGb: 1000, price: 45 };
    }
    if (neededGb <= 2000) {
      return { name: "bitXu Cloud 2 TB", capacityGb: 2000, price: 75 };
    }
    if (neededGb <= 4000) {
      return { name: "bitXu Cloud 4 TB", capacityGb: 4000, price: 130 };
    }
    const extraTb = Math.ceil((neededGb - 4000) / 1000);
    return {
      name: "bitXu Cloud " + (4 + extraTb) + " TB",
      capacityGb: 4000 + extraTb * 1000,
      price: 130 + extraTb * 28,
    };
  }

  function fmtEur(value, sep) {
    return value.toFixed(2).replace(".", sep) + " €";
  }

  function fmtEurCompact(value, sep) {
    const fixed = Number.isInteger(value) ? String(value) : value.toFixed(2).replace(".", sep);
    return fixed + " €";
  }

  function updateCalc() {
    const t = I18N[lang];
    const sep = t.decimalSep || ",";
    const seats = Number(document.getElementById("seats-slider").value || 10);
    const gbPerUser = Number(document.getElementById("gb-slider").value || 50);
    setText("seats-val", seats);
    setText("gb-val", gbPerUser);

    const neededGb = SYSTEM_OVERHEAD_GB + seats * gbPerUser;
    const plan = selectSpacePlan(neededGb);
    const availableGb = plan.capacityGb;
    const availablePerUserGb = Math.max(0, Math.floor((availableGb - SYSTEM_OVERHEAD_GB) / seats));
    const freeGb = availableGb - neededGb;
    const usedPct = Math.min(100, Math.round((neededGb / availableGb) * 100));

    const bitxuMonthly = plan.price;
    const bitxuPerUser = bitxuMonthly / seats;
    const bitxuYearly = bitxuMonthly * 12;

    const bigtechPerUser = BIGTECH_PER_USER;
    const bigtechMonthly = seats * BIGTECH_PER_USER;
    const bigtechYearly = bigtechMonthly * 12;

    const savedMonthly = Math.max(0, bigtechMonthly - bitxuMonthly);
    const savedYearly = savedMonthly * 12;
    const savedPerUser = Math.max(0, bigtechPerUser - bitxuPerUser);
    const savedPct = bigtechMonthly > 0 ? Math.round((savedMonthly / bigtechMonthly) * 100) : 0;

    const moUnitShort = t.moUnit.replace("€", "");
    const yrUnitShort = t.yrUnit.replace("€", "");

    setText("calc-bt-user", fmtEur(bigtechPerUser, sep) + t.calcBtPerUserSuffix);
    setText(
      "calc-bt-total",
      t.calcBtTotalPrefix + " " + fmtEurCompact(bigtechMonthly, sep) + moUnitShort + " (" + fmtEurCompact(bigtechYearly, sep) + yrUnitShort + ")"
    );

    setText("calc-bx-user", fmtEur(bitxuPerUser, sep) + t.calcPerUserSuffix);
    setText(
      "calc-bx-total",
      t.calcTotalPrefix + " " + fmtEurCompact(bitxuMonthly, sep) + moUnitShort + " (" + fmtEurCompact(bitxuYearly, sep) + yrUnitShort + ")"
    );
    setText(
      "calc-bx-breakdown",
      plan.name + " · ~" + availablePerUserGb + " GB " + t.calcUsablePerUserLbl
    );

    setText("calc-save-pct", "-" + savedPct + "%");
    setText("calc-save-user", fmtEur(savedPerUser, sep) + t.calcPerUserSuffix);
    setText("calc-save-month", fmtEurCompact(savedMonthly, sep) + moUnitShort + " " + t.calcSavedSuffix);
    setText("calc-save-year", fmtEurCompact(savedYearly, sep) + yrUnitShort + " " + t.calcSavedSuffix);

    setText("calc-gb-needed", neededGb + " GB");
    setText(
      "calc-gb-formula",
      SYSTEM_OVERHEAD_GB + " GB (" + t.calcOverheadLbl + ") + " + seats + " × " + gbPerUser + " GB"
    );
    setText("calc-gb-available", availableGb + " GB");
    setText(
      "calc-gb-avail-detail",
      plan.name + " (~" + availablePerUserGb + " GB " + t.calcUsablePerUserLbl + ")"
    );
    setText("calc-gb-free", freeGb + " GB");
    setText("calc-gb-pct", usedPct + "% " + t.calcUsedLbl);
    const fill = document.getElementById("calc-gb-bar-fill");
    if (fill) fill.style.width = usedPct + "%";
  }

  window.addEventListener("DOMContentLoaded", () => {
    document.querySelectorAll(".lang-switch button").forEach((b) => {
      b.addEventListener("click", () => {
        const next = normalizeLang(b.dataset.lang);
        if (!next) return;
        lang = next;
        saveLang(lang);
        render();
      });
    });
    ["home", "vps", "hybrid"].forEach((k) => {
      document.getElementById("btn-topo-" + k).addEventListener("click", () => {
        topo = k;
        render();
      });
    });
    document.getElementById("seats-slider").addEventListener("input", updateCalc);
    document.getElementById("gb-slider").addEventListener("input", updateCalc);
    render();
  });
})();
