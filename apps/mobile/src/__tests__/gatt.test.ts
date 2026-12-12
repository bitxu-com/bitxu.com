import { describe, expect, it } from 'vitest';
import {
  base64ToBytes,
  bytesToBase64,
  decodeGattFrame,
  encodeGattFrame,
  PairingEnvelope,
} from '../protocol/gatt';

describe('Bitxu binary GATT frame codec', () => {
  it('encodes and decodes wifi_provision frames with SHA-256 verification', () => {
    const env: PairingEnvelope = {
      kind: 'wifi_provision',
      ssid: 'CasaBitxu-5G',
      password: 'sobirania-segura',
    };
    const frame = encodeGattFrame(env);
    expect(String.fromCharCode(frame[0], frame[1])).toBe('BX');

    const decoded = decodeGattFrame(frame);
    expect(decoded).toEqual(env);

    const roundtrip = decodeGattFrame(base64ToBytes(bytesToBase64(frame)));
    expect(roundtrip).toEqual(env);
  });

  it('rejects frames with tampered payload bytes', () => {
    const frame = encodeGattFrame({
      kind: 'bootstrap_claim',
      claim_token: 'claim-abc-123',
      timezone: 'Europe/Madrid',
      locale: 'ca',
    });
    const corrupted = new Uint8Array(frame);
    corrupted[10] ^= 0xff;
    expect(() => decodeGattFrame(corrupted)).toThrow(/SHA-256/);
  });
});
