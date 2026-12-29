/// <reference types="vitest/config" />

import { fileURLToPath } from 'node:url';
import preact from '@preact/preset-vite';
import { defineConfig } from 'vitest/config';

const path = (p: string) => fileURLToPath(new URL(p, import.meta.url));
const api = process.env.AIRQUIZ_API ?? 'http://127.0.0.1:7319';

export default defineConfig({
  plugins: [preact()],
  resolve: { alias: { '@shared': path('./src/shared') } },
  build: {
    target: 'es2020',
    // Old school phones: keeps fallbacks and lowers newer CSS.
    cssTarget: ['chrome80', 'safari14'],
    // Two separate apps: a phone never downloads the teacher's code.
    rollupOptions: { input: { student: path('./index.html'), teacher: path('./teacher.html') } },
  },
  server: {
    proxy: {
      '/api': api,
      '/media': api,
      '/ws': { target: api, ws: true },
    },
  },
  test: { environment: 'happy-dom', include: ['src/**/*.test.{ts,tsx}'] },
});
