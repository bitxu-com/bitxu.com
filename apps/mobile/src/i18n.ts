export type Locale = 'ca' | 'es' | 'en';

export interface Dictionary {
  appTagline: string;
  checkingWifiTitle: string;
  checkingWifiDesc: string;
  scanningBleTitle: string;
  scanningBleDesc: string;
  noServerFoundBtn: string;
  bleControllersTitle: string;
  bleControllerBadge: string;
  selectControllerHint: string;
  retryScan: string;
  backToScan: string;
  onboardingBoardTitle: string;
  onboardingBoardSubtitle: string;
  currentWifiBadge: string;
  useCurrentWifi: string;
  wifiSsidLabel: string;
  wifiSsidPlaceholder: string;
  wifiPasswordLabel: string;
  wifiPasswordPlaceholder: string;
  showPassword: string;
  hidePassword: string;
  sendWifiBleBtn: string;
  waitingTitle: string;
  waitingSubtitle: string;
  stepSendBle: string;
  stepBleAck: string;
  stepServerBoot: string;
  stepWifiDetect: string;
  wifiConnectedBadge: string;
  postSetupTitle: string;
  postSetupSubtitle: string;
  serverNameLabel: string;
  localDomainLabel: string;
  adminUserLabel: string;
  adminEmailLabel: string;
  adminPassLabel: string;
  finishSetupBtn: string;
  errorTitle: string;
  errorBleTimeout: string;
  errorWifiVerifyTimeout: string;
  errorNoBleController: string;
  simulatorAdvancedToggle: string;
  bleModeVirtual: string;
  bleModeNative: string;
  bleBrokerUrlLabel: string;
  controllerUrlLabel: string;
  resetDemoBtn: string;
  tabOverview: string;
  tabNodes: string;
  tabUsers: string;
  tabSovereignty: string;
  clusterHealthy: string;
  clusterDegraded: string;
  cpuLabel: string;
  ramLabel: string;
  diskLabel: string;
  nodesLabel: string;
  modulesLabel: string;
  runHealthCheck: string;
  reconfigureOnboarding: string;
  approveAndInstall: string;
  nodeHealthCheck: string;
  shutdownNode: string;
  pendingApproval: string;
  setupWizardLink: string;
  createUserTitle: string;
  createUserBtn: string;
  deleteBtn: string;
  dnsRecordsTitle: string;
  auditChainTitle: string;
  auditChainIntact: string;
  peersTitle: string;
  standaloneMode: string;
  tabAi: string;
  phoneModeBtn: string;
  exitPhoneBtn: string;
  authRequiredTitle: string;
  loginBtn: string;
  usernameLabel: string;
  passwordLabel: string;
  logoutBtn: string;
  localCaTitle: string;
  caFingerprintLabel: string;
  downloadCaLabel: string;
  llmGatewayTitle: string;
  addLlmBtn: string;
  providerNameLabel: string;
  modelLabel: string;
  endpointLabel: string;
  apiKeyLabel: string;
  connectorsTitle: string;
  testConnectorBtn: string;
  askAgentTitle: string;
  askAgentPlaceholder: string;
  sendAgentBtn: string;
  voiceTurnBtn: string;
  phoneAgentTab: string;
  phoneMailTab: string;
  phoneMsgTab: string;
  phoneMediaTab: string;
  downloadFeedBtn: string;
}

const strings: Record<Locale, Dictionary> = {
  ca: {
    appTagline: 'Sobirania digital sense fricció',
    checkingWifiTitle: 'Cercant el servidor a la teva Wi-Fi...',
    checkingWifiDesc: 'Comprovem si ja tens un controlador Bitxu actiu a la xarxa local.',
    scanningBleTitle: 'Cap servidor a la Wi-Fi · Cerca per Bluetooth',
    scanningBleDesc: 'Apropa el mòbil al servidor Bitxu endollat per configurar-ne la Wi-Fi inicial.',
    noServerFoundBtn: 'Torna a cercar Wi-Fi i Bluetooth',
    bleControllersTitle: 'Servidors detectats per Bluetooth',
    bleControllerBadge: 'Mode inicialització BLE',
    selectControllerHint: 'Toca un servidor per introduir la Wi-Fi de casa o oficina.',
    retryScan: 'Escanejar de nou',
    backToScan: 'Tornar a l’escaneig',
    onboardingBoardTitle: 'Inicialització del servidor',
    onboardingBoardSubtitle: 'Envia la configuració Wi-Fi per Bluetooth; el servidor rearrancarà i entrarà a la teva xarxa.',
    currentWifiBadge: 'Wi-Fi connectada al mòbil',
    useCurrentWifi: 'Usar la Wi-Fi actual',
    wifiSsidLabel: 'Nom de la xarxa Wi-Fi (SSID)',
    wifiSsidPlaceholder: 'Ex: CasaBitxu-5G',
    wifiPasswordLabel: 'Contrasenya Wi-Fi',
    wifiPasswordPlaceholder: 'Introdueix la clau Wi-Fi',
    showPassword: 'Mostra',
    hidePassword: 'Amaga',
    sendWifiBleBtn: 'Enviar Wi-Fi per Bluetooth i iniciar',
    waitingTitle: 'Configurant el servidor...',
    waitingSubtitle: 'No tanquis aquesta pantalla. Estem transferint la Wi-Fi per Bluetooth i esperant que el servidor reaparegui a la xarxa.',
    stepSendBle: 'Enviant credencials Wi-Fi i token efímer per Bluetooth',
    stepBleAck: 'Confirmació Bluetooth rebuda del servidor',
    stepServerBoot: 'Servidor reiniciant la Wi-Fi i arrencant Kubernetes (K3s)',
    stepWifiDetect: 'Esperant resposta del servidor dins la xarxa Wi-Fi',
    wifiConnectedBadge: 'Connectat correctament via Wi-Fi',
    postSetupTitle: 'Ajustos finals del servidor',
    postSetupSubtitle: 'El servidor ja és visible a la Wi-Fi. Defineix el nom del bloc i el compte d’administració.',
    serverNameLabel: 'Nom del servidor',
    localDomainLabel: 'Domini intern DNS',
    adminUserLabel: 'Usuari administrador',
    adminEmailLabel: 'Correu administrador',
    adminPassLabel: 'Contrasenya d’administració (mín. 6 caràcters)',
    finishSetupBtn: 'Desar i obrir el tauler',
    errorTitle: 'No s’ha pogut completar la connexió',
    errorBleTimeout: 'El servidor no ha confirmat les credencials per Bluetooth.',
    errorWifiVerifyTimeout: 'El servidor no ha respost a la xarxa Wi-Fi després del reinici. Revisa la clau Wi-Fi i torna-ho a provar.',
    errorNoBleController: 'No s’ha trobat cap controlador Bitxu per Bluetooth. Assegura’t que està endollat i a prop.',
    simulatorAdvancedToggle: 'Mode simulador i adreces avançades',
    bleModeVirtual: 'Simulador VirtualBLE (HTTP)',
    bleModeNative: 'Bluetooth natiu (BLE-PLX)',
    bleBrokerUrlLabel: 'URL del Broker VirtualBLE',
    controllerUrlLabel: 'URL Wi-Fi del Controlador',
    resetDemoBtn: 'Reiniciar demo a estat de fàbrica',
    tabOverview: 'Resum',
    tabNodes: 'Nodes',
    tabUsers: 'Usuaris',
    tabSovereignty: 'Sobirania',
    clusterHealthy: 'Clúster saludable',
    clusterDegraded: 'Atenció requerida',
    cpuLabel: 'CPU',
    ramLabel: 'RAM',
    diskLabel: 'Disc',
    nodesLabel: 'Nodes',
    modulesLabel: 'Mòduls',
    runHealthCheck: 'Executar Health Check',
    reconfigureOnboarding: 'Nou emparellament / Onboarding',
    approveAndInstall: 'Aprovar i instal·lar',
    nodeHealthCheck: 'Comprovar salut',
    shutdownNode: 'Apagar i desmuntar node',
    pendingApproval: 'Pendent d’aprovació',
    setupWizardLink: 'Wizard de configuració',
    createUserTitle: 'Afegir usuari al directori',
    createUserBtn: 'Crear usuari',
    deleteBtn: 'Eliminar',
    dnsRecordsTitle: 'Registres DNS interns',
    auditChainTitle: 'Log d’auditoria SHA-256',
    auditChainIntact: 'Cadena criptogràfica íntegra',
    peersTitle: 'Federació amb altres instàncies',
    standaloneMode: 'Instància autònoma (zero dependències externes)',
    tabAi: 'IA & Agent',
    phoneModeBtn: 'Telèfon Essencial',
    exitPhoneBtn: 'Tornar al Tauler',
    authRequiredTitle: 'Inicia sessió al servidor Bitxu',
    loginBtn: 'Entrar amb JWT',
    usernameLabel: 'Usuari',
    passwordLabel: 'Contrasenya',
    logoutBtn: 'Tancar sessió',
    localCaTitle: 'Autoritat TLS Domèstica (bitxu-ca)',
    caFingerprintLabel: 'Empremta SHA-256',
    downloadCaLabel: 'Certificat CA descarregable a:',
    llmGatewayTitle: 'Passarel·la LLM (0-Retention)',
    addLlmBtn: 'Afegir proveïdor LLM',
    providerNameLabel: 'Nom del proveïdor',
    modelLabel: 'Model (ex: gpt-4o, claude-sonnet-4)',
    endpointLabel: 'Endpoint OpenAI-compatible',
    apiKeyLabel: 'API Key (xifrada amb AES-256-GCM)',
    connectorsTitle: 'Connectors Agèntics (MCP, Llull, SMTP, WA/TG)',
    testConnectorBtn: 'Executar prova',
    askAgentTitle: 'Agent Sobirà (Text i Veu)',
    askAgentPlaceholder: 'Pregunta al teu agent o prova una ordre de veu...',
    sendAgentBtn: 'Enviar xat',
    voiceTurnBtn: 'Torn de Veu',
    phoneAgentTab: 'Agent',
    phoneMailTab: 'Correu',
    phoneMsgTab: 'Missatges',
    phoneMediaTab: 'Contingut',
    downloadFeedBtn: 'Descarregar ara',
  },
  es: {
    appTagline: 'Soberanía digital sin fricción',
    checkingWifiTitle: 'Buscando el servidor en tu Wi-Fi...',
    checkingWifiDesc: 'Comprobamos si ya tienes un controlador Bitxu activo en la red local.',
    scanningBleTitle: 'Sin servidor en la Wi-Fi · Búsqueda Bluetooth',
    scanningBleDesc: 'Acerca el móvil al servidor Bitxu enchufado para configurar su Wi-Fi inicial.',
    noServerFoundBtn: 'Volver a buscar Wi-Fi y Bluetooth',
    bleControllersTitle: 'Servidores detectados por Bluetooth',
    bleControllerBadge: 'Modo inicialización BLE',
    selectControllerHint: 'Toca un servidor para introducir la Wi-Fi de tu casa u oficina.',
    retryScan: 'Escanear de nuevo',
    backToScan: 'Volver al escaneo',
    onboardingBoardTitle: 'Inicialización del servidor',
    onboardingBoardSubtitle: 'Envía la configuración Wi-Fi por Bluetooth; el servidor reiniciará y entrará en tu red.',
    currentWifiBadge: 'Wi-Fi conectada al móvil',
    useCurrentWifi: 'Usar Wi-Fi actual',
    wifiSsidLabel: 'Nombre de la red Wi-Fi (SSID)',
    wifiSsidPlaceholder: 'Ej: CasaBitxu-5G',
    wifiPasswordLabel: 'Contraseña Wi-Fi',
    wifiPasswordPlaceholder: 'Introduce la clave Wi-Fi',
    showPassword: 'Mostrar',
    hidePassword: 'Ocultar',
    sendWifiBleBtn: 'Enviar Wi-Fi por Bluetooth e iniciar',
    waitingTitle: 'Configurando el servidor...',
    waitingSubtitle: 'No cierres esta pantalla. Estamos enviando la Wi-Fi por Bluetooth y esperando a que el servidor reaparezca en la red.',
    stepSendBle: 'Enviando credenciales Wi-Fi y token efímero por Bluetooth',
    stepBleAck: 'Confirmación Bluetooth recibida del servidor',
    stepServerBoot: 'Servidor reiniciando Wi-Fi y arrancando Kubernetes (K3s)',
    stepWifiDetect: 'Esperando respuesta del servidor en la red Wi-Fi',
    wifiConnectedBadge: 'Conectado correctamente vía Wi-Fi',
    postSetupTitle: 'Ajustes finales del servidor',
    postSetupSubtitle: 'El servidor ya es visible en la Wi-Fi. Define el nombre del bloque y la cuenta de administración.',
    serverNameLabel: 'Nombre del servidor',
    localDomainLabel: 'Dominio interno DNS',
    adminUserLabel: 'Usuario administrador',
    adminEmailLabel: 'Correo administrador',
    adminPassLabel: 'Contraseña de administración (mín. 6 caracteres)',
    finishSetupBtn: 'Guardar y abrir el panel',
    errorTitle: 'No se pudo completar la conexión',
    errorBleTimeout: 'El servidor no confirmó las credenciales por Bluetooth.',
    errorWifiVerifyTimeout: 'El servidor no respondió en la red Wi-Fi tras reiniciar. Revisa la clave Wi-Fi e inténtalo de nuevo.',
    errorNoBleController: 'No se encontró ningún controlador Bitxu por Bluetooth. Asegúrate de que está cerca y enchufado.',
    simulatorAdvancedToggle: 'Modo simulador y direcciones avanzadas',
    bleModeVirtual: 'Simulador VirtualBLE (HTTP)',
    bleModeNative: 'Bluetooth nativo (BLE-PLX)',
    bleBrokerUrlLabel: 'URL del Broker VirtualBLE',
    controllerUrlLabel: 'URL Wi-Fi del Controlador',
    resetDemoBtn: 'Reiniciar demo a estado inicial',
    tabOverview: 'Resumen',
    tabNodes: 'Nodos',
    tabUsers: 'Usuarios',
    tabSovereignty: 'Soberanía',
    clusterHealthy: 'Clúster saludable',
    clusterDegraded: 'Atención requerida',
    cpuLabel: 'CPU',
    ramLabel: 'RAM',
    diskLabel: 'Disco',
    nodesLabel: 'Nodos',
    modulesLabel: 'Módulos',
    runHealthCheck: 'Ejecutar Health Check',
    reconfigureOnboarding: 'Nuevo emparejamiento / Onboarding',
    approveAndInstall: 'Aprobar e instalar',
    nodeHealthCheck: 'Comprobar salud',
    shutdownNode: 'Apagar y desmontar nodo',
    pendingApproval: 'Pendiente de aprobación',
    setupWizardLink: 'Asistente de configuración',
    createUserTitle: 'Añadir usuario al directorio',
    createUserBtn: 'Crear usuario',
    deleteBtn: 'Eliminar',
    dnsRecordsTitle: 'Registros DNS internos',
    auditChainTitle: 'Log de auditoría SHA-256',
    auditChainIntact: 'Cadena criptográfica íntegra',
    peersTitle: 'Federación con otras instancias',
    standaloneMode: 'Instancia autónoma (cero dependencias externas)',
    tabAi: 'IA y Agente',
    phoneModeBtn: 'Teléfono Esencial',
    exitPhoneBtn: 'Volver al Panel',
    authRequiredTitle: 'Inicia sesión en el servidor Bitxu',
    loginBtn: 'Entrar con JWT',
    usernameLabel: 'Usuario',
    passwordLabel: 'Contraseña',
    logoutBtn: 'Cerrar sesión',
    localCaTitle: 'Autoridad TLS Doméstica (bitxu-ca)',
    caFingerprintLabel: 'Huella SHA-256',
    downloadCaLabel: 'Certificado CA descargable en:',
    llmGatewayTitle: 'Pasarela LLM (0-Retention)',
    addLlmBtn: 'Añadir proveedor LLM',
    providerNameLabel: 'Nombre del proveedor',
    modelLabel: 'Modelo (ej: gpt-4o, claude-sonnet-4)',
    endpointLabel: 'Endpoint OpenAI-compatible',
    apiKeyLabel: 'API Key (cifrada con AES-256-GCM)',
    connectorsTitle: 'Conectores Agénticos (MCP, Llull, SMTP, WA/TG)',
    testConnectorBtn: 'Ejecutar prueba',
    askAgentTitle: 'Agente Soberano (Texto y Voz)',
    askAgentPlaceholder: 'Pregunta a tu agente o prueba un comando de voz...',
    sendAgentBtn: 'Enviar chat',
    voiceTurnBtn: 'Turno de Voz',
    phoneAgentTab: 'Agente',
    phoneMailTab: 'Correo',
    phoneMsgTab: 'Mensajes',
    phoneMediaTab: 'Contenido',
    downloadFeedBtn: 'Descargar ahora',
  },
  en: {
    appTagline: 'Frictionless digital sovereignty',
    checkingWifiTitle: 'Searching for your server on Wi-Fi...',
    checkingWifiDesc: 'Checking whether a Bitxu controller is already online on your local network.',
    scanningBleTitle: 'No server on Wi-Fi · Bluetooth scan',
    scanningBleDesc: 'Hold your phone near the powered Bitxu server to provision its initial Wi-Fi.',
    noServerFoundBtn: 'Scan Wi-Fi and Bluetooth again',
    bleControllersTitle: 'Servers discovered over Bluetooth',
    bleControllerBadge: 'BLE provisioning mode',
    selectControllerHint: 'Tap a server to enter your home or office Wi-Fi.',
    retryScan: 'Scan again',
    backToScan: 'Back to scan',
    onboardingBoardTitle: 'Server Initialization Board',
    onboardingBoardSubtitle: 'Send Wi-Fi credentials over Bluetooth; the server will reboot and join your network.',
    currentWifiBadge: 'Phone current Wi-Fi',
    useCurrentWifi: 'Use current Wi-Fi',
    wifiSsidLabel: 'Wi-Fi Network Name (SSID)',
    wifiSsidPlaceholder: 'e.g. HomeBitxu-5G',
    wifiPasswordLabel: 'Wi-Fi Password',
    wifiPasswordPlaceholder: 'Enter Wi-Fi passphrase',
    showPassword: 'Show',
    hidePassword: 'Hide',
    sendWifiBleBtn: 'Send Wi-Fi over Bluetooth & Boot',
    waitingTitle: 'Provisioning your server...',
    waitingSubtitle: 'Keep this screen open. Transferring Wi-Fi over Bluetooth and waiting for the server to appear on your Wi-Fi.',
    stepSendBle: 'Sending Wi-Fi credentials & ephemeral claim token via Bluetooth',
    stepBleAck: 'Bluetooth acknowledgement received from server',
    stepServerBoot: 'Server restarting Wi-Fi & booting Kubernetes (K3s)',
    stepWifiDetect: 'Waiting for server heartbeat on Wi-Fi network',
    wifiConnectedBadge: 'Connected online via Wi-Fi',
    postSetupTitle: 'Standard Server Setup',
    postSetupSubtitle: 'Your server is now reachable on Wi-Fi. Set its name and primary admin account.',
    serverNameLabel: 'Server Name',
    localDomainLabel: 'Internal DNS Domain',
    adminUserLabel: 'Admin Username',
    adminEmailLabel: 'Admin Email',
    adminPassLabel: 'Admin Password (min. 6 chars)',
    finishSetupBtn: 'Save & Open Dashboard',
    errorTitle: 'Could not complete Wi-Fi setup',
    errorBleTimeout: 'The server did not acknowledge credentials over Bluetooth.',
    errorWifiVerifyTimeout: 'The server did not come online on Wi-Fi after rebooting. Check your Wi-Fi password and try again.',
    errorNoBleController: 'No Bitxu controller found over Bluetooth. Ensure it is powered on and nearby.',
    simulatorAdvancedToggle: 'Simulator mode & advanced endpoints',
    bleModeVirtual: 'VirtualBLE Simulator (HTTP)',
    bleModeNative: 'Native Bluetooth (BLE-PLX)',
    bleBrokerUrlLabel: 'VirtualBLE Broker URL',
    controllerUrlLabel: 'Controller Wi-Fi URL',
    resetDemoBtn: 'Reset demo to unprovisioned state',
    tabOverview: 'Overview',
    tabNodes: 'Nodes',
    tabUsers: 'Users',
    tabSovereignty: 'Sovereignty',
    clusterHealthy: 'Cluster healthy',
    clusterDegraded: 'Attention required',
    cpuLabel: 'CPU',
    ramLabel: 'RAM',
    diskLabel: 'Disk',
    nodesLabel: 'Nodes',
    modulesLabel: 'Modules',
    runHealthCheck: 'Run Health Check',
    reconfigureOnboarding: 'New Pairing / Onboarding',
    approveAndInstall: 'Approve & Install',
    nodeHealthCheck: 'Check health',
    shutdownNode: 'Drain & Shutdown Node',
    pendingApproval: 'Pending approval',
    setupWizardLink: 'Setup Wizard',
    createUserTitle: 'Add Directory User',
    createUserBtn: 'Create User',
    deleteBtn: 'Delete',
    dnsRecordsTitle: 'Internal DNS Records',
    auditChainTitle: 'SHA-256 Pairing Audit Log',
    auditChainIntact: 'Cryptographic chain intact',
    peersTitle: 'Instance Federation Peers',
    standaloneMode: 'Standalone instance (zero external dependencies)',
    tabAi: 'AI & Agent',
    phoneModeBtn: 'Minimalist Phone',
    exitPhoneBtn: 'Back to Dashboard',
    authRequiredTitle: 'Sign in to Bitxu Server',
    loginBtn: 'Sign in (JWT)',
    usernameLabel: 'Username',
    passwordLabel: 'Password',
    logoutBtn: 'Sign out',
    localCaTitle: 'Local Private CA (bitxu-ca)',
    caFingerprintLabel: 'SHA-256 Fingerprint',
    downloadCaLabel: 'Install CA cert from:',
    llmGatewayTitle: '0-Retention LLM Gateway',
    addLlmBtn: 'Add LLM Provider',
    providerNameLabel: 'Provider Name',
    modelLabel: 'Model (e.g. gpt-4o, claude-sonnet-4)',
    endpointLabel: 'OpenAI-compatible Endpoint',
    apiKeyLabel: 'API Key (encrypted with AES-256-GCM)',
    connectorsTitle: 'Agent Connectors (MCP, Llull, SMTP, WA/TG)',
    testConnectorBtn: 'Test invoke',
    askAgentTitle: 'Sovereign Agent (Chat & Voice)',
    askAgentPlaceholder: 'Ask your agent or send a voice transcript...',
    sendAgentBtn: 'Send chat',
    voiceTurnBtn: 'Voice Turn',
    phoneAgentTab: 'Agent',
    phoneMailTab: 'Mail',
    phoneMsgTab: 'Messages',
    phoneMediaTab: 'Media',
    downloadFeedBtn: 'Sync offline now',
  },
};

export function detectDefaultLocale(): Locale {
  if (typeof navigator !== 'undefined' && navigator.language) {
    const lang = navigator.language.toLowerCase();
    if (lang.startsWith('ca')) return 'ca';
    if (lang.startsWith('es')) return 'es';
    return 'en';
  }
  return 'ca';
}

export function getDictionary(locale: Locale): Dictionary {
  return strings[locale];
}
