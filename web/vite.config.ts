import { readdirSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { defineConfig, type Plugin } from 'vitest/config'
import vue from '@vitejs/plugin-vue'

const fonts = fileURLToPath(new URL('./src/design/fonts/', import.meta.url))

// The Open Font License requires its text to travel with every distributed
// copy of the fonts, and the built frontend is one (ADR 0026 section 5).
function fontLicences(): Plugin {
  return {
    name: 'eternia-font-licences',
    apply: 'build',
    generateBundle() {
      for (const name of readdirSync(fonts).filter((file) => file.endsWith('.txt'))) {
        this.emitFile({
          type: 'asset',
          fileName: `assets/${name}`,
          source: readFileSync(fonts + name),
        })
      }
    },
  }
}

export default defineConfig({
  plugins: [vue(), fontLicences()],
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
