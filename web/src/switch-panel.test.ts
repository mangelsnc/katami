import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import SwitchPanel from './components/SwitchPanel.vue'
import en from './locales/en.json'
import es from './locales/es.json'
import { createAppI18n, type Locale } from './i18n'
import type { SwitchState } from './api'
import appStylesheet from './style.css?raw'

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
function stubFetch(state: SwitchState, checkInStatus = 200): Call[] {
  const calls: Call[] = []
  vi.stubGlobal('fetch', (url: string, init?: RequestInit) => {
    const method = init?.method ?? 'GET'
    calls.push({ url, method })
    if (url === '/api/owner/switch' && method === 'GET') {
      return reply(200, state)
    }
    if (url === '/api/owner/check-in' && method === 'POST') {
      return reply(checkInStatus, { message: 'checked in' })
    }
    return reply(404)
  })
  return calls
}

const mounted: VueWrapper[] = []

async function mountPanel(state: SwitchState, locale: Locale = 'en', checkInStatus = 200) {
  const calls = stubFetch(state, checkInStatus)
  const wrapper = mount(SwitchPanel, {
    attachTo: document.body,
    global: { plugins: [createAppI18n(locale)] },
  })
  mounted.push(wrapper)
  await flushPromises()
  return { wrapper, calls }
}

async function checkIn(wrapper: VueWrapper) {
  await wrapper.get('[data-testid="switch-check-in"]').trigger('click')
  await flushPromises()
}

const CATALOGUES = [
  ['en', en],
  ['es', es],
] as const

function stateModifiers(element: Element) {
  return [...element.classList].filter((name) => name.startsWith('et-switch__state--'))
}

function interpolate(template: string, values: Record<string, string>) {
  return template.replace(/\{(\w+)\}/g, (_, key: string) => values[key])
}

// The panel on track, undelivered, activated, and on track after a successful
// check-in: every state a stylesheet or an inline style could reach.
async function* walkedStates() {
  for (const state of [ON_TRACK, UNDELIVERED, ACTIVATED]) {
    yield (await mountPanel(state)).wrapper
  }
  const { wrapper } = await mountPanel(ON_TRACK)
  await checkIn(wrapper)
  yield wrapper
}

afterEach(() => {
  mounted.splice(0).forEach((wrapper) => wrapper.unmount())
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
      expect(warning.attributes('role')).toBe('status')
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
        expect(status.get('[data-testid="switch-marker"]').attributes('aria-hidden')).toBe('true')
        const modifiers = stateModifiers(status.element)
        expect(modifiers).toHaveLength(1)
        const marker = modifiers[0]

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

  it('switch_panel_is_the_design_systems_switch_status', async () => {
    for (const [locale, catalogue] of CATALOGUES) {
      for (const [state, modifier, word] of [
        [ON_TRACK, 'et-switch__state--ok', catalogue.switch.status.onTrack],
        [UNDELIVERED, 'et-switch__state--warn', catalogue.switch.status.attention],
        [ACTIVATED, 'et-switch__state--active', catalogue.switch.status.notified],
      ] as const) {
        const { wrapper } = await mountPanel(state, locale)

        const sections = wrapper.findAll('section.et-switch')
        expect(sections).toHaveLength(1)
        const section = sections[0]
        const title = section.get('h2')
        expect(title.attributes('id')).toBeTruthy()
        expect(section.attributes('aria-labelledby')).toBe(title.attributes('id'))

        const head = section.get('.et-switch__head')
        expect(head.find('h2').element).toBe(title.element)
        const stateMarker = head.get('.et-switch__state')
        expect(stateModifiers(stateMarker.element)).toEqual([modifier])
        const dot = stateMarker.get('.et-switch__dot')
        expect(dot.attributes('aria-hidden')).toBe('true')
        expect(stateMarker.text()).toBe(word)

        const button = head.get('[data-testid="switch-check-in"]')
        expect(button.text()).toBe(catalogue.switch.checkIn)
        expect(button.classes()).toContain('et-btn')
        expect(button.classes()).toContain('et-btn--secondary')
        expect(button.classes()).not.toContain('et-btn--primary')

        const facts = section.findAll('dl.et-facts')
        expect(facts).toHaveLength(1)
        const list = facts[0].element
        const terms = [...list.querySelectorAll('dt')]
        expect(terms.length).toBeGreaterThan(0)
        expect(list.querySelectorAll('dd')).toHaveLength(terms.length)
        for (const child of list.children) {
          expect(child.tagName).toBe('DIV')
          expect([...child.children].map((pair) => pair.tagName)).toEqual(['DT', 'DD'])
        }
      }
    }
  })

  it('switch_panel_callouts_follow_the_callout_page', async () => {
    for (const [locale, catalogue] of CATALOGUES) {
      const providers = 'primary-mail'

      const quiet = (await mountPanel(ON_TRACK, locale)).wrapper
      expect(quiet.findAll('.et-callout')).toHaveLength(0)

      const undelivered = (await mountPanel(UNDELIVERED, locale)).wrapper
      expect(undelivered.findAll('.et-callout')).toHaveLength(1)
      const warning = undelivered.get('.et-callout.et-callout--warning')
      expect(warning.attributes('role')).toBe('status')
      expect(warning.get('.et-callout__mark').attributes('aria-hidden')).toBe('true')
      expect(warning.get('.et-callout__title').text()).toBe(
        interpolate(catalogue.switch.undelivered.title, { providers }),
      )
      expect(warning.get('.et-callout__title').text()).toContain(providers)
      const body = warning.get('.et-callout__body').text()
      expect(body).toContain(interpolate(catalogue.switch.undelivered.consequence, { providers }))
      expect(body).toContain(catalogue.switch.undelivered.fix)

      const activated = (await mountPanel(ACTIVATED, locale)).wrapper
      expect(activated.findAll('.et-callout')).toHaveLength(1)
      const danger = activated.findAll('.et-callout--danger')
      expect(danger).toHaveLength(1)
      expect(danger[0].attributes('role')).toBe('alert')
      expect(danger[0].get('.et-callout__mark').attributes('aria-hidden')).toBe('true')
      expect(danger[0].text()).toContain(catalogue.switch.activated.checkIn)

      const checkedIn = (await mountPanel(ON_TRACK, locale)).wrapper
      await checkIn(checkedIn)
      expect(checkedIn.findAll('.et-callout')).toHaveLength(1)
      const success = checkedIn.get('.et-callout--success')
      expect(success.attributes('role')).toBe('status')
      expect(success.get('.et-callout__mark').attributes('aria-hidden')).toBe('true')
      expect(success.text()).toContain(catalogue.switch.checkedIn)

      const failed = (await mountPanel(ON_TRACK, locale, 500)).wrapper
      await checkIn(failed)
      expect(failed.findAll('.et-callout')).toHaveLength(1)
      const failure = failed.get('.et-callout--danger')
      expect(failure.attributes('role')).toBe('alert')
      expect(failure.get('.et-callout__mark').attributes('aria-hidden')).toBe('true')
      expect(failure.text()).toContain(catalogue.switch.checkInFailed)

      const worst = { ...ACTIVATED, undelivered: true, undeliveredProviders: [providers] }
      for (const status of [200, 500]) {
        const crowded = (await mountPanel(worst, locale, status)).wrapper
        await checkIn(crowded)
        expect(crowded.findAll('.et-callout').length).toBeLessThanOrEqual(2)
      }
      const activatedThenChecked = (await mountPanel(ACTIVATED, locale)).wrapper
      await checkIn(activatedThenChecked)
      expect(activatedThenChecked.findAll('.et-callout').length).toBeLessThanOrEqual(2)
    }
  })

  it('switch_panel_carries_no_inline_styling', async () => {
    let dots = 0
    for await (const wrapper of walkedStates()) {
      dots += wrapper.findAll('.et-switch__dot').length
      for (const element of [wrapper.element, ...wrapper.element.querySelectorAll('*')]) {
        const tag = element.outerHTML.slice(0, element.outerHTML.indexOf('>') + 1)
        expect(element.hasAttribute('style'), tag).toBe(false)
        for (const name of ['fill', 'stroke', 'color', 'stop-color']) {
          const value = element.getAttribute(name)
          if (value !== null) {
            expect(['currentColor', 'none'], `${name}="${value}" on ${tag}`).toContain(value)
          }
        }
      }
    }
    expect(dots).toBeGreaterThan(0)
  })
})

describe('the switch panel against the app stylesheet', () => {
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

  it('switch_panel_takes_no_rule_from_the_app_stylesheet', async () => {
    const all = selectors(sheet.sheet!.cssRules)
    expect(all.length).toBeGreaterThan(0)
    const found: string[] = []
    const rendered = new Set<string>()

    for await (const wrapper of walkedStates()) {
      const designed = [wrapper.element, ...wrapper.element.querySelectorAll('*')].filter(
        (element) => [...element.classList].some((name) => name.startsWith('et-')),
      )
      for (const kind of ['et-switch', 'et-btn', 'et-facts', 'et-callout']) {
        if (designed.some((element) => element.classList.contains(kind))) {
          rendered.add(kind)
        }
      }
      for (const selector of all) {
        for (const element of designed.filter((candidate) => candidate.matches(selector))) {
          const tag = element.outerHTML.slice(0, element.outerHTML.indexOf('>') + 1)
          found.push(`${selector} matches ${tag}`)
        }
      }
    }

    expect([...rendered].sort()).toEqual(['et-btn', 'et-callout', 'et-facts', 'et-switch'])
    expect(found).toEqual([])
  })

  // ADR 0027: a check-in after activation closes every vault, opened or not,
  // because the instance keeps no record of an unlock.
  it('switch_panel_activated_copy_closes_every_vault', async () => {
    for (const [locale, catalogue] of CATALOGUES) {
      const { wrapper } = await mountPanel(ACTIVATED, locale)
      expect(wrapper.get('[data-testid="switch-activated"]').text()).toContain(
        catalogue.switch.activated.checkIn,
      )
    }

    expect(en.switch.activated.checkIn).toBe(
      'Checking in now closes the unlock page of every vault again, including any your heirs have already opened. It cannot take back the message your heirs received, or anything they have already downloaded.',
    )
    expect(en.switch.activated.checkIn).not.toContain('as long as')
    expect(en.switch.activated.checkIn).not.toContain('opened yet')
    expect(es.switch.activated.checkIn).not.toContain('se haya abierto')
    expect(es.switch.activated.checkIn).not.toContain('ninguna bóveda')
  })
})
