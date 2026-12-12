import {
  base64ToBytes,
  BITXU_SERVICE_UUID,
  bytesToBase64,
  CHAR_PAIRING_STATUS_UUID,
  CHAR_PROVISION_COMMAND_UUID,
  decodeGattFrame,
  encodeGattFrame,
  PairingEnvelope,
} from '../protocol/gatt';

export interface BleDiscoveredController {
  peer_id: string;
  role: string;
  state: string;
  transport_mode: string;
}

export interface WifiCredentialsPayload {
  ssid: string;
  password: string;
}

export interface BootstrapClaimPayload {
  claim_token: string;
  timezone: string;
  locale: string;
}

export interface BleProvisionResult {
  ok: boolean;
  message: string;
}

export interface BitxuBleAdapter {
  readonly mode: 'virtual' | 'native';
  scanControllers(): Promise<BleDiscoveredController[]>;
  provisionWifi(
    peerId: string,
    wifi: WifiCredentialsPayload,
    claim: BootstrapClaimPayload,
  ): Promise<BleProvisionResult>;
}

const MOBILE_PEER_ID = 'bitxu-mobile-app';

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export class VirtualBleHttpAdapter implements BitxuBleAdapter {
  readonly mode = 'virtual' as const;
  private readonly brokerUrl: string;
  private readonly ackTimeoutMs: number;
  private readonly pollIntervalMs: number;

  constructor(
    brokerUrl = 'http://127.0.0.1:18097',
    options: { ackTimeoutMs?: number; pollIntervalMs?: number } = {},
  ) {
    this.brokerUrl = brokerUrl.replace(/\/+$/, '');
    this.ackTimeoutMs = options.ackTimeoutMs ?? 5000;
    this.pollIntervalMs = options.pollIntervalMs ?? 150;
  }

  async scanControllers(): Promise<BleDiscoveredController[]> {
    const resp = await fetch(`${this.brokerUrl}/ble/scan`, {
      method: 'GET',
      headers: { Accept: 'application/json' },
    });
    if (!resp.ok) {
      throw new Error(`BLE scan error HTTP ${resp.status}`);
    }
    const ads = (await resp.json()) as BleDiscoveredController[];
    return ads.filter(
      (a) =>
        a.role === 'controller' &&
        (a.state === 'UNPROVISIONED_BLE' || a.state === 'RECOVERY_BLE'),
    );
  }

  async provisionWifi(
    peerId: string,
    wifi: WifiCredentialsPayload,
    claim: BootstrapClaimPayload,
  ): Promise<BleProvisionResult> {
    // Drain stale messages destined for mobile app first
    await fetch(`${this.brokerUrl}/ble/recv/${encodeURIComponent(MOBILE_PEER_ID)}`).catch(() => null);

    // 1. Send silent claim token + timezone + locale
    const claimEnv: PairingEnvelope = {
      kind: 'bootstrap_claim',
      claim_token: claim.claim_token,
      timezone: claim.timezone,
      locale: claim.locale,
    };
    const claimResp = await fetch(`${this.brokerUrl}/ble/send/${encodeURIComponent(peerId)}`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(claimEnv),
    });
    if (!claimResp.ok) {
      return { ok: false, message: `Error enviant claim token BLE (HTTP ${claimResp.status})` };
    }

    // 2. Send Wi-Fi credentials
    const wifiEnv: PairingEnvelope = {
      kind: 'wifi_provision',
      ssid: wifi.ssid,
      password: wifi.password,
    };
    const wifiResp = await fetch(`${this.brokerUrl}/ble/send/${encodeURIComponent(peerId)}`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(wifiEnv),
    });
    if (!wifiResp.ok) {
      return { ok: false, message: `Error enviant Wi-Fi BLE (HTTP ${wifiResp.status})` };
    }

    // 3. Poll for WifiAck
    const deadline = Date.now() + this.ackTimeoutMs;
    while (Date.now() < deadline) {
      await delay(this.pollIntervalMs);
      const poll = await fetch(`${this.brokerUrl}/ble/recv/${encodeURIComponent(MOBILE_PEER_ID)}`);
      if (!poll.ok) continue;
      const msgs = (await poll.json()) as PairingEnvelope[];
      for (const m of msgs) {
        if (m.kind === 'wifi_ack') {
          return { ok: m.ok, message: m.message };
        }
      }
    }

    return { ok: false, message: 'Temps d’espera esgotat esperant WifiAck Bluetooth.' };
  }
}

export class NativeBlePlxAdapter implements BitxuBleAdapter {
  readonly mode = 'native' as const;

  private getBleManager() {
    // Loaded dynamically so web & Node tests do not attempt native initialization
    const { BleManager } = require('react-native-ble-plx');
    return new BleManager();
  }

  async scanControllers(): Promise<BleDiscoveredController[]> {
    const manager = this.getBleManager();
    const found = new Map<string, BleDiscoveredController>();
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        manager.stopDeviceScan();
        manager.destroy();
        resolve(Array.from(found.values()));
      }, 4500);

      manager.startDeviceScan([BITXU_SERVICE_UUID], null, (error: unknown, device: { id?: string; name?: string } | null) => {
        if (error) {
          clearTimeout(timer);
          manager.stopDeviceScan();
          manager.destroy();
          reject(error);
          return;
        }
        if (device?.id) {
          found.set(device.id, {
            peer_id: device.name || device.id,
            role: 'controller',
            state: 'UNPROVISIONED_BLE',
            transport_mode: 'ble_native',
          });
        }
      });
    });
  }

  async provisionWifi(
    peerId: string,
    wifi: WifiCredentialsPayload,
    claim: BootstrapClaimPayload,
  ): Promise<BleProvisionResult> {
    const manager = this.getBleManager();
    try {
      const device = await manager.connectToDevice(peerId);
      await device.discoverAllServicesAndCharacteristics();

      const claimFrame = encodeGattFrame({
        kind: 'bootstrap_claim',
        claim_token: claim.claim_token,
        timezone: claim.timezone,
        locale: claim.locale,
      });
      await device.writeCharacteristicWithResponseForService(
        BITXU_SERVICE_UUID,
        CHAR_PROVISION_COMMAND_UUID,
        bytesToBase64(claimFrame),
      );

      const wifiFrame = encodeGattFrame({
        kind: 'wifi_provision',
        ssid: wifi.ssid,
        password: wifi.password,
      });
      await device.writeCharacteristicWithResponseForService(
        BITXU_SERVICE_UUID,
        CHAR_PROVISION_COMMAND_UUID,
        bytesToBase64(wifiFrame),
      );

      const statusChar = await device.readCharacteristicForService(
        BITXU_SERVICE_UUID,
        CHAR_PAIRING_STATUS_UUID,
      );
      if (statusChar?.value) {
        const ack = decodeGattFrame(base64ToBytes(statusChar.value));
        if (ack.kind === 'wifi_ack') {
          return { ok: ack.ok, message: ack.message };
        }
      }
      return { ok: true, message: 'BLE GATT Wi-Fi provision sent' };
    } catch (err) {
      return {
        ok: false,
        message: err instanceof Error ? err.message : 'Native BLE error',
      };
    } finally {
      manager.destroy();
    }
  }
}
