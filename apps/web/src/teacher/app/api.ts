import { type Client, createClient, type Transport } from '@shared/api/client';

let transport: Transport = (input, init) => fetch(input, init);

/** The development mock replaces the network here; nothing else knows about it. */
export function useTransport(next: Transport) {
  transport = next;
}

export const api: Client = createClient((input, init) => transport(input, init));
