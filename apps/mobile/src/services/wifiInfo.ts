export interface CurrentWifiInfo {
  currentSsid: string | null;
  source: 'native' | 'simulated' | 'unavailable';
  suggestedSsids: string[];
}

export async function detectCurrentWifi(): Promise<CurrentWifiInfo> {
  try {
    // NetInfo reads the active Wi-Fi SSID on iOS/Android when location permission is granted.
    const NetInfo = require('@react-native-community/netinfo');
    if (NetInfo?.fetch) {
      const state = await NetInfo.fetch('wifi');
      const details = state?.details as { ssid?: string | null } | undefined;
      if (state?.type === 'wifi' && details?.ssid) {
        return {
          currentSsid: details.ssid,
          source: 'native',
          suggestedSsids: [details.ssid],
        };
      }
    }
  } catch {
    // Running on web browser or Node test environment where OS hides Wi-Fi SSID
  }

  return {
    currentSsid: 'CasaBitxu-5G',
    source: 'simulated',
    suggestedSsids: ['CasaBitxu-5G', 'BitxuOficina-WiFi'],
  };
}
