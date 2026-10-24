import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.vue'
import en from './locales/en.json'
import es from './locales/es.json'
import { createAppI18n, type Locale } from './i18n'

function mountApp(locale: Locale = 'en') {
  return mount(App, { global: { plugins: [createAppI18n(locale)] } })
}

beforeEach(() => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => new Response('', { status: 200 })),
  )
})

describe('App', () => {
  it('app_shell_renders', async () => {
    const wrapper = mountApp()

    expect(wrapper.text()).toContain(en.app.tagline)
    expect(wrapper.find('[data-testid="language-switcher"]').exists()).toBe(true)

    await vi.waitFor(() => {
      expect(wrapper.get('[data-testid="health"]').text()).toBe(en.health.reachable)
    })
    expect(fetch).toHaveBeenCalledWith('/health')
  })

  it('language_switch_changes_rendered_text', async () => {
    const wrapper = mountApp('en')
    expect(wrapper.text()).toContain(en.app.tagline)

    await wrapper.get('[data-testid="language-switcher"]').setValue('es')

    expect(wrapper.text()).toContain(es.app.tagline)
    expect(wrapper.text()).not.toContain(en.app.tagline)
    expect(document.documentElement.lang).toBe('es')
  })
})
