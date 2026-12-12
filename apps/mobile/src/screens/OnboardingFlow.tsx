import React, { useState } from 'react';
import {
  ActivityIndicator,
  StyleSheet,
  Text,
  TextInput,
  TouchableOpacity,
  View,
} from 'react-native';
import { Dictionary } from '../i18n';
import {
  OnboardingCoordinator,
  OnboardingState,
  WaitingSubStep,
} from '../state/onboardingMachine';
import { palette, radius } from '../theme';

interface OnboardingFlowProps {
  state: OnboardingState;
  coordinator: OnboardingCoordinator;
  t: Dictionary;
  bleMode: 'virtual' | 'native';
  brokerUrl: string;
  controllerUrlInput: string;
  onChangeBleMode: (mode: 'virtual' | 'native') => void;
  onChangeBrokerUrl: (url: string) => void;
  onChangeControllerUrl: (url: string) => void;
  onResetDemo: () => Promise<void>;
}

const WAITING_ORDER: WaitingSubStep[] = [
  'sending_ble',
  'waiting_ble_ack',
  'server_booting_wifi',
  'verifying_wifi',
];

export const OnboardingFlow: React.FC<OnboardingFlowProps> = ({
  state,
  coordinator,
  t,
  bleMode,
  brokerUrl,
  controllerUrlInput,
  onChangeBleMode,
  onChangeBrokerUrl,
  onChangeControllerUrl,
  onResetDemo,
}) => {
  const [showPassword, setShowPassword] = useState(false);
  const [showAdvanced, setShowAdvanced] = useState(false);

  // Post-Wi-Fi standard configuration state
  const [serverName, setServerName] = useState('Bitxu Casa');
  const [localDomain, setLocalDomain] = useState(
    state.setupStatus?.local_domain || 'bitxu.home',
  );
  const [adminUsername, setAdminUsername] = useState('eric');
  const [adminEmail, setAdminEmail] = useState('eric@bitxu.home');
  const [adminPassword, setAdminPassword] = useState('');

  const waitingIndex = WAITING_ORDER.indexOf(state.waitingStep);

  const renderErrorBanner = () => {
    if (!state.errorBanner) return null;
    return (
      <View style={styles.errorCard}>
        <Text style={styles.errorTitle}>{t.errorTitle}</Text>
        <Text style={styles.errorBody}>{state.errorBanner}</Text>
      </View>
    );
  };

  const renderWaitingRow = (step: WaitingSubStep, label: string, idx: number) => {
    const completed = waitingIndex > idx;
    const active = waitingIndex === idx;
    return (
      <View key={step} style={styles.stepRow}>
        <View
          style={[
            styles.stepIndicator,
            completed && styles.stepIndicatorDone,
            active && styles.stepIndicatorActive,
          ]}
        >
          {active ? (
            <ActivityIndicator size="small" color={palette.emerald} />
          ) : (
            <Text style={[styles.stepIndicatorText, completed && styles.stepIndicatorDoneText]}>
              {completed ? '✓' : String(idx + 1)}
            </Text>
          )}
        </View>
        <Text style={[styles.stepLabel, active && styles.stepLabelActive]}>{label}</Text>
      </View>
    );
  };

  return (
    <View style={styles.container}>
      {renderErrorBanner()}

      {state.phase === 'CHECKING_WIFI' && (
        <View style={styles.card}>
          <ActivityIndicator size="large" color={palette.emerald} style={styles.loader} />
          <Text style={styles.title}>{t.checkingWifiTitle}</Text>
          <Text style={styles.subtitle}>{t.checkingWifiDesc}</Text>
        </View>
      )}

      {state.phase === 'SCANNING_BLE' && (
        <View style={styles.card}>
          <View style={styles.badgeRow}>
            <View style={styles.amberPill}>
              <Text style={styles.amberPillText}>{t.bleControllerBadge}</Text>
            </View>
          </View>
          <Text style={styles.title}>{t.scanningBleTitle}</Text>
          <Text style={styles.subtitle}>{t.scanningBleDesc}</Text>

          {state.discoveredControllers.length > 0 ? (
            <View style={styles.listBlock}>
              <Text style={styles.sectionLabel}>{t.bleControllersTitle}</Text>
              <Text style={styles.hint}>{t.selectControllerHint}</Text>
              {state.discoveredControllers.map((ctrl) => (
                <TouchableOpacity
                  key={ctrl.peer_id}
                  style={styles.deviceCard}
                  onPress={() => coordinator.selectController(ctrl)}
                >
                  <View style={styles.deviceHeader}>
                    <Text style={styles.deviceName}>{ctrl.peer_id}</Text>
                    <View style={styles.emeraldPill}>
                      <Text style={styles.emeraldPillText}>{ctrl.state}</Text>
                    </View>
                  </View>
                  <Text style={styles.deviceMeta}>
                    {ctrl.role} · {ctrl.transport_mode}
                  </Text>
                </TouchableOpacity>
              ))}
            </View>
          ) : (
            <View style={styles.emptyBox}>
              <Text style={styles.emptyText}>{t.errorNoBleController}</Text>
            </View>
          )}

          <TouchableOpacity
            style={styles.secondaryBtn}
            onPress={() => coordinator.startDiscovery({ autoSelectSingleController: false })}
          >
            <Text style={styles.secondaryBtnText}>{t.noServerFoundBtn}</Text>
          </TouchableOpacity>
        </View>
      )}

      {state.phase === 'WIFI_CREDENTIALS_FORM' && (
        <View style={styles.card}>
          <View style={styles.rowBetween}>
            <View style={styles.emeraldPill}>
              <Text style={styles.emeraldPillText}>
                BLE · {state.selectedController?.peer_id || 'bitxu-controller'}
              </Text>
            </View>
            <TouchableOpacity onPress={() => coordinator.returnToFirstScreen(null)}>
              <Text style={styles.linkText}>{t.backToScan}</Text>
            </TouchableOpacity>
          </View>

          <Text style={[styles.title, { marginTop: 12 }]}>{t.onboardingBoardTitle}</Text>
          <Text style={styles.subtitle}>{t.onboardingBoardSubtitle}</Text>

          {state.wifiInfo?.currentSsid && (
            <View style={styles.currentWifiBox}>
              <View style={{ flex: 1 }}>
                <Text style={styles.currentWifiLabel}>{t.currentWifiBadge}</Text>
                <Text style={styles.currentWifiValue}>{state.wifiInfo.currentSsid}</Text>
              </View>
              <TouchableOpacity
                style={styles.useCurrentBtn}
                onPress={() => coordinator.useCurrentWifiSsid()}
              >
                <Text style={styles.useCurrentBtnText}>{t.useCurrentWifi}</Text>
              </TouchableOpacity>
            </View>
          )}

          <Text style={styles.inputLabel}>{t.wifiSsidLabel}</Text>
          <TextInput
            style={styles.input}
            value={state.ssid}
            onChangeText={(v) => coordinator.updateField({ ssid: v })}
            placeholder={t.wifiSsidPlaceholder}
            placeholderTextColor={palette.inkMuted}
            autoCapitalize="none"
            autoCorrect={false}
          />

          <Text style={styles.inputLabel}>{t.wifiPasswordLabel}</Text>
          <View style={styles.passwordRow}>
            <TextInput
              style={[styles.input, { flex: 1, marginBottom: 0 }]}
              value={state.password}
              onChangeText={(v) => coordinator.updateField({ password: v })}
              placeholder={t.wifiPasswordPlaceholder}
              placeholderTextColor={palette.inkMuted}
              secureTextEntry={!showPassword}
              autoCapitalize="none"
              autoCorrect={false}
            />
            <TouchableOpacity
              style={styles.togglePwdBtn}
              onPress={() => setShowPassword((prev) => !prev)}
            >
              <Text style={styles.togglePwdText}>
                {showPassword ? t.hidePassword : t.showPassword}
              </Text>
            </TouchableOpacity>
          </View>

          <TouchableOpacity
            style={styles.primaryBtn}
            onPress={() => coordinator.submitWifiCredentials()}
          >
            <Text style={styles.primaryBtnText}>{t.sendWifiBleBtn}</Text>
          </TouchableOpacity>
        </View>
      )}

      {state.phase === 'PROVISIONING_BLE_AND_WAITING' && (
        <View style={styles.card}>
          <ActivityIndicator size="large" color={palette.emerald} style={styles.loader} />
          <Text style={styles.title}>{t.waitingTitle}</Text>
          <Text style={styles.subtitle}>{t.waitingSubtitle}</Text>

          <View style={styles.stepsContainer}>
            {renderWaitingRow('sending_ble', t.stepSendBle, 0)}
            {renderWaitingRow('waiting_ble_ack', t.stepBleAck, 1)}
            {renderWaitingRow('server_booting_wifi', t.stepServerBoot, 2)}
            {renderWaitingRow('verifying_wifi', t.stepWifiDetect, 3)}
          </View>

          {state.statusMessage && (
            <View style={styles.infoNote}>
              <Text style={styles.infoNoteText}>{state.statusMessage}</Text>
            </View>
          )}
        </View>
      )}

      {state.phase === 'POST_WIFI_SETUP' && (
        <View style={styles.card}>
          <View style={styles.emeraldPill}>
            <Text style={styles.emeraldPillText}>
              {t.wifiConnectedBadge}
              {state.setupStatus?.wifi_ssid ? ` · ${state.setupStatus.wifi_ssid}` : ''}
            </Text>
          </View>

          <Text style={[styles.title, { marginTop: 12 }]}>{t.postSetupTitle}</Text>
          <Text style={styles.subtitle}>{t.postSetupSubtitle}</Text>

          <Text style={styles.inputLabel}>{t.serverNameLabel}</Text>
          <TextInput
            style={styles.input}
            value={serverName}
            onChangeText={setServerName}
            placeholder="Bitxu Casa"
            placeholderTextColor={palette.inkMuted}
          />

          <Text style={styles.inputLabel}>{t.localDomainLabel}</Text>
          <TextInput
            style={styles.input}
            value={localDomain}
            onChangeText={setLocalDomain}
            placeholder="bitxu.home"
            placeholderTextColor={palette.inkMuted}
            autoCapitalize="none"
          />

          <Text style={styles.inputLabel}>{t.adminUserLabel}</Text>
          <TextInput
            style={styles.input}
            value={adminUsername}
            onChangeText={setAdminUsername}
            placeholder="eric"
            placeholderTextColor={palette.inkMuted}
            autoCapitalize="none"
          />

          <Text style={styles.inputLabel}>{t.adminEmailLabel}</Text>
          <TextInput
            style={styles.input}
            value={adminEmail}
            onChangeText={setAdminEmail}
            placeholder="eric@bitxu.home"
            placeholderTextColor={palette.inkMuted}
            autoCapitalize="none"
            keyboardType="email-address"
          />

          <Text style={styles.inputLabel}>{t.adminPassLabel}</Text>
          <TextInput
            style={styles.input}
            value={adminPassword}
            onChangeText={setAdminPassword}
            placeholder="••••••••"
            placeholderTextColor={palette.inkMuted}
            secureTextEntry
            autoCapitalize="none"
          />

          <TouchableOpacity
            style={[styles.primaryBtn, state.submittingSetup && styles.btnDisabled]}
            disabled={state.submittingSetup}
            onPress={() =>
              coordinator.submitPostWifiSetup({
                serverName,
                localDomain,
                adminUsername,
                adminEmail,
                adminPassword,
              })
            }
          >
            <Text style={styles.primaryBtnText}>
              {state.submittingSetup ? '...' : t.finishSetupBtn}
            </Text>
          </TouchableOpacity>
        </View>
      )}

      {/* Collapsible simulator & advanced transport panel */}
      <View style={styles.advancedBox}>
        <TouchableOpacity onPress={() => setShowAdvanced((v) => !v)}>
          <Text style={styles.advancedToggle}>
            {showAdvanced ? '▾ ' : '▸ '}
            {t.simulatorAdvancedToggle}
          </Text>
        </TouchableOpacity>
        {showAdvanced && (
          <View style={styles.advancedBody}>
            <View style={styles.modeRow}>
              <TouchableOpacity
                style={[styles.modeChip, bleMode === 'virtual' && styles.modeChipActive]}
                onPress={() => onChangeBleMode('virtual')}
              >
                <Text
                  style={[
                    styles.modeChipText,
                    bleMode === 'virtual' && styles.modeChipTextActive,
                  ]}
                >
                  {t.bleModeVirtual}
                </Text>
              </TouchableOpacity>
              <TouchableOpacity
                style={[styles.modeChip, bleMode === 'native' && styles.modeChipActive]}
                onPress={() => onChangeBleMode('native')}
              >
                <Text
                  style={[
                    styles.modeChipText,
                    bleMode === 'native' && styles.modeChipTextActive,
                  ]}
                >
                  {t.bleModeNative}
                </Text>
              </TouchableOpacity>
            </View>

            {bleMode === 'virtual' && (
              <>
                <Text style={styles.inputLabel}>{t.bleBrokerUrlLabel}</Text>
                <TextInput
                  style={styles.input}
                  value={brokerUrl}
                  onChangeText={onChangeBrokerUrl}
                  autoCapitalize="none"
                />
              </>
            )}

            <Text style={styles.inputLabel}>{t.controllerUrlLabel}</Text>
            <TextInput
              style={styles.input}
              value={controllerUrlInput}
              onChangeText={onChangeControllerUrl}
              autoCapitalize="none"
            />

            <TouchableOpacity style={styles.resetDemoBtn} onPress={onResetDemo}>
              <Text style={styles.resetDemoText}>{t.resetDemoBtn}</Text>
            </TouchableOpacity>
          </View>
        )}
      </View>
    </View>
  );
};

const styles = StyleSheet.create({
  container: { gap: 16 },
  card: {
    backgroundColor: palette.surface,
    borderRadius: radius.lg,
    borderWidth: 1,
    borderColor: palette.border,
    padding: 20,
  },
  loader: { marginVertical: 12 },
  title: {
    fontSize: 20,
    fontWeight: '700',
    color: palette.ink,
    marginBottom: 6,
  },
  subtitle: {
    fontSize: 14,
    lineHeight: 20,
    color: palette.inkMuted,
    marginBottom: 14,
  },
  badgeRow: { flexDirection: 'row', marginBottom: 10 },
  rowBetween: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 8,
  },
  amberPill: {
    alignSelf: 'flex-start',
    backgroundColor: palette.amberLight,
    borderRadius: radius.pill,
    paddingHorizontal: 10,
    paddingVertical: 4,
  },
  amberPillText: { fontSize: 12, fontWeight: '600', color: palette.amber },
  emeraldPill: {
    alignSelf: 'flex-start',
    backgroundColor: palette.emeraldLight,
    borderColor: palette.emeraldBorder,
    borderWidth: 1,
    borderRadius: radius.pill,
    paddingHorizontal: 10,
    paddingVertical: 4,
  },
  emeraldPillText: { fontSize: 12, fontWeight: '600', color: palette.emerald },
  listBlock: { marginTop: 6, marginBottom: 12, gap: 8 },
  sectionLabel: { fontSize: 13, fontWeight: '700', color: palette.ink },
  hint: { fontSize: 12, color: palette.inkMuted },
  deviceCard: {
    borderWidth: 1,
    borderColor: palette.emeraldBorder,
    backgroundColor: palette.emeraldLight,
    borderRadius: radius.md,
    padding: 14,
  },
  deviceHeader: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
  },
  deviceName: { fontSize: 16, fontWeight: '700', color: palette.ink },
  deviceMeta: { fontSize: 12, color: palette.inkMuted, marginTop: 4 },
  emptyBox: {
    backgroundColor: palette.surfaceMuted,
    borderRadius: radius.md,
    padding: 14,
    marginBottom: 12,
  },
  emptyText: { fontSize: 13, color: palette.inkMuted, textAlign: 'center' },
  currentWifiBox: {
    flexDirection: 'row',
    alignItems: 'center',
    backgroundColor: palette.emeraldLight,
    borderWidth: 1,
    borderColor: palette.emeraldBorder,
    borderRadius: radius.md,
    padding: 12,
    marginBottom: 16,
    gap: 10,
  },
  currentWifiLabel: { fontSize: 11, fontWeight: '600', color: palette.emerald },
  currentWifiValue: { fontSize: 15, fontWeight: '700', color: palette.ink },
  useCurrentBtn: {
    backgroundColor: palette.emerald,
    borderRadius: radius.pill,
    paddingHorizontal: 12,
    paddingVertical: 7,
  },
  useCurrentBtnText: { fontSize: 12, fontWeight: '700', color: '#FFFFFF' },
  inputLabel: {
    fontSize: 12,
    fontWeight: '600',
    color: palette.ink,
    marginBottom: 6,
  },
  input: {
    backgroundColor: palette.paper,
    borderWidth: 1,
    borderColor: palette.border,
    borderRadius: radius.md,
    paddingHorizontal: 12,
    paddingVertical: 10,
    fontSize: 15,
    color: palette.ink,
    marginBottom: 14,
  },
  passwordRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
    marginBottom: 18,
  },
  togglePwdBtn: {
    backgroundColor: palette.surfaceMuted,
    borderRadius: radius.md,
    paddingHorizontal: 12,
    paddingVertical: 11,
  },
  togglePwdText: { fontSize: 13, fontWeight: '600', color: palette.ink },
  primaryBtn: {
    backgroundColor: palette.emerald,
    borderRadius: radius.md,
    paddingVertical: 14,
    alignItems: 'center',
  },
  btnDisabled: { opacity: 0.6 },
  primaryBtnText: { color: '#FFFFFF', fontSize: 15, fontWeight: '700' },
  secondaryBtn: {
    borderWidth: 1,
    borderColor: palette.border,
    backgroundColor: palette.paper,
    borderRadius: radius.md,
    paddingVertical: 12,
    alignItems: 'center',
  },
  secondaryBtnText: { color: palette.ink, fontSize: 14, fontWeight: '600' },
  linkText: { color: palette.emerald, fontSize: 13, fontWeight: '600' },
  stepsContainer: { gap: 12, marginTop: 8 },
  stepRow: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  stepIndicator: {
    width: 28,
    height: 28,
    borderRadius: 14,
    backgroundColor: palette.surfaceMuted,
    alignItems: 'center',
    justifyContent: 'center',
  },
  stepIndicatorActive: {
    backgroundColor: palette.emeraldLight,
    borderWidth: 1,
    borderColor: palette.emerald,
  },
  stepIndicatorDone: { backgroundColor: palette.emerald },
  stepIndicatorText: { fontSize: 12, fontWeight: '700', color: palette.inkMuted },
  stepIndicatorDoneText: { color: '#FFFFFF' },
  stepLabel: { flex: 1, fontSize: 14, color: palette.inkMuted },
  stepLabelActive: { color: palette.ink, fontWeight: '600' },
  infoNote: {
    marginTop: 14,
    backgroundColor: palette.emeraldLight,
    borderRadius: radius.md,
    padding: 10,
  },
  infoNoteText: { fontSize: 13, color: palette.emerald },
  errorCard: {
    backgroundColor: palette.dangerLight,
    borderWidth: 1,
    borderColor: palette.dangerBorder,
    borderRadius: radius.md,
    padding: 14,
  },
  errorTitle: { fontSize: 14, fontWeight: '700', color: palette.danger, marginBottom: 4 },
  errorBody: { fontSize: 13, color: palette.ink },
  advancedBox: {
    backgroundColor: palette.surface,
    borderRadius: radius.md,
    borderWidth: 1,
    borderColor: palette.border,
    padding: 14,
  },
  advancedToggle: { fontSize: 13, fontWeight: '600', color: palette.inkMuted },
  advancedBody: { marginTop: 12 },
  modeRow: { flexDirection: 'row', gap: 8, marginBottom: 12 },
  modeChip: {
    flex: 1,
    paddingVertical: 8,
    paddingHorizontal: 10,
    borderRadius: radius.md,
    borderWidth: 1,
    borderColor: palette.border,
    backgroundColor: palette.paper,
    alignItems: 'center',
  },
  modeChipActive: {
    borderColor: palette.emerald,
    backgroundColor: palette.emeraldLight,
  },
  modeChipText: { fontSize: 12, fontWeight: '600', color: palette.inkMuted },
  modeChipTextActive: { color: palette.emerald },
  resetDemoBtn: {
    borderWidth: 1,
    borderColor: palette.dangerBorder,
    backgroundColor: palette.dangerLight,
    borderRadius: radius.md,
    paddingVertical: 10,
    alignItems: 'center',
  },
  resetDemoText: { fontSize: 13, fontWeight: '600', color: palette.danger },
});
