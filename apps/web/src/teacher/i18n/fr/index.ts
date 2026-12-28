import type { Message } from '@shared/i18n';
import type { MessageKey } from '..';
import admin from './admin';
import editor from './editor';
import library from './library';
import run from './run';

// The type makes a missing translation a build error.
const messages: Record<MessageKey, Message> = { ...library, ...editor, ...run, ...admin };

export default messages;
