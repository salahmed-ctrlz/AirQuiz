import { read, remove, write } from './storage';

/** This device's place in one quiz. */
export interface Identity {
  code: string;
  participantId: string;
  token: string;
}

/** What the person typed last time, to save them typing it again. */
export interface Details {
  name: string;
  fields: Record<string, string>;
}

const PLAY = 'airquiz.play';
const DETAILS = 'airquiz.me';

export const loadIdentity = () => read<Identity>(PLAY);
export const saveIdentity = (identity: Identity) => write(PLAY, identity);
export const forgetIdentity = () => remove(PLAY);

export const loadDetails = () => read<Details>(DETAILS) ?? { name: '', fields: {} };
export const saveDetails = (details: Details) => write(DETAILS, details);
