export const BITXU_SERVICE_UUID = '7f420001-9a1d-4d6f-9c21-626974787501';
export const CHAR_DEVICE_IDENTITY_UUID = '7f420002-9a1d-4d6f-9c21-626974787501';
export const CHAR_PROVISION_COMMAND_UUID = '7f420003-9a1d-4d6f-9c21-626974787501';
export const CHAR_PAIRING_STATUS_UUID = '7f420004-9a1d-4d6f-9c21-626974787501';

export type PairingEnvelope =
  | { kind: 'wifi_provision'; ssid: string; password: string }
  | { kind: 'bootstrap_claim'; claim_token: string; timezone?: string; locale?: string }
  | { kind: 'wifi_ack'; ok: boolean; message: string };

const MAGIC_0 = 0x42; // 'B'
const MAGIC_1 = 0x58; // 'X'
const MAX_FRAME_LEN = 64 * 1024;

const K = new Uint32Array([
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]);

function rotr(value: number, shift: number): number {
  return (value >>> shift) | (value << (32 - shift));
}

export function sha256(data: Uint8Array): Uint8Array {
  const bitLen = data.length * 8;
  const paddedLen = Math.ceil((data.length + 9) / 64) * 64;
  const padded = new Uint8Array(paddedLen);
  padded.set(data);
  padded[data.length] = 0x80;
  const view = new DataView(padded.buffer);
  view.setUint32(paddedLen - 8, Math.floor(bitLen / 0x100000000), false);
  view.setUint32(paddedLen - 4, bitLen >>> 0, false);

  const hash = new Uint32Array([
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
    0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
  ]);
  const w = new Uint32Array(64);

  for (let offset = 0; offset < paddedLen; offset += 64) {
    for (let i = 0; i < 16; i++) {
      w[i] = view.getUint32(offset + i * 4, false);
    }
    for (let i = 16; i < 64; i++) {
      const s0 = rotr(w[i - 15], 7) ^ rotr(w[i - 15], 18) ^ (w[i - 15] >>> 3);
      const s1 = rotr(w[i - 2], 17) ^ rotr(w[i - 2], 19) ^ (w[i - 2] >>> 10);
      w[i] = (w[i - 16] + s0 + w[i - 7] + s1) >>> 0;
    }

    let [a, b, c, d, e, f, g, h] = hash;
    for (let i = 0; i < 64; i++) {
      const S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
      const ch = (e & f) ^ (~e & g);
      const temp1 = (h + S1 + ch + K[i] + w[i]) >>> 0;
      const S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
      const maj = (a & b) ^ (a & c) ^ (b & c);
      const temp2 = (S0 + maj) >>> 0;

      h = g;
      g = f;
      f = e;
      e = (d + temp1) >>> 0;
      d = c;
      c = b;
      b = a;
      a = (temp1 + temp2) >>> 0;
    }

    hash[0] = (hash[0] + a) >>> 0;
    hash[1] = (hash[1] + b) >>> 0;
    hash[2] = (hash[2] + c) >>> 0;
    hash[3] = (hash[3] + d) >>> 0;
    hash[4] = (hash[4] + e) >>> 0;
    hash[5] = (hash[5] + f) >>> 0;
    hash[6] = (hash[6] + g) >>> 0;
    hash[7] = (hash[7] + h) >>> 0;
  }

  const out = new Uint8Array(32);
  const outView = new DataView(out.buffer);
  for (let i = 0; i < 8; i++) {
    outView.setUint32(i * 4, hash[i], false);
  }
  return out;
}

/**
 * Matches Rust `crates/bitxu-paird/src/ble.rs`:
 * `[2B magic "BX"][4B big-endian JSON length][JSON UTF-8 payload][32B SHA-256 digest]`
 */
export function encodeGattFrame(envelope: PairingEnvelope): Uint8Array {
  const jsonBytes = new TextEncoder().encode(JSON.stringify(envelope));
  if (jsonBytes.length > MAX_FRAME_LEN) {
    throw new Error('GATT frame exceeds 64 KB limit');
  }
  const digest = sha256(jsonBytes);
  const out = new Uint8Array(2 + 4 + jsonBytes.length + 32);
  out[0] = MAGIC_0;
  out[1] = MAGIC_1;
  new DataView(out.buffer).setUint32(2, jsonBytes.length, false);
  out.set(jsonBytes, 6);
  out.set(digest, 6 + jsonBytes.length);
  return out;
}

export function decodeGattFrame(frame: Uint8Array): PairingEnvelope {
  if (frame.length < 2 + 4 + 32) {
    throw new Error('GATT frame too short');
  }
  if (frame[0] !== MAGIC_0 || frame[1] !== MAGIC_1) {
    throw new Error('Invalid GATT magic header');
  }
  const len = new DataView(frame.buffer, frame.byteOffset, frame.byteLength).getUint32(2, false);
  if (len > MAX_FRAME_LEN || frame.length !== 2 + 4 + len + 32) {
    throw new Error('Inconsistent GATT frame length');
  }
  const payload = frame.slice(6, 6 + len);
  const expectedSig = frame.slice(6 + len);
  const actualSig = sha256(payload);
  for (let i = 0; i < 32; i++) {
    if (actualSig[i] !== expectedSig[i]) {
      throw new Error('GATT SHA-256 integrity verification failed');
    }
  }
  return JSON.parse(new TextDecoder().decode(payload)) as PairingEnvelope;
}

export function bytesToBase64(bytes: Uint8Array): string {
  const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  let result = '';
  for (let i = 0; i < bytes.length; i += 3) {
    const b0 = bytes[i];
    const b1 = i + 1 < bytes.length ? bytes[i + 1] : 0;
    const b2 = i + 2 < bytes.length ? bytes[i + 2] : 0;
    const triplet = (b0 << 16) | (b1 << 8) | b2;
    result += chars[(triplet >> 18) & 0x3f];
    result += chars[(triplet >> 12) & 0x3f];
    result += i + 1 < bytes.length ? chars[(triplet >> 6) & 0x3f] : '=';
    result += i + 2 < bytes.length ? chars[triplet & 0x3f] : '=';
  }
  return result;
}

export function base64ToBytes(b64: string): Uint8Array {
  const clean = b64.replace(/=+$/, '');
  const lookup = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  const out: number[] = [];
  for (let i = 0; i < clean.length; i += 4) {
    const c0 = lookup.indexOf(clean[i]);
    const c1 = lookup.indexOf(clean[i + 1]);
    const c2 = i + 2 < clean.length ? lookup.indexOf(clean[i + 2]) : -1;
    const c3 = i + 3 < clean.length ? lookup.indexOf(clean[i + 3]) : -1;
    if (c0 < 0 || c1 < 0) break;
    out.push((c0 << 2) | (c1 >> 4));
    if (c2 >= 0) out.push(((c1 & 0x0f) << 4) | (c2 >> 2));
    if (c3 >= 0) out.push(((c2 & 0x03) << 6) | c3);
  }
  return new Uint8Array(out);
}
