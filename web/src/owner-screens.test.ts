import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.vue'
import VaultList from './components/VaultList.vue'
import en from './locales/en.json'
import es from './locales/es.json'
import { createAppI18n, type Locale } from './i18n'
import type { SwitchState, Vault } from './api'
import appStylesheet from './style.css?raw'

const hasSession = vi.fn(async () => false)
const listVaults = vi.fn(async () => [] as Vault[])
const login = vi.fn(async (_username: string, _password: string) => undefined)
const readSwitchState = vi.fn(async () => null as SwitchState | null)

vi.mock('./api', async (importOriginal) => {
  const { ApiError, loginLimits } = await importOriginal<typeof import('./api')>()
  return {
    ApiError,
    loginLimits,
    hasSession: () => hasSession(),
    listVaults: () => listVaults(),
    logout: vi.fn(async () => undefined),
    login: (username: string, password: string) => login(username, password),
    createVault: vi.fn(),
    readSwitchState: () => readSwitchState(),
    ownerCheckIn: vi.fn(),
  }
})

const VAULTS: Vault[] = [
  { id: 'a1', name: 'Family passwords', threshold: 2, total: 3 },
  { id: 'b2', name: 'Letters for the children', threshold: 3, total: 5 },
]

const ON_TRACK: SwitchState = {
  lastCheckIn: 1_700_000_000,
  activeStep: { order: 1, provider: 'primary-mail', channel: 'mail' },
  nextSend: 1_700_400_000,
  undelivered: false,
  undeliveredProviders: [],
  finalGraceEndsAt: null,
  activated: false,
}

const ACTIVATED: SwitchState = { ...ON_TRACK, nextSend: null, activated: true }

const mounted: VueWrapper[] = []

async function mountApp(locale: Locale = 'en') {
  const wrapper = mount(App, {
    attachTo: document.body,
    global: { plugins: [createAppI18n(locale)] },
  })
  mounted.push(wrapper)
  await flushPromises()
  return wrapper
}

function mountVaultList(vaults: Vault[], locale: Locale = 'en') {
  return mount(VaultList, {
    props: { vaults },
    global: { plugins: [createAppI18n(locale)] },
  })
}

function colourScheme(dark: boolean) {
  const listeners = new Set<() => void>()
  const list = {
    matches: dark,
    addEventListener: (_type: string, listener: () => void) => listeners.add(listener),
    removeEventListener: (_type: string, listener: () => void) => listeners.delete(listener),
  }
  vi.stubGlobal('matchMedia', (query: string) =>
    query === '(prefers-color-scheme: dark)'
      ? list
      : { matches: false, addEventListener: () => {}, removeEventListener: () => {} },
  )
  return {
    turn(toDark: boolean) {
      list.matches = toDark
      listeners.forEach((listener) => listener())
    },
  }
}

function interpolate(template: string, values: Record<string, number>) {
  return template.replace(/\{(\w+)\}/g, (_, key: string) => String(values[key]))
}

async function logIn(wrapper: VueWrapper) {
  await wrapper.get('[data-testid="login-username"]').setValue('owner')
  await wrapper.get('[data-testid="login-password"]').setValue('wrong')
  await wrapper.get('form').trigger('submit')
  await flushPromises()
}

beforeEach(() => {
  hasSession.mockResolvedValue(false)
  listVaults.mockResolvedValue([])
  login.mockResolvedValue(undefined)
  readSwitchState.mockResolvedValue(null)
})

afterEach(() => {
  mounted.splice(0).forEach((wrapper) => wrapper.unmount())
  vi.unstubAllGlobals()
  delete document.documentElement.dataset.theme
})

describe('the owner screens', () => {
  it('owner_screens_follow_the_colour_scheme', async () => {
    const light = colourScheme(false)
    await mountApp()
    expect(document.documentElement.dataset.theme).toBe('owner-light')

    light.turn(true)
    expect(document.documentElement.dataset.theme).toBe('owner-dark')

    light.turn(false)
    expect(document.documentElement.dataset.theme).toBe('owner-light')

    mounted.splice(0).forEach((wrapper) => wrapper.unmount())
    colourScheme(true)
    await mountApp()
    expect(document.documentElement.dataset.theme).toBe('owner-dark')
  })

  it('language_switch_is_two_pressed_buttons', async () => {
    const wrapper = await mountApp('en')

    const group = wrapper.get('[role="group"]')
    expect(group.attributes('aria-label')).toBe(en.language.label)
    const buttons = group.findAll('button')
    expect(buttons.map((button) => button.attributes('lang'))).toEqual(['en', 'es'])
    expect(buttons.map((button) => button.attributes('aria-pressed'))).toEqual(['true', 'false'])

    await buttons[1].trigger('click')

    expect(wrapper.text()).toContain(es.login.title)
    expect(wrapper.text()).toContain(es.login.lead)
    expect(wrapper.text()).not.toContain(en.login.lead)
    expect(group.attributes('aria-label')).toBe(es.language.label)
    expect(buttons.map((button) => button.attributes('aria-pressed'))).toEqual(['false', 'true'])
  })

  it('owner_header_holds_wordmark_language_and_logout', async () => {
    const loginScreen = await mountApp()
    expect(loginScreen.find('[data-testid="logout"]').exists()).toBe(false)
    expect(loginScreen.text()).not.toContain(en.app.logout)
    expect(loginScreen.find('header').exists()).toBe(false)
    mounted.splice(0).forEach((wrapper) => wrapper.unmount())

    hasSession.mockResolvedValue(true)
    listVaults.mockResolvedValue(VAULTS)
    const wrapper = await mountApp()

    const header = wrapper.get('header')
    expect(header.get('.et-wordmark').text()).toBe(en.app.name)
    expect(header.find('.et-lang').exists()).toBe(true)
    const logout = header.get('[data-testid="logout"]')
    expect(logout.element.tagName).toBe('BUTTON')
    expect(logout.text()).toBe(en.app.logout)
    expect(logout.classes()).toContain('et-btn')
    expect(logout.classes()).not.toContain('et-btn--primary')
  })

  it('login_failure_is_one_danger_callout_linked_to_the_inputs', async () => {
    login.mockRejectedValue(new Error('refused'))
    const wrapper = await mountApp()

    await logIn(wrapper)

    const callouts = wrapper.findAll('.et-callout')
    expect(callouts).toHaveLength(1)
    const callout = callouts[0]
    expect(callout.classes()).toContain('et-callout--danger')
    expect(callout.attributes('role')).toBe('alert')
    expect(callout.text()).toContain(en.login.refused)
    const id = callout.attributes('id')
    expect(id).toBeTruthy()
    for (const input of ['login-username', 'login-password']) {
      const describedBy = wrapper.get(`[data-testid="${input}"]`).attributes('aria-describedby')
      expect(describedBy?.split(/\s+/)).toContain(id)
    }
  })

  it('vault_rows_say_k_of_n_as_a_sentence', () => {
    for (const [locale, catalogue] of [
      ['en', en],
      ['es', es],
    ] as const) {
      const wrapper = mountVaultList(VAULTS, locale)
      const rows = wrapper.findAll('[data-testid="vault-row"]')
      expect(rows).toHaveLength(VAULTS.length)

      rows.forEach((row, index) => {
        const vault = VAULTS[index]
        expect(row.get('[data-testid="vault-meta"]').text()).toBe(
          interpolate(catalogue.vaults.threshold, { k: vault.threshold, n: vault.total }),
        )
        expect(row.text()).not.toMatch(/\d\s*\/\s*\d/)
        expect(row.text()).not.toMatch(/threshold/i)
      })
    }
  })

  it('vault_rows_say_all_heirs_when_every_heir_is_needed', () => {
    const vaults: Vault[] = [
      { id: 'c3', name: 'Deeds', threshold: 2, total: 2 },
      { id: 'd4', name: 'Photographs', threshold: 3, total: 3 },
      { id: 'e5', name: 'Accounts', threshold: 2, total: 4 },
    ]
    for (const [locale, catalogue, doubled] of [
      ['en', en, (n: number) => `${n} of your ${n}`],
      ['es', es, (n: number) => `${n} de tus ${n}`],
    ] as const) {
      const metas = mountVaultList(vaults, locale)
        .findAll('[data-testid="vault-meta"]')
        .map((meta) => meta.text())
      expect(metas).toHaveLength(vaults.length)

      vaults.forEach((vault, index) => {
        const k = vault.threshold
        const n = vault.total
        const partial = interpolate(catalogue.vaults.threshold, { k, n })
        if (k < n) {
          expect(metas[index]).toBe(partial)
          return
        }
        expect(metas[index]).toBe(interpolate(catalogue.vaults.thresholdAll, { n }))
        expect(metas[index]).not.toBe(partial)
        expect(metas[index]).not.toContain(doubled(n))
      })
    }
  })

  it('dashboard_has_one_primary_and_check_in_is_secondary', async () => {
    hasSession.mockResolvedValue(true)
    listVaults.mockResolvedValue(VAULTS)

    for (const state of [ON_TRACK, ACTIVATED]) {
      readSwitchState.mockResolvedValue(state)
      const wrapper = await mountApp()

      const primaries = wrapper.findAll('.et-btn--primary')
      expect(primaries).toHaveLength(1)
      expect(primaries[0].text()).toBe(en.vaults.create)

      const checkIn = wrapper.get('[data-testid="switch-check-in"]')
      expect(checkIn.classes()).toContain('et-btn')
      expect(checkIn.classes()).toContain('et-btn--secondary')
      expect(checkIn.classes()).not.toContain('et-btn--primary')

      mounted.splice(0).forEach((mountedWrapper) => mountedWrapper.unmount())
    }
  })

  it('vault_list_has_one_primary_action', () => {
    for (const vaults of [VAULTS, []]) {
      const wrapper = mountVaultList(vaults)
      const primaries = wrapper.findAll('.et-btn--primary')
      expect(primaries).toHaveLength(1)
      expect(primaries[0].text()).toBe(en.vaults.create)
    }
    expect(mountVaultList([]).find('.et-empty').text()).toContain(en.vaults.empty)
  })

  it('vault_row_lock_is_decorative_and_uses_current_colour', () => {
    const wrapper = mountVaultList(VAULTS)
    const rows = wrapper.findAll('[data-testid="vault-row"]')
    expect(rows).toHaveLength(VAULTS.length)

    for (const row of rows) {
      const svg = row.get('svg').element
      expect(svg.getAttribute('aria-hidden')).toBe('true')
      expect(svg.getAttribute('stroke')).toBe('currentColor')
      for (const element of [svg, ...svg.querySelectorAll('*')]) {
        for (const name of ['fill', 'stroke']) {
          const value = element.getAttribute(name)
          if (value !== null) {
            expect(['currentColor', 'none'], `${name}="${value}" on <${element.tagName}>`).toContain(
              value,
            )
          }
        }
      }
    }
  })
})

describe('the app stylesheet', () => {
  let sheet: HTMLStyleElement

  beforeEach(() => {
    sheet = document.createElement('style')
    sheet.textContent = appStylesheet
    document.head.append(sheet)
  })

  afterEach(() => {
    sheet.remove()
  })

  function selectors(rules: CSSRuleList): string[] {
    return [...rules].flatMap((rule) => {
      if (rule instanceof CSSStyleRule) {
        return [rule.selectorText]
      }
      return 'cssRules' in rule ? selectors((rule as CSSGroupingRule).cssRules) : []
    })
  }

  function describeElement(element: Element) {
    return element.outerHTML.slice(0, element.outerHTML.indexOf('>') + 1)
  }

  function offences(all: string[]): string[] {
    const controls = [...document.querySelectorAll('.et-btn, .et-input, .et-lang button')]
    expect(controls.length).toBeGreaterThan(0)
    return all.flatMap((selector) =>
      controls
        .filter((control) => control.matches(selector))
        .map((control) => `${selector} matches ${describeElement(control)}`),
    )
  }

  it('design_controls_take_no_rule_from_the_app_stylesheet', async () => {
    const all = selectors(sheet.sheet!.cssRules)
    expect(all.length).toBeGreaterThan(0)
    const found: string[] = []

    login.mockReturnValue(new Promise(() => {}))
    const loginScreen = await mountApp()
    await logIn(loginScreen)
    expect(loginScreen.get('[data-testid="login-submit"]').attributes('disabled')).toBeDefined()
    expect(document.querySelectorAll('.et-input')).toHaveLength(2)
    expect(all.some((selector) => document.querySelector('main')!.matches(selector))).toBe(true)
    found.push(...offences(all))
    mounted.splice(0).forEach((wrapper) => wrapper.unmount())

    for (const vaults of [VAULTS, []]) {
      hasSession.mockResolvedValue(true)
      listVaults.mockResolvedValue(vaults)
      await mountApp()
      expect(document.querySelector('header .et-lang')).not.toBeNull()
      expect(document.querySelector('[data-testid="create-vault"]')).not.toBeNull()
      found.push(...offences(all))
      mounted.splice(0).forEach((wrapper) => wrapper.unmount())
    }

    expect(found).toEqual([])
  })
})
