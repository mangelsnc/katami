import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import SwitchPanel from './components/SwitchPanel.vue'
import en from './locales/en.json'
import es from './locales/es.json'
import { createAppI18n, type Locale } from './i18n'
import type { SwitchState } from './api'

type Call = { url: string; method: string }

const DAY = 86_400

const ON_TRACK: SwitchState = {
  lastCheckIn: 20_000 * DAY,
  activeStep: { order: 1, provider: 'primary-mail', channel: 'mail' },
  nextSend: 20_005 * DAY,
  undelivered: false,
  undeliveredProviders: [],
  finalGraceEndsAt: null,
  activated: false,
}

const UNDELIVERED: SwitchState = {
  ...ON_TRACK,
  activeStep: { order: 2, provider: 'backup-sms', channel: 'sms' },
  undelivered: true,
  undeliveredProviders: ['primary-mail'],
}

const ACTIVATED: SwitchState = {
  ...ON_TRACK,
  activeStep: { order: 2, provider: 'backup-sms', channel: 'sms' },
  nextSend: null,
  activated: true,
}

function reply(status: number, body: unknown = {}): Promise<Response> {
  return Promise.resolve({
    ok: status < 400,
    status,
    json: () => Promise.resolve(body),
  } as Response)
}

// Stubbed on the wire rather than through ./api, so the test sees the request
// the button really sends.
function stubFetch(state: SwitchState): Call[] {
  const calls: Call[] = []
  vi.stubGlobal('fetch', (url: string, init?: RequestInit) => {
    const method = init?.method ?? 'GET'
    calls.push({ url, method })
    if (url === '/api/owner/switch' && method === 'GET') {
      return reply(200, state)
    }
    if (url === '/api/owner/check-in' && method === 'POST') {
      return reply(200, { message: 'checked in' })
    }
    return reply(404)
  })
  return calls
}

async function mountPanel(state: SwitchState, locale: Locale = 'en') {
  const calls = stubFetch(state)
  const wrapper = mount(SwitchPanel, { global: { plugins: [createAppI18n(locale)] } })
  await flushPromises()
  return { wrapper, calls }
}

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('the switch panel', () => {
  it('switch_panel_warns_on_undelivered_step', async () => {
    for (const [locale, catalogue] of [
      ['en', en],
      ['es', es],
    ] as const) {
      const { wrapper } = await mountPanel(UNDELIVERED, locale)
      const warning = wrapper.get('[data-testid="switch-undelivered"]')
      expect(warning.attributes('role')).toBe('alert')
      expect(warning.text()).toContain('primary-mail')
      expect(warning.text()).toContain(catalogue.switch.undelivered.fix)
      expect(wrapper.get('[data-testid="switch-status-label"]').text()).toBe(
        catalogue.switch.status.attention,
      )

      const quiet = await mountPanel(ON_TRACK, locale)
      expect(quiet.wrapper.find('[data-testid="switch-undelivered"]').exists()).toBe(false)
      expect(quiet.wrapper.text()).not.toContain(catalogue.switch.undelivered.fix)
    }
  })

  it('switch_panel_check_in_button_posts', async () => {
    const { wrapper, calls } = await mountPanel(ON_TRACK)
    expect(calls.filter((call) => call.method === 'POST')).toEqual([])

    await wrapper.get('[data-testid="switch-check-in"]').trigger('click')
    await flushPromises()

    expect(calls.filter((call) => call.method === 'POST')).toEqual([
      { url: '/api/owner/check-in', method: 'POST' },
    ])
    expect(wrapper.find('[data-testid="switch-checked-in"]').exists()).toBe(true)
  })

  it('switch_panel_names_each_state_in_words', async () => {
    for (const [locale, catalogue] of [
      ['en', en],
      ['es', es],
    ] as const) {
      const seen: { label: string; marker: string }[] = []
      for (const [state, expected] of [
        [ON_TRACK, catalogue.switch.status.onTrack],
        [UNDELIVERED, catalogue.switch.status.attention],
        [ACTIVATED, catalogue.switch.status.notified],
      ] as const) {
        const { wrapper } = await mountPanel(state, locale)
        const status = wrapper.get('[data-testid="switch-status"]')
        const label = status.get('[data-testid="switch-status-label"]').text()
        const marker = status.get('[data-testid="switch-marker"]').text()

        expect(label).toBe(expected)
        expect(marker).not.toBe('')
        seen.push({ label, marker })
      }
      expect(new Set(seen.map((each) => each.label)).size).toBe(3)
      expect(new Set(seen.map((each) => each.marker)).size).toBe(3)
    }
  })

  it('switch_panel_keeps_check_in_after_activation', async () => {
    const { wrapper, calls } = await mountPanel(ACTIVATED)

    expect(wrapper.get('[data-testid="switch-activated"]').text()).toContain(
      en.switch.activated.checkIn,
    )
    const button = wrapper.get('[data-testid="switch-check-in"]')
    expect(button.attributes('disabled')).toBeUndefined()

    await button.trigger('click')
    await flushPromises()
    expect(calls).toContainEqual({ url: '/api/owner/check-in', method: 'POST' })
  })

  it('switch_panel_shows_its_facts_as_dates_in_the_active_language', async () => {
    const day = new Date(20_005 * DAY * 1000)
    for (const locale of ['en', 'es'] as const) {
      const { wrapper } = await mountPanel(ON_TRACK, locale)
      expect(wrapper.get('[data-testid="switch-next-send"]').text()).toBe(
        new Intl.DateTimeFormat(locale, { dateStyle: 'long' }).format(day),
      )
    }
  })
})
