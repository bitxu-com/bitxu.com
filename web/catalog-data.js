window.BITXU_CATALOG = {
  packs: [
    {
      id: "pack-llar",
      name: {
        ca: "Pack Llar (Llar Sobirana)",
        es: "Pack Llar (Hogar Soberano)",
        en: "Home Pack (Sovereign Home)"
      },
      tagline: {
        ca: "Substitueix iCloud, Google Photos, Spotify i 1Password des del teu saló o VPS.",
        es: "Sustituye iCloud, Google Photos, Spotify y 1Password desde tu salón o VPS.",
        en: "Replace iCloud, Google Photos, Spotify, and 1Password from your living room or VPS."
      },
      profiles: ["home", "vps"],
      identity: "LLDAP + OIDC (~40 MB RAM)",
      specs: "≥ 4 CPU · 2.8 GB RAM · 132 GB disc",
      replaces: ["iCloud / Google One", "Google Photos", "Spotify / Plex", "1Password", "Feedly / Pocket"],
      modules: [
        { id: "immich", name: "Bitxu Memòria (Immich)" },
        { id: "jellyfin", name: "Bitxu Cine (Jellyfin)" },
        { id: "navidrome", name: "Bitxu Música (Navidrome)" },
        { id: "vaultwarden", name: "Bitxu Vault (Vaultwarden)" },
        { id: "kiosko", name: "Bitxu Kiosko (FreshRSS + Wallabag)" },
        { id: "patron-core", name: "Agent Familiar (Patron + MCP)" }
      ]
    },
    {
      id: "pack-pime",
      name: {
        ca: "Pack Professional / Pime (Empresa Sobirana)",
        es: "Pack Profesional / Pyme (Empresa Soberana)",
        en: "Professional / SMB Pack (Sovereign Business)"
      },
      tagline: {
        ca: "Tota l'oficina digital de la teva empresa en un VPS de 20 €/mes o servidor propi.",
        es: "Toda la oficina digital de tu empresa en un VPS de 20 €/mes o servidor propio.",
        en: "Your entire company office on a €20/mo VPS or on-prem server."
      },
      profiles: ["vps", "managed"],
      identity: "Authentik SSO (OIDC / SAML / MFA)",
      specs: "≥ 4 CPU · 6 GB RAM · 102 GB disc",
      replaces: ["Google Workspace", "Microsoft 365", "Okta / Auth0", "Zapier / Make", "Notion / HubSpot"],
      modules: [
        { id: "authentik", name: "Bitxu ID Enterprise (Authentik)" },
        { id: "stalwart-mail", name: "Bitxu Mail (Stalwart Mail Server)" },
        { id: "nextcloud-office", name: "Bitxu Drive & Office (Nextcloud + Collabora)" },
        { id: "vaultwarden", name: "Bitxu Vault (Vaultwarden)" },
        { id: "n8n", name: "Bitxu Automatitzacions (n8n)" },
        { id: "patron-core", name: "Bitxu Core (Patron + MCP)" },
        { id: "llull-search", name: "Llull Cerca Documental" }
      ]
    },
    {
      id: "pack-arquitectura",
      name: {
        ca: "Pack Arquitectura / Custom (Núvol Híbrid)",
        es: "Pack Arquitectura / Custom (Nube Híbrida)",
        en: "Architecture / Custom Pack (Hybrid Mesh)"
      },
      tagline: {
        ca: "Combina Casa, VPS propi i *.is.bitxu.com amb zero dependències i Sync Log.",
        es: "Combina Casa, VPS propio y *.is.bitxu.com con cero dependencias y Sync Log.",
        en: "Combine Home, your own VPS, and *.is.bitxu.com with zero lock-in."
      },
      profiles: ["home", "vps", "managed"],
      identity: "OIDC Federat + Break-glass local",
      specs: "≥ 1 CPU · 512 MB RAM · 8 GB disc",
      replaces: ["VPN corporativa", "Núvol monolític sense control local"],
      modules: [
        { id: "wireguard-mesh", name: "Bitxu Mesh (WireGuard Federation)" },
        { id: "patron-core", name: "Patron Sync Gateway" },
        { id: "vaultwarden", name: "Bitxu Vault (Vaultwarden)" }
      ]
    }
  ],
  replacements: [
    { area: { ca: "Identitat i Accés", es: "Identidad y Acceso", en: "Identity & Access" }, bigtech: "Okta, Auth0, Google Sign-In", bitxu: "bitXu ID", oss: "LLDAP + OIDC (4 GB) / Authentik (≥ 8 GB)" },
    { area: { ca: "Arxius i Oficina", es: "Archivos y Oficina", en: "Files & Office" }, bigtech: "Google Drive, Docs, Dropbox, OneDrive", bitxu: "bitXu Drive & Office", oss: "Nextcloud + Collabora Online" },
    { area: { ca: "Fotos i Vídeos", es: "Fotos y Vídeos", en: "Photos & Videos" }, bigtech: "Google Photos, iCloud Photos", bitxu: "bitXu Memòria", oss: "Immich" },
    { area: { ca: "Cine, Sèries i Música", es: "Cine, Series y Música", en: "Movies & Music" }, bigtech: "Netflix / Spotify / Plex", bitxu: "bitXu Media", oss: "Jellyfin + Navidrome" },
    { area: { ca: "Correu Propi", es: "Correo Propio", en: "Custom Email" }, bigtech: "Google Workspace (Gmail), M365", bitxu: "bitXu Mail", oss: "Stalwart Mail Server (Rust)" },
    { area: { ca: "Subscripcions i Lectura", es: "Suscripciones y Lectura", en: "Subscriptions & Reading" }, bigtech: "Feedly, Pocket, YouTube feed", bitxu: "bitXu Kiosko", oss: "FreshRSS + yt-dlp + Wallabag" },
    { area: { ca: "Contrasenyes i 2FA", es: "Contraseñas y 2FA", en: "Passwords & 2FA" }, bigtech: "1Password, LastPass, Dashlane", bitxu: "bitXu Vault", oss: "Vaultwarden" },
    { area: { ca: "Automatització, CRM i IA", es: "Automatización, CRM e IA", en: "Automation, CRM & AI" }, bigtech: "Zapier, Make, Notion, ChatGPT Memory", bitxu: "bitXu Core + MCP + Llull", oss: "n8n + Patron + Llull + 0-Retention LLM" }
  ],
  topologies: {
    home: {
      domain: "*.bitxu.home",
      ble: true,
      summary: {
        ca: "100% autònom al teu saló o oficina. Cap compte al núvol necessari: endolles la placa ARM64, l'app li passa el Wi-Fi per Bluetooth LE i CoreDNS + bitxu-ca publiquen tot en local.",
        es: "100% autónomo en tu salón u oficina. Sin cuentas en la nube: enchufas la placa ARM64, la app le pasa el Wi-Fi por Bluetooth LE y CoreDNS + bitxu-ca publican todo en local.",
        en: "100% standalone at home or office. No cloud account needed: plug in the ARM64 node, transfer Wi-Fi via Bluetooth LE, and CoreDNS + bitxu-ca serve local HTTPS."
      },
      steps: [
        "Controlador + Nodes Apilables ARM64",
        "Bluetooth LE + CoreDNS (*.bitxu.home)",
        "0 dependències externes"
      ]
    },
    vps: {
      domain: "*.empresa.cat",
      ble: false,
      summary: {
        ca: "El mateix pla de control corre en un VPS (Hetzner, Contabo, AWS o bare-metal). Sense Bluetooth, amb domini propi i Let's Encrypt en 3 minuts.",
        es: "El mismo plano de control corre en un VPS (Hetzner, Contabo, AWS o bare-metal). Sin Bluetooth, con dominio propio y Let's Encrypt en 3 minutos.",
        en: "The exact same control plane runs on any VPS (Hetzner, Contabo, AWS, bare-metal). Zero Bluetooth, custom domain, and Let's Encrypt in 3 minutes."
      },
      steps: [
        "VPS Linux amd64 / arm64 (Cloud-Init)",
        "Traefik + cert-manager (*.empresa.cat)",
        "Autonomous Ready sense caixa a casa"
      ]
    },
    hybrid: {
      domain: "Casa ↔ VPS / *.is.bitxu.com",
      ble: true,
      summary: {
        ca: "Federa opcionalment Casa amb el teu propi VPS o amb *.is.bitxu.com per túnel sortint WireGuard. Cada microapp té un únic Mestre d'Entitat i pots despublicar amb PeerPurge quan vulguis.",
        es: "Federa opcionalmente Casa con tu propio VPS o con *.is.bitxu.com por túnel saliente WireGuard. Cada microapp tiene un único Maestro y puedes despublicar con PeerPurge cuando quieras.",
        en: "Optionally federate Home with your own VPS or *.is.bitxu.com via outbound WireGuard. Each microapp keeps a single writer master and revokes cleanly via PeerPurge."
      },
      steps: [
        "Túnel WireGuard sortint (0 ports oberts)",
        "Sync Log Single-Writer + TunnelProxy",
        "Backup Zero-Knowledge xifrat en origen"
      ]
    }
  }
};
