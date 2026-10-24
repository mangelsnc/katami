import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vitest/config'
import vue from '@vitejs/plugin-vue'

export default defineConfig({
  plugins: [vue()],
  build: {
    // The instance serves a content security policy without 'unsafe-inline'
    // (ADR 0019), and the module preload polyfill is emitted as an inline
    // script, so the page would refuse to run with it.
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
  },
})
