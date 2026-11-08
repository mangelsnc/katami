import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.vue'
import en from './locales/en.json'
import es from './locales/es.json'
import { createAppI18n, type Locale } from './i18n'

const hasSession = vi.fn(async () => false)
const listVaults = vi.fn(async () => [] as unknown[])
const logout = vi.fn(async () => undefined)

vi.mock('./api', () => ({
  hasSession: () => hasSession(),
  listVaults: () => listVaults(),
  logout: () => logout(),
  login: vi.fn(),
  createVault: vi.fn(),
  readSwitchState: vi.fn(async () => null),
  ownerCheckIn: vi.fn(),
}))

async function mountApp(locale: Locale = 'en') {
  const wrapper = mount(App, { global: { plugins: [createAppI18n(locale)] } })
  await flushPromises()
  return wrapper
}

beforeEach(() => {
  hasSession.mockResolvedValue(false)
  listVaults.mockResolvedValue([])
})

describe('App', () => {
  it('app_shell_renders', async () => {
    const wrapper = await mountApp()

    expect(wrapper.text()).toContain(en.app.name)
    expect(wrapper.find('[data-testid="language-switcher"]').exists()).toBe(true)
  })

  it('without_a_session_the_owner_sees_the_login', async () => {
    const wrapper = await mountApp()

    expect(wrapper.find('[data-testid="login-submit"]').exists()).toBe(true)
    expect(wrapper.find('[data-testid="vault-list"]').exists()).toBe(false)
  })

  it('with_a_session_the_owner_sees_their_vaults', async () => {
    hasSession.mockResolvedValue(true)
    listVaults.mockResolvedValue([{ id: 'a1', name: 'Legacy', threshold: 2, total: 3 }])

    const wrapper = await mountApp()

    expect(wrapper.find('[data-testid="login-submit"]').exists()).toBe(false)
    expect(wrapper.get('[data-testid="vault-list"]').text()).toContain('Legacy')
  })

  it('language_switch_changes_rendered_text', async () => {
    const wrapper = await mountApp('en')
    expect(wrapper.text()).toContain(en.login.title)

    await wrapper.get('[data-testid="language-switcher"] button[lang="es"]').trigger('click')

    expect(wrapper.text()).toContain(es.login.title)
    expect(document.documentElement.lang).toBe('es')
  })
})
