import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiError, BitxuControllerClient } from '../services/api';

describe('BitxuControllerClient JWT & AI/TLS endpoints', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('injects Authorization Bearer header and throws ApiError(401) cleanly', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce({
        ok: false,
        status: 401,
        text: async () => JSON.stringify({ error: 'unauthorized' }),
      })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        text: async () => JSON.stringify({ providers: [{ id: 'zr', zero_retention: true }] }),
      });
    vi.stubGlobal('fetch', fetchMock);

    const client = new BitxuControllerClient('http://127.0.0.1:8080');
    await expect(client.listLlmProviders()).rejects.toMatchObject({
      status: 401,
    });

    client.setAuthToken('jwt-token-xyz');
    const res = await client.listLlmProviders();
    expect(res.providers).toHaveLength(1);
    const secondCallInit = fetchMock.mock.calls[1][1] as RequestInit;
    expect((secondCallInit.headers as Record<string, string>).Authorization).toBe(
      'Bearer jwt-token-xyz',
    );
  });
});
