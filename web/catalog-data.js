window.BITXU_CATALOG = {
  packs: [
    {
      id: "pack-llar",
      name: {
        ca: "Pack Llar (Llar Sobirana)",
        es: "Pack Hogar (Hogar Soberano)",
        en: "Home Pack (Sovereign Home)"
      },
      tagline: {
        ca: "Substitueix iCloud, Google Photos, Spotify i 1Password des del teu saló o VPS.",
        es: "Sustituye iCloud, Google Photos, Spotify y 1Password desde tu salón o VPS.",
        en: "Replace iCloud, Google Photos, Spotify, and 1Password from your living room or VPS."
      },
      profiles: ["home", "vps"],
      identity: {
        ca: "LLDAP + OIDC (~40 MB RAM)",
        es: "LLDAP + OIDC (~40 MB RAM)",
        en: "LLDAP + OIDC (~40 MB RAM)"
      },
      specs: {
        ca: "≥ 4 CPU · 2.8 GB RAM · 132 GB disc",
        es: "≥ 4 CPU · 2.8 GB RAM · 132 GB disco",
        en: "≥ 4 CPU · 2.8 GB RAM · 132 GB disk"
      },
      modules: [
        { id: "immich", name: { ca: "Bitxu Memòria (Immich)", es: "Bitxu Memoria (Immich)", en: "Bitxu Memory (Immich)" } },
        { id: "jellyfin", name: { ca: "Bitxu Cine (Jellyfin)", es: "Bitxu Cine (Jellyfin)", en: "Bitxu Cinema (Jellyfin)" } },
        { id: "navidrome", name: { ca: "Bitxu Música (Navidrome)", es: "Bitxu Música (Navidrome)", en: "Bitxu Music (Navidrome)" } },
        { id: "vaultwarden", name: { ca: "Bitxu Vault (Vaultwarden)", es: "Bitxu Vault (Vaultwarden)", en: "Bitxu Vault (Vaultwarden)" } },
        { id: "kiosko", name: { ca: "Bitxu Kiosko (FreshRSS + Wallabag)", es: "Bitxu Kiosco (FreshRSS + Wallabag)", en: "Bitxu Newsstand (FreshRSS + Wallabag)" } },
        { id: "patron-core", name: { ca: "Agent Familiar (Patron + MCP)", es: "Agente Familiar (Patron + MCP)", en: "Family Agent (Patron + MCP)" } }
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
      identity: {
        ca: "Authentik SSO (OIDC / SAML / MFA)",
        es: "Authentik SSO (OIDC / SAML / MFA)",
        en: "Authentik SSO (OIDC / SAML / MFA)"
      },
      specs: {
        ca: "≥ 4 CPU · 6 GB RAM · 102 GB disc",
        es: "≥ 4 CPU · 6 GB RAM · 102 GB disco",
        en: "≥ 4 CPU · 6 GB RAM · 102 GB disk"
      },
      modules: [
        { id: "authentik", name: { ca: "Bitxu ID Enterprise (Authentik)", es: "Bitxu ID Enterprise (Authentik)", en: "Bitxu ID Enterprise (Authentik)" } },
        { id: "stalwart-mail", name: { ca: "Bitxu Mail (Stalwart Mail Server)", es: "Bitxu Mail (Stalwart Mail Server)", en: "Bitxu Mail (Stalwart Mail Server)" } },
        { id: "nextcloud-office", name: { ca: "Bitxu Drive & Office (Nextcloud + Collabora)", es: "Bitxu Drive & Office (Nextcloud + Collabora)", en: "Bitxu Drive & Office (Nextcloud + Collabora)" } },
        { id: "vaultwarden", name: { ca: "Bitxu Vault (Vaultwarden)", es: "Bitxu Vault (Vaultwarden)", en: "Bitxu Vault (Vaultwarden)" } },
        { id: "n8n", name: { ca: "Bitxu Automatitzacions (n8n)", es: "Bitxu Automatizaciones (n8n)", en: "Bitxu Workflows (n8n)" } },
        { id: "patron-core", name: { ca: "Bitxu Core (Patron + MCP)", es: "Bitxu Core (Patron + MCP)", en: "Bitxu Core (Patron + MCP)" } },
        { id: "llull-search", name: { ca: "Llull Cerca Documental", es: "Llull Búsqueda Documental", en: "Llull Document Search" } }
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
      identity: {
        ca: "OIDC Federat + Accés local d'emergència",
        es: "OIDC Federado + Acceso local de emergencia",
        en: "Federated OIDC + Local Break-Glass Admin"
      },
      specs: {
        ca: "≥ 1 CPU · 512 MB RAM · 8 GB disc",
        es: "≥ 1 CPU · 512 MB RAM · 8 GB disco",
        en: "≥ 1 CPU · 512 MB RAM · 8 GB disk"
      },
      modules: [
        { id: "wireguard-mesh", name: { ca: "Bitxu Mesh (WireGuard Federation)", es: "Bitxu Mesh (WireGuard Federation)", en: "Bitxu Mesh (WireGuard Federation)" } },
        { id: "patron-core", name: { ca: "Patron Sync Gateway", es: "Patron Sync Gateway", en: "Patron Sync Gateway" } },
        { id: "vaultwarden", name: { ca: "Bitxu Vault (Vaultwarden)", es: "Bitxu Vault (Vaultwarden)", en: "Bitxu Vault (Vaultwarden)" } }
      ]
    }
  ],
  replacements: [
    {
      area: { ca: "Identitat i Accés", es: "Identidad y Acceso", en: "Identity & Access" },
      bigtech: "Okta, Auth0, Google Sign-In",
      bitxu: { ca: "bitXu ID", es: "bitXu ID", en: "bitXu ID" },
      oss: "LLDAP + OIDC (4 GB) / Authentik (≥ 8 GB)"
    },
    {
      area: { ca: "Arxius i Oficina", es: "Archivos y Oficina", en: "Files & Office" },
      bigtech: "Google Drive, Docs, Dropbox, OneDrive",
      bitxu: { ca: "bitXu Drive & Office", es: "bitXu Drive & Office", en: "bitXu Drive & Office" },
      oss: "Nextcloud + Collabora Online"
    },
    {
      area: { ca: "Fotos i Vídeos", es: "Fotos y Vídeos", en: "Photos & Videos" },
      bigtech: "Google Photos, iCloud Photos",
      bitxu: { ca: "bitXu Memòria", es: "bitXu Memoria", en: "bitXu Memory" },
      oss: "Immich"
    },
    {
      area: { ca: "Cine, Sèries i Música", es: "Cine, Series y Música", en: "Movies & Music" },
      bigtech: "Netflix / Spotify / Plex",
      bitxu: { ca: "bitXu Media", es: "bitXu Media", en: "bitXu Media" },
      oss: "Jellyfin + Navidrome"
    },
    {
      area: { ca: "Correu Propi", es: "Correo Propio", en: "Custom Email" },
      bigtech: "Google Workspace (Gmail), M365",
      bitxu: { ca: "bitXu Mail", es: "bitXu Mail", en: "bitXu Mail" },
      oss: "Stalwart Mail Server (Rust)"
    },
    {
      area: { ca: "Subscripcions i Lectura", es: "Suscripciones y Lectura", en: "Subscriptions & Reading" },
      bigtech: "Feedly, Pocket, YouTube feed",
      bitxu: { ca: "bitXu Kiosko", es: "bitXu Kiosco", en: "bitXu Newsstand" },
      oss: "FreshRSS + yt-dlp + Wallabag"
    },
    {
      area: { ca: "Contrasenyes i 2FA", es: "Contraseñas y 2FA", en: "Passwords & 2FA" },
      bigtech: "1Password, LastPass, Dashlane",
      bitxu: { ca: "bitXu Vault", es: "bitXu Vault", en: "bitXu Vault" },
      oss: "Vaultwarden"
    },
    {
      area: { ca: "Automatització, CRM i IA", es: "Automatización, CRM e IA", en: "Automation, CRM & AI" },
      bigtech: "Zapier, Make, Notion, ChatGPT Memory",
      bitxu: { ca: "bitXu Core + MCP + Llull", es: "bitXu Core + MCP + Llull", en: "bitXu Core + MCP + Llull" },
      oss: "n8n + Patron + Llull + 0-Retention LLM"
    }
  ],
  topologies: {
    home: {
      domain: { ca: "*.bitxu.home", es: "*.bitxu.home", en: "*.bitxu.home" },
      ble: true,
      summary: {
        ca: "100% autònom al teu saló o oficina. Cap compte al núvol necessari: endolles la placa ARM64, l'app li passa el Wi-Fi per Bluetooth LE i CoreDNS + bitxu-ca publiquen tot en local.",
        es: "100% autónomo en tu salón u oficina. Sin cuentas en la nube: enchufas la placa ARM64, la app le pasa el Wi-Fi por Bluetooth LE y CoreDNS + bitxu-ca publican todo en local.",
        en: "100% standalone at home or office. No cloud account needed: plug in the ARM64 node, transfer Wi-Fi via Bluetooth LE, and CoreDNS + bitxu-ca serve local HTTPS."
      },
      steps: {
        ca: ["Controlador + Nodes Apilables ARM64", "Bluetooth LE + CoreDNS (*.bitxu.home)", "0 dependències externes"],
        es: ["Controlador + Nodos Apilables ARM64", "Bluetooth LE + CoreDNS (*.bitxu.home)", "0 dependencias externas"],
        en: ["Controller + Stackable ARM64 Nodes", "Bluetooth LE + CoreDNS (*.bitxu.home)", "0 external dependencies"]
      }
    },
    vps: {
      domain: { ca: "*.empresa.cat", es: "*.empresa.es", en: "*.company.com" },
      ble: false,
      summary: {
        ca: "El mateix pla de control corre en un VPS (Hetzner, Contabo, AWS o bare-metal). Sense Bluetooth, amb domini propi i Let's Encrypt en 3 minuts.",
        es: "El mismo plano de control corre en un VPS (Hetzner, Contabo, AWS o bare-metal). Sin Bluetooth, con dominio propio y Let's Encrypt en 3 minutos.",
        en: "The exact same control plane runs on any VPS (Hetzner, Contabo, AWS, bare-metal). Zero Bluetooth, custom domain, and Let's Encrypt in 3 minutes."
      },
      steps: {
        ca: ["VPS Linux amd64 / arm64 (Cloud-Init)", "Traefik + cert-manager (*.empresa.cat)", "Autònom sense caixa a casa"],
        es: ["VPS Linux amd64 / arm64 (Cloud-Init)", "Traefik + cert-manager (*.empresa.es)", "Autónomo sin hardware en casa"],
        en: ["Linux VPS amd64 / arm64 (Cloud-Init)", "Traefik + cert-manager (*.company.com)", "Autonomous Ready without home hardware"]
      }
    },
    hybrid: {
      domain: { ca: "Casa ↔ VPS / *.is.bitxu.com", es: "Casa ↔ VPS / *.is.bitxu.com", en: "Home ↔ VPS / *.is.bitxu.com" },
      ble: true,
      summary: {
        ca: "Federa opcionalment Casa amb el teu propi VPS o amb *.is.bitxu.com per túnel sortint WireGuard. Cada microapp té un únic Mestre d'Entitat i pots despublicar amb PeerPurge quan vulguis.",
        es: "Federa opcionalmente Casa con tu propio VPS o con *.is.bitxu.com por túnel saliente WireGuard. Cada microapp tiene un único Maestro y puedes despublicar con PeerPurge cuando quieras.",
        en: "Optionally federate Home with your own VPS or *.is.bitxu.com via outbound WireGuard. Each microapp keeps a single writer master and revokes cleanly via PeerPurge."
      },
      steps: {
        ca: ["Túnel WireGuard sortint (0 ports oberts)", "Sync Log Single-Writer + TunnelProxy", "Backup Zero-Knowledge xifrat en origen"],
        es: ["Túnel WireGuard saliente (0 puertos abiertos)", "Sync Log Single-Writer + TunnelProxy", "Backup Zero-Knowledge cifrado en origen"],
        en: ["Outbound WireGuard Tunnel (0 open ports)", "Single-Writer Sync Log + TunnelProxy", "Client-side Encrypted Zero-Knowledge Backup"]
      }
    }
  }
};
