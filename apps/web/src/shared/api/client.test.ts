import { describe, expect, it, vi } from 'vitest';
import { ApiFailure, createClient, type Transport } from './client';

const answer = (body: unknown, status = 200) =>
  vi.fn<Transport>(async () => new Response(JSON.stringify(body), { status }));

describe('the API client', () => {
  it('marks every change with the forgery header, and reads without it', async () => {
    const transport = answer([]);
    const client = createClient(transport);
    await client.users();
    await client.stopSharing();
    expect(transport.mock.calls[0]?.[1]?.headers).not.toHaveProperty('X-AirQuiz');
    expect(transport.mock.calls[1]?.[1]?.headers).toHaveProperty('X-AirQuiz', '1');
  });

  it('keeps the server error code and issues', async () => {
    const issues = [{ path: 'title', code: 'required' }];
    const client = createClient(answer({ code: 'invalid', message: 'no', issues }, 422));
    await expect(client.users()).rejects.toMatchObject({ code: 'invalid', status: 422, issues });
  });

  it('reports a server that does not answer as offline', async () => {
    const client = createClient(async () => {
      throw new TypeError('failed to fetch');
    });
    await expect(client.users()).rejects.toMatchObject({ code: 'offline' });
  });

  it('does not trust a reply that is not its own JSON', async () => {
    const client = createClient(async () => new Response('<html>', { status: 502 }));
    const failure = await client.users().catch((error: unknown) => error);
    expect(failure).toBeInstanceOf(ApiFailure);
    expect(failure).toMatchObject({ code: 'internal', status: 502 });
  });
});
