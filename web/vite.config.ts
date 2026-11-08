import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vitest/config'
import vue from '@vitejs/plugin-vue'

export default defineConfig({
  plugins: [vue()],
  build: {
    // The instance serves a content security policy without 'unsafe-inline'
    // (ADR 0019). Vite versions that ship the module preload polyfill emit it
    // as an inline script, which such a policy refuses; this one does not, so
    // the setting is held against a future upgrade rather than a present bug.
    modulePreload: { polyfill: false },
    // Inlined assets become data: URIs, which the policy's img-src and
    // font-src do not allow either.
    assetsInlineLimit: 0,
    cssCodeSplit: false,
  },
  test: {
    environment: 'jsdom',
    root: fileURLToPath(new URL('.', import.meta.url)),
    include: ['src/**/*.test.ts'],
    setupFiles: ['src/test-setup.ts'],
    // Vitest empties every stylesheet by default, ?raw included; the tests
    // that read style.css's and the design bundle's rules need their real text.
    css: { include: [/src\/style\.css/, /src\/design\/bundle\.css/] },
  },
})
