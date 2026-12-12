import { describe, expect, it } from 'vitest';
import {
  BitxuBleAdapter,
  BleDiscoveredController,
  BootstrapClaimPayload,
  WifiCredentialsPayload,
} from '../services/bleTransport';
import { SetupStatusResponse } from '../services/discovery';
import { OnboardingCoordinator, OnboardingPhase } from '../state/onboardingMachine';

function makeSetupStatus(partial: Partial<SetupStatusResponse> = {}): SetupStatusResponse {
  return {
    controller_id: 'orange-pi-4-pro',
    controller_state: 'READY',
    wifi_ssid: 'CasaBitxu-5G',
    server_name: 'orange-pi-4-pro',
    local_domain: 'bitxu.localhost',
    timezone: 'Europe/Madrid',
    locale: 'ca',
    setup_completed: false,
    requires_claim_token: true,
    ...partial,
  };
}

describe('OnboardingCoordinator state machine', () => {
  it('completes happy path: Wi-Fi empty -> BLE scan -> Wi-Fi wait -> post-Wi-Fi setup -> Dashboard', async () => {
    const phases: OnboardingPhase[] = [];
    let wifiReady = false;
    let savedClaim = '';
    let sentSsid = '';

    const fakeBle: BitxuBleAdapter = {
      mode: 'virtual',
      async scanControllers(): Promise<BleDiscoveredController[]> {
        return [
          {
            peer_id: 'orange-pi-4-pro',
            role: 'controller',
            state: 'UNPROVISIONED_BLE',
            transport_mode: 'virtual_ble',
          },
        ];
      },
      async provisionWifi(
        _peerId: string,
        wifi: WifiCredentialsPayload,
        claim: BootstrapClaimPayload,
      ) {
        sentSsid = wifi.ssid;
        savedClaim = claim.claim_token;
        wifiReady = true;
        return { ok: true, message: 'OK' };
      },
    };

    const coordinator = new OnboardingCoordinator({
      bleAdapter: fakeBle,
      probeWifi: async () =>
        wifiReady
          ? { found: true, baseUrl: 'http://127.0.0.1:18082', status: makeSetupStatus() }
          : { found: false },
      detectWifi: async () => ({
        currentSsid: 'CasaBitxu-5G',
        source: 'simulated',
        suggestedSsids: ['CasaBitxu-5G'],
      }),
      completeSetup: async (_url, payload) => {
        expect(payload.claim_token).toBe(savedClaim);
        return {
          setup_completed: true,
          server_name: String(payload.server_name),
          local_domain: String(payload.local_domain),
        };
      },
      sleep: async () => {},
      verifyPollAttempts: 3,
      verifyPollIntervalMs: 1,
    });

    coordinator.subscribe((s) => phases.push(s.phase));

    // Step 1: App launches -> checks Wi-Fi -> finds nothing -> scans BLE -> opens form
    const s1 = await coordinator.startDiscovery();
    expect(s1.phase).toBe('WIFI_CREDENTIALS_FORM');
    expect(s1.ssid).toBe('CasaBitxu-5G');
    expect(phases).toContain('CHECKING_WIFI');
    expect(phases).toContain('SCANNING_BLE');

    // Step 2: Submit current Wi-Fi password -> waits -> detects Wi-Fi -> opens post-Wi-Fi setup
    coordinator.updateField({ password: 'sobirania-digital' });
    const s2 = await coordinator.submitWifiCredentials();
    expect(sentSsid).toBe('CasaBitxu-5G');
    expect(phases).toContain('PROVISIONING_BLE_AND_WAITING');
    expect(s2.phase).toBe('POST_WIFI_SETUP');

    // Step 3: Complete post-Wi-Fi standard settings -> opens dashboard
    const s3 = await coordinator.submitPostWifiSetup({
      serverName: 'Bitxu Casa',
      localDomain: 'casa.bitxu.home',
      adminUsername: 'eric',
      adminEmail: 'eric@casa.bitxu.home',
      adminPassword: 'secret-password',
    });
    expect(s3.phase).toBe('CONNECTED_DASHBOARD');
    expect(s3.setupStatus?.server_name).toBe('Bitxu Casa');
  });

  it('returns to the first screen with errorBanner when BLE WifiAck fails', async () => {
    const fakeBle: BitxuBleAdapter = {
      mode: 'virtual',
      async scanControllers() {
        return [
          {
            peer_id: 'orange-pi-4-pro',
            role: 'controller',
            state: 'UNPROVISIONED_BLE',
            transport_mode: 'virtual_ble',
          },
        ];
      },
      async provisionWifi() {
        return { ok: false, message: 'Contrasenya Wi-Fi incorrecta' };
      },
    };

    const coordinator = new OnboardingCoordinator({
      bleAdapter: fakeBle,
      probeWifi: async () => ({ found: false }),
      detectWifi: async () => ({
        currentSsid: 'CasaBitxu-5G',
        source: 'simulated',
        suggestedSsids: ['CasaBitxu-5G'],
      }),
      completeSetup: async () => ({
        setup_completed: true,
        server_name: 'x',
        local_domain: 'x',
      }),
      sleep: async () => {},
      verifyPollAttempts: 2,
      verifyPollIntervalMs: 1,
    });

    await coordinator.startDiscovery();
    coordinator.updateField({ password: 'WRONG_PASSWORD' });
    const afterFail = await coordinator.submitWifiCredentials();

    expect(afterFail.phase).toBe('SCANNING_BLE');
    expect(afterFail.errorBanner).toBe('Contrasenya Wi-Fi incorrecta');
    expect(afterFail.discoveredControllers).toHaveLength(1);
  });

  it('returns to the first screen with errorBanner when server never comes online on Wi-Fi', async () => {
    const fakeBle: BitxuBleAdapter = {
      mode: 'virtual',
      async scanControllers() {
        return [
          {
            peer_id: 'orange-pi-4-pro',
            role: 'controller',
            state: 'UNPROVISIONED_BLE',
            transport_mode: 'virtual_ble',
          },
        ];
      },
      async provisionWifi() {
        return { ok: true, message: 'OK' };
      },
    };

    const coordinator = new OnboardingCoordinator({
      bleAdapter: fakeBle,
      probeWifi: async () => ({ found: false }),
      detectWifi: async () => ({
        currentSsid: 'CasaBitxu-5G',
        source: 'simulated',
        suggestedSsids: ['CasaBitxu-5G'],
      }),
      completeSetup: async () => ({
        setup_completed: true,
        server_name: 'x',
        local_domain: 'x',
      }),
      sleep: async () => {},
      verifyPollAttempts: 3,
      verifyPollIntervalMs: 1,
    });

    await coordinator.startDiscovery();
    coordinator.updateField({ password: 'some-password' });
    const afterTimeout = await coordinator.submitWifiCredentials();

    expect(afterTimeout.phase).toBe('SCANNING_BLE');
    expect(afterTimeout.errorBanner).toMatch(/Wi-Fi/);
  });

  it('skips BLE completely and goes straight to Dashboard when server is already on Wi-Fi', async () => {
    let bleCalled = false;
    const fakeBle: BitxuBleAdapter = {
      mode: 'virtual',
      async scanControllers() {
        bleCalled = true;
        return [];
      },
      async provisionWifi() {
        return { ok: true, message: 'ok' };
      },
    };

    const coordinator = new OnboardingCoordinator({
      bleAdapter: fakeBle,
      probeWifi: async () => ({
        found: true,
        baseUrl: 'http://127.0.0.1:18082',
        status: makeSetupStatus({ setup_completed: true, server_name: 'Bitxu Oficina' }),
      }),
      detectWifi: async () => ({ currentSsid: null, source: 'unavailable', suggestedSsids: [] }),
      completeSetup: async () => ({
        setup_completed: true,
        server_name: 'Bitxu Oficina',
        local_domain: 'bitxu.home',
      }),
    });

    const state = await coordinator.startDiscovery();
    expect(bleCalled).toBe(false);
    expect(state.phase).toBe('CONNECTED_DASHBOARD');
    expect(state.setupStatus?.server_name).toBe('Bitxu Oficina');
  });
});
