import React, { useCallback, useEffect, useState } from 'react';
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
  AgentConnectorItem,
  BitxuControllerClient,
  MediaItemRecord,
  SubscriptionSourceRecord,
} from '../services/api';
import { radius } from '../theme';

type PhoneTab = 'agent' | 'mail' | 'msg' | 'media';

interface MinimalistPhoneScreenProps {
  client: BitxuControllerClient;
  t: Dictionary;
  onExitPhone: () => void;
}

export const MinimalistPhoneScreen: React.FC<MinimalistPhoneScreenProps> = ({
  client,
  t,
  onExitPhone,
}) => {
  const [tab, setTab] = useState<PhoneTab>('agent');
  const [prompt, setPrompt] = useState('');
  const [reply, setReply] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [connectors, setConnectors] = useState<AgentConnectorItem[]>([]);
  const [media, setMedia] = useState<MediaItemRecord[]>([]);
  const [subs, setSubs] = useState<SubscriptionSourceRecord[]>([]);

  const loadData = useCallback(async () => {
    try {
      const [cRes, mRes, sRes] = await Promise.all([
        client.listAgentConnectors(),
        client.listMedia(),
        client.listSubscriptions(),
      ]);
      setConnectors(cRes.connectors);
      setMedia(mRes.items);
      setSubs(sRes.subscriptions);
    } catch {
      // Keep minimalist UI responsive offline
    }
  }, [client]);

  useEffect(() => {
    loadData();
  }, [loadData]);

  const sendVoiceTurn = async () => {
    if (!prompt.trim()) return;
    setBusy(true);
    try {
      const res = await client.agentVoiceTurn(prompt.trim());
      setReply(`${res.reply} (${res.model}${res.zero_retention ? ' · 0-retention' : ''})`);
      setPrompt('');
    } catch (err) {
      setReply(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const smtpConn = connectors.find((c) => c.id === 'smtp');
  const msgConns = connectors.filter((c) => c.kind === 'messaging');

  return (
    <View style={styles.phoneShell}>
      <View style={styles.phoneHeader}>
        <View>
          <Text style={styles.phoneTitle}>Bitxu Phone</Text>
          <Text style={styles.phoneSub}>Zero trackers · Essencial</Text>
        </View>
        <TouchableOpacity style={styles.exitBtn} onPress={onExitPhone}>
          <Text style={styles.exitBtnText}>{t.exitPhoneBtn}</Text>
        </TouchableOpacity>
      </View>

      <View style={styles.dock}>
        {(
          [
            ['agent', t.phoneAgentTab],
            ['mail', t.phoneMailTab],
            ['msg', t.phoneMsgTab],
            ['media', t.phoneMediaTab],
          ] as Array<[PhoneTab, string]>
        ).map(([id, label]) => (
          <TouchableOpacity
            key={id}
            style={[styles.dockBtn, tab === id && styles.dockBtnActive]}
            onPress={() => setTab(id)}
          >
            <Text style={[styles.dockText, tab === id && styles.dockTextActive]}>{label}</Text>
          </TouchableOpacity>
        ))}
      </View>

      {tab === 'agent' && (
        <View style={styles.card}>
          <Text style={styles.cardTitle}>{t.askAgentTitle}</Text>
          <TextInput
            style={styles.input}
            value={prompt}
            onChangeText={setPrompt}
            placeholder={t.askAgentPlaceholder}
            placeholderTextColor="#94A3B8"
          />
          <TouchableOpacity style={styles.amberBtn} onPress={sendVoiceTurn} disabled={busy}>
            {busy ? (
              <ActivityIndicator color="#070B14" />
            ) : (
              <Text style={styles.amberBtnText}>{t.voiceTurnBtn}</Text>
            )}
          </TouchableOpacity>
          {reply && <Text style={styles.replyText}>{reply}</Text>}
        </View>
      )}

      {tab === 'mail' && (
        <View style={styles.card}>
          <Text style={styles.cardTitle}>{t.phoneMailTab} (SMTP)</Text>
          <Text style={styles.muted}>
            {smtpConn ? `${smtpConn.status.toUpperCase()} · ${smtpConn.endpoint}` : 'SMTP no configurat'}
          </Text>
        </View>
      )}

      {tab === 'msg' && (
        <View style={styles.card}>
          <Text style={styles.cardTitle}>{t.phoneMsgTab} (WhatsApp / Telegram)</Text>
          {msgConns.map((c) => (
            <View key={c.id} style={styles.row}>
              <Text style={styles.bold}>{c.id}</Text>
              <Text style={styles.muted}>
                {c.status} · {c.endpoint}
              </Text>
            </View>
          ))}
        </View>
      )}

      {tab === 'media' && (
        <View style={styles.card}>
          <Text style={styles.cardTitle}>{t.phoneMediaTab}</Text>
          <Text style={styles.muted}>Media: {media.length} · Feeds: {subs.length}</Text>
          {subs.map((s) => (
            <View key={s.id} style={styles.row}>
              <View style={{ flex: 1 }}>
                <Text style={styles.bold}>{s.title}</Text>
                <Text style={styles.muted}>
                  {s.kind} · {s.downloaded_items.length} offline
                </Text>
              </View>
              <TouchableOpacity
                style={styles.miniBtn}
                onPress={async () => {
                  await client.downloadSubscription(s.id);
                  await loadData();
                }}
              >
                <Text style={styles.miniBtnText}>{t.downloadFeedBtn}</Text>
              </TouchableOpacity>
            </View>
          ))}
        </View>
      )}
    </View>
  );
};

const styles = StyleSheet.create({
  phoneShell: {
    backgroundColor: '#050811',
    borderRadius: radius.lg,
    padding: 16,
    gap: 14,
  },
  phoneHeader: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
  },
  phoneTitle: { color: '#F8FAFC', fontSize: 20, fontWeight: '800' },
  phoneSub: { color: '#94A3B8', fontSize: 12 },
  exitBtn: {
    borderWidth: 1,
    borderColor: '#334155',
    borderRadius: radius.pill,
    paddingHorizontal: 10,
    paddingVertical: 6,
  },
  exitBtnText: { color: '#F8FAFC', fontSize: 12, fontWeight: '600' },
  dock: { flexDirection: 'row', gap: 6 },
  dockBtn: {
    flex: 1,
    backgroundColor: '#0F172A',
    borderWidth: 1,
    borderColor: '#1E293B',
    borderRadius: radius.md,
    paddingVertical: 10,
    alignItems: 'center',
  },
  dockBtnActive: { borderColor: '#F59E0B' },
  dockText: { color: '#94A3B8', fontSize: 12, fontWeight: '700' },
  dockTextActive: { color: '#F59E0B' },
  card: {
    backgroundColor: '#0F172A',
    borderWidth: 1,
    borderColor: '#1E293B',
    borderRadius: radius.md,
    padding: 14,
    gap: 10,
  },
  cardTitle: { color: '#F8FAFC', fontSize: 15, fontWeight: '700' },
  bold: { color: '#F8FAFC', fontSize: 13, fontWeight: '600' },
  muted: { color: '#94A3B8', fontSize: 12 },
  input: {
    backgroundColor: '#070B14',
    color: '#F8FAFC',
    borderWidth: 1,
    borderColor: '#334155',
    borderRadius: radius.md,
    paddingHorizontal: 12,
    paddingVertical: 10,
    fontSize: 14,
  },
  amberBtn: {
    backgroundColor: '#F59E0B',
    borderRadius: radius.md,
    paddingVertical: 11,
    alignItems: 'center',
  },
  amberBtnText: { color: '#070B14', fontWeight: '800', fontSize: 13 },
  replyText: { color: '#E2E8F0', fontSize: 13, lineHeight: 19 },
  row: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    borderTopWidth: 1,
    borderTopColor: '#1E293B',
    paddingTop: 8,
    gap: 8,
  },
  miniBtn: {
    backgroundColor: '#1E293B',
    borderRadius: radius.sm,
    paddingHorizontal: 10,
    paddingVertical: 6,
  },
  miniBtnText: { color: '#F59E0B', fontSize: 11, fontWeight: '700' },
});
