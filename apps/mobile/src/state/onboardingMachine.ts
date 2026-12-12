import {
  BitxuBleAdapter,
  BleDiscoveredController,
} from '../services/bleTransport';
import {
  buildCandidateUrls,
  discoverServerOnWifi,
  SetupStatusResponse,
} from '../services/discovery';
import { CurrentWifiInfo, detectCurrentWifi } from '../services/wifiInfo';

export type OnboardingPhase =
  | 'CHECKING_WIFI'
  | 'SCANNING_BLE'
  | 'WIFI_CREDENTIALS_FORM'
  | 'PROVISIONING_BLE_AND_WAITING'
  | 'POST_WIFI_SETUP'
  | 'CONNECTED_DASHBOARD';

export type WaitingSubStep =
  | 'sending_ble'
  | 'waiting_ble_ack'
  | 'server_booting_wifi'
  | 'verifying_wifi';

export interface PostWifiSetupInput {
  serverName: string;
  localDomain: string;
  adminUsername: string;
  adminEmail: string;
  adminPassword: string;
}

export interface OnboardingState {
  phase: OnboardingPhase;
  errorBanner: string | null;
  statusMessage: string | null;
  waitingStep: WaitingSubStep;
  discoveredControllers: BleDiscoveredController[];
  selectedController: BleDiscoveredController | null;
  wifiInfo: CurrentWifiInfo | null;
  ssid: string;
  password: string;
  claimToken: string | null;
  timezone: string;
  locale: string;
  controllerUrl: string | null;
  setupStatus: SetupStatusResponse | null;
  authToken: string | null;
  submittingSetup: boolean;
}

export function createClaimToken(): string {
  const random = Math.random().toString(36).slice(2, 10);
  const ts = Date.now().toString(36);
  return `bitxu_claim_${ts}_${random}`;
}

export function detectDeviceTimezone(): string {
  try {
    return Intl.DateTimeFormat().resolvedOptions().timeZone || 'Europe/Madrid';
  } catch {
    return 'Europe/Madrid';
  }
}

export function createInitialOnboardingState(locale = 'ca'): OnboardingState {
  return {
    phase: 'CHECKING_WIFI',
    errorBanner: null,
    statusMessage: null,
    waitingStep: 'sending_ble',
    discoveredControllers: [],
    selectedController: null,
    wifiInfo: null,
    ssid: '',
    password: '',
    claimToken: null,
    timezone: detectDeviceTimezone(),
    locale,
    controllerUrl: null,
    setupStatus: null,
    authToken: null,
    submittingSetup: false,
  };
}

export interface OnboardingDependencies {
  bleAdapter: BitxuBleAdapter;
  probeWifi: (candidateUrls: string[]) => Promise<{ found: boolean; baseUrl?: string; status?: SetupStatusResponse }>;
  detectWifi: () => Promise<CurrentWifiInfo>;
  completeSetup: (baseUrl: string, payload: Record<string, unknown>) => Promise<{ setup_completed: boolean; server_name: string; local_domain: string; token?: string | null }>;
  resetDemo?: (baseUrl: string) => Promise<void>;
  sleep?: (ms: number) => Promise<void>;
  verifyPollAttempts?: number;
  verifyPollIntervalMs?: number;
}

export function defaultDependencies(
  bleAdapter: BitxuBleAdapter,
): OnboardingDependencies {
  return {
    bleAdapter,
    probeWifi: (urls) => discoverServerOnWifi(urls, 1600),
    detectWifi: detectCurrentWifi,
    completeSetup: async (baseUrl, payload) => {
      const resp = await fetch(`${baseUrl}/api/setup/complete`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload),
      });
      const json = await resp.json();
      if (!resp.ok) {
        throw new Error(json?.error || `HTTP ${resp.status}`);
      }
      return json;
    },
    resetDemo: async (baseUrl) => {
      await fetch(`${baseUrl}/sim/reset`, { method: 'POST' });
    },
    sleep: (ms) => new Promise((r) => setTimeout(r, ms)),
    verifyPollAttempts: 16,
    verifyPollIntervalMs: 500,
  };
}

export class OnboardingCoordinator {
  private state: OnboardingState;
  private readonly listeners = new Set<(s: OnboardingState) => void>();
  private deps: OnboardingDependencies;
  private savedControllerUrl: string | null;

  constructor(
    deps: OnboardingDependencies,
    savedControllerUrl: string | null = null,
    locale = 'ca',
  ) {
    this.deps = deps;
    this.savedControllerUrl = savedControllerUrl;
    this.state = createInitialOnboardingState(locale);
  }

  getState(): OnboardingState {
    return this.state;
  }

  setDependencies(deps: OnboardingDependencies, savedControllerUrl?: string | null): void {
    this.deps = deps;
    if (savedControllerUrl !== undefined) {
      this.savedControllerUrl = savedControllerUrl;
    }
  }

  subscribe(listener: (state: OnboardingState) => void): () => void {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }

  private setState(patch: Partial<OnboardingState>): void {
    this.state = { ...this.state, ...patch };
    for (const l of this.listeners) {
      l(this.state);
    }
  }

  updateField(patch: Partial<Pick<OnboardingState, 'ssid' | 'password' | 'errorBanner'>>): void {
    this.setState(patch);
  }

  selectController(controller: BleDiscoveredController): void {
    const wifiInfo = this.state.wifiInfo;
    const defaultSsid = this.state.ssid || wifiInfo?.currentSsid || '';
    this.setState({
      selectedController: controller,
      ssid: defaultSsid,
      phase: 'WIFI_CREDENTIALS_FORM',
    });
  }

  useCurrentWifiSsid(): void {
    const current = this.state.wifiInfo?.currentSsid;
    if (current) {
      this.setState({ ssid: current });
    }
  }

  returnToFirstScreen(errorMessage: string | null = null): void {
    this.setState({
      phase: 'SCANNING_BLE',
      errorBanner: errorMessage,
      statusMessage: null,
      selectedController: null,
      submittingSetup: false,
    });
  }

  /**
   * 1. Check Wi-Fi first on app launch.
   * 2. If a READY server is found -> open dashboard (or POST_WIFI_SETUP if incomplete).
   * 3. If no server exists on Wi-Fi -> immediately fall back to Bluetooth scan.
   */
  async startDiscovery(options: { autoSelectSingleController?: boolean; preserveError?: boolean } = {}): Promise<OnboardingState> {
    const autoSelect = options.autoSelectSingleController ?? true;
    const preserveError = options.preserveError ?? false;

    this.setState({
      phase: 'CHECKING_WIFI',
      errorBanner: preserveError ? this.state.errorBanner : null,
      statusMessage: null,
    });

    const candidates = buildCandidateUrls(this.savedControllerUrl);
    const wifiProbe = await this.deps.probeWifi(candidates);
    if (wifiProbe.found && wifiProbe.baseUrl && wifiProbe.status) {
      if (wifiProbe.status.setup_completed) {
        this.setState({
          phase: 'CONNECTED_DASHBOARD',
          controllerUrl: wifiProbe.baseUrl,
          setupStatus: wifiProbe.status,
          errorBanner: null,
        });
      } else {
        this.setState({
          phase: 'POST_WIFI_SETUP',
          controllerUrl: wifiProbe.baseUrl,
          setupStatus: wifiProbe.status,
          ssid: wifiProbe.status.wifi_ssid || this.state.ssid,
          errorBanner: null,
        });
      }
      return this.state;
    }

    return this.scanBluetooth({ autoSelectSingleController: autoSelect });
  }

  async scanBluetooth(options: { autoSelectSingleController?: boolean } = {}): Promise<OnboardingState> {
    const autoSelect = options.autoSelectSingleController ?? false;
    this.setState({
      phase: 'SCANNING_BLE',
      discoveredControllers: [],
      selectedController: null,
    });

    try {
      const [controllers, wifiInfo] = await Promise.all([
        this.deps.bleAdapter.scanControllers(),
        this.deps.detectWifi(),
      ]);

      const defaultSsid = this.state.ssid || wifiInfo.currentSsid || '';
      if (autoSelect && controllers.length === 1 && !this.state.errorBanner) {
        this.setState({
          phase: 'WIFI_CREDENTIALS_FORM',
          discoveredControllers: controllers,
          selectedController: controllers[0],
          wifiInfo,
          ssid: defaultSsid,
        });
      } else {
        this.setState({
          phase: 'SCANNING_BLE',
          discoveredControllers: controllers,
          wifiInfo,
          ssid: defaultSsid,
        });
      }
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      this.setState({
        phase: 'SCANNING_BLE',
        errorBanner: `Bluetooth error: ${msg}`,
      });
    }
    return this.state;
  }

  /**
   * Sends Wi-Fi + ephemeral claim token over BLE, waits for BLE ack,
   * then stays in PROVISIONING_BLE_AND_WAITING polling Wi-Fi until the server boots.
   * On any BLE failure or Wi-Fi timeout, returns cleanly to the first screen with errorBanner.
   */
  async submitWifiCredentials(): Promise<OnboardingState> {
    const ctrl = this.state.selectedController;
    const ssid = this.state.ssid.trim();
    const password = this.state.password;
    if (!ctrl) {
      this.returnToFirstScreen('Cap controlador seleccionat.');
      return this.state;
    }
    if (!ssid) {
      this.setState({ errorBanner: 'Cal indicar el nom (SSID) de la xarxa Wi-Fi.' });
      return this.state;
    }

    const claimToken = createClaimToken();
    this.setState({
      phase: 'PROVISIONING_BLE_AND_WAITING',
      errorBanner: null,
      waitingStep: 'sending_ble',
      claimToken,
      statusMessage: null,
    });

    try {
      this.setState({ waitingStep: 'waiting_ble_ack' });
      const ack = await this.deps.bleAdapter.provisionWifi(
        ctrl.peer_id,
        { ssid, password },
        {
          claim_token: claimToken,
          timezone: this.state.timezone,
          locale: this.state.locale,
        },
      );

      if (!ack.ok) {
        await this.recoverToFirstScreenWithScan(ack.message);
        return this.state;
      }

      this.setState({
        waitingStep: 'server_booting_wifi',
        statusMessage: ack.message,
      });

      const sleepFn = this.deps.sleep ?? ((ms: number) => new Promise((r) => setTimeout(r, ms)));
      const attempts = this.deps.verifyPollAttempts ?? 16;
      const intervalMs = this.deps.verifyPollIntervalMs ?? 500;
      const candidates = buildCandidateUrls(this.savedControllerUrl);

      this.setState({ waitingStep: 'verifying_wifi' });
      for (let attempt = 0; attempt < attempts; attempt += 1) {
        const probe = await this.deps.probeWifi(candidates);
        if (probe.found && probe.baseUrl && probe.status) {
          this.setState({
            phase: probe.status.setup_completed ? 'CONNECTED_DASHBOARD' : 'POST_WIFI_SETUP',
            controllerUrl: probe.baseUrl,
            setupStatus: probe.status,
            errorBanner: null,
            statusMessage: null,
          });
          return this.state;
        }
        await sleepFn(intervalMs);
      }

      await this.recoverToFirstScreenWithScan(
        'El servidor no ha reaparegut a la xarxa Wi-Fi dins el temps esperat. Revisa la clau Wi-Fi i torna-ho a provar.',
      );
      return this.state;
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      await this.recoverToFirstScreenWithScan(msg);
      return this.state;
    }
  }

  private async recoverToFirstScreenWithScan(errorMessage: string): Promise<void> {
    this.returnToFirstScreen(errorMessage);
    try {
      const controllers = await this.deps.bleAdapter.scanControllers();
      this.setState({ discoveredControllers: controllers });
    } catch {
      // Keep first screen visible with errorBanner even if re-scan also fails
    }
  }

  async submitPostWifiSetup(input: PostWifiSetupInput): Promise<OnboardingState> {
    const baseUrl = this.state.controllerUrl;
    if (!baseUrl) {
      this.returnToFirstScreen('Falta l’adreça Wi-Fi del controlador.');
      return this.state;
    }
    this.setState({ submittingSetup: true, errorBanner: null });
    try {
      const res = await this.deps.completeSetup(baseUrl, {
        claim_token: this.state.claimToken || undefined,
        server_name: input.serverName.trim(),
        local_domain: input.localDomain.trim(),
        admin_username: input.adminUsername.trim().toLowerCase(),
        admin_email: input.adminEmail.trim() || undefined,
        admin_password: input.adminPassword,
        timezone: this.state.timezone,
        locale: this.state.locale,
      });
      const updatedStatus: SetupStatusResponse | null = this.state.setupStatus
        ? {
            ...this.state.setupStatus,
            server_name: res.server_name,
            local_domain: res.local_domain,
            setup_completed: res.setup_completed,
          }
        : null;
      this.setState({
        submittingSetup: false,
        phase: 'CONNECTED_DASHBOARD',
        setupStatus: updatedStatus,
        authToken: res.token ?? this.state.authToken,
        claimToken: null,
      });
    } catch (err) {
      this.setState({
        submittingSetup: false,
        errorBanner: err instanceof Error ? err.message : String(err),
      });
    }
    return this.state;
  }
}
