import { StatusBar } from 'expo-status-bar';
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { ScrollView, StyleSheet, Text, TouchableOpacity, View } from 'react-native';
import { SafeAreaProvider, SafeAreaView } from 'react-native-safe-area-context';
import { detectDefaultLocale, getDictionary, Locale } from './i18n';
import { DashboardScreen } from './screens/DashboardScreen';
import { OnboardingFlow } from './screens/OnboardingFlow';
import {
  NativeBlePlxAdapter,
  VirtualBleHttpAdapter,
} from './services/bleTransport';
import { getStoredItem, setStoredItem } from './services/storage';
import {
  defaultDependencies,
  OnboardingCoordinator,
  OnboardingState,
} from './state/onboardingMachine';
import { palette, radius } from './theme';

const STORAGE_LANG_KEY = 'bitxu_mobile_lang';
const STORAGE_CONTROLLER_URL_KEY = 'bitxu_mobile_controller_url';
const STORAGE_AUTH_TOKEN_KEY = 'bitxu_mobile_auth_token';

export default function App() {
  const [locale, setLocale] = useState<Locale>(detectDefaultLocale);
  const [bleMode, setBleMode] = useState<'virtual' | 'native'>('virtual');
  const [brokerUrl, setBrokerUrl] = useState('http://127.0.0.1:18097');
  const [controllerUrlInput, setControllerUrlInput] = useState('http://127.0.0.1:18082');
  const [authToken, setAuthToken] = useState<string | null>(null);

  const coordinatorRef = useRef<OnboardingCoordinator | null>(null);
  if (!coordinatorRef.current) {
    const adapter = new VirtualBleHttpAdapter(brokerUrl);
    coordinatorRef.current = new OnboardingCoordinator(
      defaultDependencies(adapter),
      controllerUrlInput,
      locale,
    );
  }
  const coordinator = coordinatorRef.current;

  const [onboardingState, setOnboardingState] = useState<OnboardingState>(() =>
    coordinator.getState(),
  );

  const rebuildDeps = useCallback(
    (mode: 'virtual' | 'native', bUrl: string, cUrl: string) => {
      const adapter =
        mode === 'virtual' ? new VirtualBleHttpAdapter(bUrl) : new NativeBlePlxAdapter();
      coordinator.setDependencies(defaultDependencies(adapter), cUrl);
    },
    [coordinator],
  );

  useEffect(() => {
    const unsubscribe = coordinator.subscribe(setOnboardingState);

    (async () => {
      const [savedLang, savedUrl, savedToken] = await Promise.all([
        getStoredItem(STORAGE_LANG_KEY),
        getStoredItem(STORAGE_CONTROLLER_URL_KEY),
        getStoredItem(STORAGE_AUTH_TOKEN_KEY),
      ]);
      if (savedLang === 'ca' || savedLang === 'es' || savedLang === 'en') {
        setLocale(savedLang);
      }
      if (savedToken) {
        setAuthToken(savedToken);
      }
      const targetUrl = savedUrl || 'http://127.0.0.1:18082';
      setControllerUrlInput(targetUrl);
      rebuildDeps('virtual', brokerUrl, targetUrl);
      await coordinator.startDiscovery();
    })();

    return unsubscribe;
  }, [coordinator, rebuildDeps]);

  useEffect(() => {
    if (onboardingState.authToken) {
      setAuthToken(onboardingState.authToken);
      setStoredItem(STORAGE_AUTH_TOKEN_KEY, onboardingState.authToken).catch(() => {});
    }
  }, [onboardingState.authToken]);

  useEffect(() => {
    if (onboardingState.phase === 'CONNECTED_DASHBOARD' && onboardingState.controllerUrl) {
      setStoredItem(STORAGE_CONTROLLER_URL_KEY, onboardingState.controllerUrl).catch(() => {});
    }
  }, [onboardingState.phase, onboardingState.controllerUrl]);

  const handleSelectLocale = async (next: Locale) => {
    setLocale(next);
    await setStoredItem(STORAGE_LANG_KEY, next);
  };

  const handleChangeBleMode = (next: 'virtual' | 'native') => {
    setBleMode(next);
    rebuildDeps(next, brokerUrl, controllerUrlInput);
  };

  const handleChangeBrokerUrl = (next: string) => {
    setBrokerUrl(next);
    rebuildDeps(bleMode, next, controllerUrlInput);
  };

  const handleChangeControllerUrl = (next: string) => {
    setControllerUrlInput(next);
    rebuildDeps(bleMode, brokerUrl, next);
  };

  const handleResetDemo = async () => {
    const target = controllerUrlInput.replace(/\/+$/, '');
    await fetch(`${target}/sim/reset`, { method: 'POST' }).catch(() => {});
    coordinator.returnToFirstScreen(null);
    await coordinator.startDiscovery({ autoSelectSingleController: true });
  };

  const t = useMemo(() => getDictionary(locale), [locale]);

  return (
    <SafeAreaProvider>
      <SafeAreaView style={styles.safeArea}>
        <StatusBar style="dark" />
        <ScrollView contentContainerStyle={styles.scrollContent} keyboardShouldPersistTaps="handled">
          <View style={styles.wrapper}>
            {/* Top Brand Bar + Language Switcher */}
            <View style={styles.brandBar}>
              <View>
                <Text style={styles.brandLogo}>bitXu</Text>
                <Text style={styles.brandTagline}>{t.appTagline}</Text>
              </View>
              <View style={styles.langRow}>
                {(['ca', 'es', 'en'] as Locale[]).map((code) => (
                  <TouchableOpacity
                    key={code}
                    style={[styles.langBtn, locale === code && styles.langBtnActive]}
                    onPress={() => handleSelectLocale(code)}
                  >
                    <Text style={[styles.langText, locale === code && styles.langTextActive]}>
                      {code.toUpperCase()}
                    </Text>
                  </TouchableOpacity>
                ))}
              </View>
            </View>

            {onboardingState.phase === 'CONNECTED_DASHBOARD' && onboardingState.controllerUrl ? (
              <DashboardScreen
                controllerUrl={onboardingState.controllerUrl}
                serverNameHint={onboardingState.setupStatus?.server_name}
                authToken={authToken}
                onAuthTokenChange={(tok) => {
                  setAuthToken(tok);
                  setStoredItem(STORAGE_AUTH_TOKEN_KEY, tok ?? '').catch(() => {});
                }}
                t={t}
                onStartNewOnboarding={() => {
                  coordinator.returnToFirstScreen(null);
                  coordinator.scanBluetooth({ autoSelectSingleController: false });
                }}
                onResetDemo={handleResetDemo}
              />
            ) : (
              <OnboardingFlow
                state={onboardingState}
                coordinator={coordinator}
                t={t}
                bleMode={bleMode}
                brokerUrl={brokerUrl}
                controllerUrlInput={controllerUrlInput}
                onChangeBleMode={handleChangeBleMode}
                onChangeBrokerUrl={handleChangeBrokerUrl}
                onChangeControllerUrl={handleChangeControllerUrl}
                onResetDemo={handleResetDemo}
              />
            )}
          </View>
        </ScrollView>
      </SafeAreaView>
    </SafeAreaProvider>
  );
}

const styles = StyleSheet.create({
  safeArea: {
    flex: 1,
    backgroundColor: palette.paper,
  },
  scrollContent: {
    paddingHorizontal: 16,
    paddingVertical: 18,
    alignItems: 'center',
  },
  wrapper: {
    width: '100%',
    maxWidth: 540,
    gap: 16,
  },
  brandBar: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
  },
  brandLogo: {
    fontSize: 26,
    fontWeight: '800',
    color: palette.ink,
    letterSpacing: -0.6,
  },
  brandTagline: {
    fontSize: 12,
    color: palette.inkMuted,
  },
  langRow: {
    flexDirection: 'row',
    gap: 6,
  },
  langBtn: {
    paddingHorizontal: 9,
    paddingVertical: 5,
    borderRadius: radius.pill,
    borderWidth: 1,
    borderColor: palette.border,
    backgroundColor: palette.surface,
  },
  langBtnActive: {
    borderColor: palette.emerald,
    backgroundColor: palette.emeraldLight,
  },
  langText: {
    fontSize: 11,
    fontWeight: '700',
    color: palette.inkMuted,
  },
  langTextActive: {
    color: palette.emerald,
  },
});
