import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.vue'
import en from './locales/en.json'
import es from './locales/es.json'
import { createAppI18n, type Locale } from './i18n'

type Call = { url: string; method: string }

function reply(status: number): Promise<Response> {
  return Promise.resolve({
    ok: status < 400,
    status,
    json: () => Promise.resolve({}),
  } as Response)
}

// fetch is stubbed on the wire rather than through ./api, so a request sent
// any other way is recorded too.
function stubFetch(answers: { read?: number; confirm?: () => Promise<Response> } = {}): Call[] {
  const calls: Call[] = []
  vi.stubGlobal('fetch', (url: string, init?: RequestInit) => {
    const method = init?.method ?? 'GET'
    calls.push({ url, method })
    if (!url.startsWith('/api/check-in/')) {
      return reply(401)
    }
    if (method === 'POST') {
      return answers.confirm ? answers.confirm() : reply(204)
    }
    return reply(answers.read ?? 200)
  })
  return calls
}

const READ: Call = { url: '/api/check-in/a-token', method: 'GET' }
const POST: Call = { url: '/api/check-in/a-token', method: 'POST' }

async function settle() {
  await flushPromises()
  await vi.runAllTimersAsync()
  await flushPromises()
}

async function mountCheckIn(locale: Locale = 'en') {
  const wrapper = mount(App, { global: { plugins: [createAppI18n(locale)] } })
  await settle()
  return wrapper
}

function posts(calls: Call[]): Call[] {
  return calls.filter((call) => call.method === 'POST')
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'setInterval', 'clearInterval'] })
  window.history.replaceState(null, '', '/check-in/a-token')
})

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
  window.history.replaceState(null, '', '/')
})

describe('the check-in page', () => {
  it('check_in_page_sends_only_a_read_on_load', async () => {
    const calls = stubFetch()

    await mountCheckIn()

    expect(calls).toEqual([READ])
  })

  it('check_in_page_posts_only_on_button', async () => {
    const calls = stubFetch()
    const wrapper = await mountCheckIn()
    expect(posts(calls)).toEqual([])

    await wrapper.get('[data-testid="check-in-confirm"]').trigger('click')
    await settle()
    expect(posts(calls)).toEqual([POST])

    await settle()
    expect(posts(calls)).toEqual([POST])
  })

  it('check_in_page_renders_spent_for_a_dead_link', async () => {
    const calls = stubFetch({ read: 410 })

    const wrapper = await mountCheckIn('es')

    expect(wrapper.text()).toContain(es.checkIn.spent)
    expect(wrapper.text()).not.toContain(es.checkIn.failed)
    expect(wrapper.find('[data-testid="check-in-confirm"]').exists()).toBe(false)
    expect(calls).toEqual([READ])
  })

  it('check_in_page_shows_confirmed_after_the_press', async () => {
    stubFetch()
    const wrapper = await mountCheckIn()

    await wrapper.get('[data-testid="check-in-confirm"]').trigger('click')
    await settle()

    expect(wrapper.text()).toContain(en.checkIn.confirmed)
    expect(wrapper.find('[data-testid="check-in-confirm"]').exists()).toBe(false)
  })

  it('check_in_page_retries_only_on_another_press', async () => {
    const calls = stubFetch({ confirm: () => reply(500) })
    const wrapper = await mountCheckIn()

    await wrapper.get('[data-testid="check-in-confirm"]').trigger('click')
    await settle()

    expect(wrapper.text()).toContain(en.checkIn.failed)
    expect(wrapper.find('[data-testid="check-in-confirm"]').exists()).toBe(true)
    expect(posts(calls)).toEqual([POST])

    await wrapper.get('[data-testid="check-in-confirm"]').trigger('click')
    await settle()

    expect(posts(calls)).toEqual([POST, POST])
  })

  it('check_in_page_ignores_a_second_click_in_flight', async () => {
    let answer: (response: Response) => void = () => undefined
    const calls = stubFetch({
      confirm: () =>
        new Promise<Response>((resolve) => {
          answer = resolve
        }),
    })
    const wrapper = await mountCheckIn()
    const button = wrapper.get('[data-testid="check-in-confirm"]')

    await button.trigger('click')
    await flushPromises()
    expect(button.attributes('disabled')).toBeDefined()
    await button.trigger('click')
    await flushPromises()

    expect(posts(calls)).toEqual([POST])

    answer({ ok: true, status: 204, json: () => Promise.resolve({}) } as Response)
    await settle()
    expect(posts(calls)).toEqual([POST])
  })

  it('check_in_route_shows_no_owner_screens', async () => {
    stubFetch()

    const wrapper = await mountCheckIn()

    expect(wrapper.find('[data-testid="check-in-page"]').exists()).toBe(true)
    expect(wrapper.find('[data-testid="login-submit"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="vault-list"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="logout"]').exists()).toBe(false)
  })

  it('check_in_page_switches_language', async () => {
    stubFetch()
    const wrapper = await mountCheckIn('en')

    await wrapper.get('[data-testid="language-switcher"] button[lang="es"]').trigger('click')

    expect(wrapper.text()).toContain(es.checkIn.title)
    expect(wrapper.get('[data-testid="check-in-confirm"]').text()).toBe(es.checkIn.confirm)
  })

  it('check_in_page_keeps_the_button_when_the_read_fails', async () => {
    const calls = stubFetch({ read: 500 })

    const wrapper = await mountCheckIn()

    expect(en.checkIn.unchecked).not.toBe('')
    expect(wrapper.text()).toContain(en.checkIn.unchecked)
    expect(wrapper.text()).not.toContain(en.checkIn.spent)
    expect(wrapper.text()).not.toContain(en.checkIn.failed)
    expect(wrapper.find('[data-testid="check-in-confirm"]').exists()).toBe(true)
    expect(calls).toEqual([READ])
  })

  it('check_in_page_shows_spent_when_the_press_finds_the_link_dead', async () => {
    const calls = stubFetch({ confirm: () => reply(410) })
    const wrapper = await mountCheckIn()

    await wrapper.get('[data-testid="check-in-confirm"]').trigger('click')
    await settle()

    expect(wrapper.text()).toContain(en.checkIn.spent)
    expect(wrapper.text()).not.toContain(en.checkIn.failed)
    expect(wrapper.find('[data-testid="check-in-confirm"]').exists()).toBe(false)
    expect(posts(calls)).toEqual([POST])
  })

  it('check_in_route_accepts_a_trailing_slash', async () => {
    window.history.replaceState(null, '', '/check-in/a-token/')
    expect(window.location.pathname.endsWith('/')).toBe(true)
    const calls = stubFetch()

    const wrapper = await mountCheckIn()

    expect(wrapper.find('[data-testid="check-in-page"]').exists()).toBe(true)
    expect(wrapper.find('[data-testid="login-submit"]').exists()).toBe(false)
    expect(calls).toEqual([READ])
  })

  it('check_in_route_falls_through_for_other_path_shapes', async () => {
    for (const path of ['/check-in/', '/check-in/a-token/extra', '/check-in/a-token//']) {
      window.history.replaceState(null, '', path)
      expect(window.location.pathname).toBe(path)
      const calls = stubFetch()

      const wrapper = await mountCheckIn()

      expect(wrapper.find('[data-testid="login-submit"]').exists(), path).toBe(true)
      expect(wrapper.find('[data-testid="check-in-page"]').exists(), path).toBe(false)
      expect(
        calls.filter((call) => call.url.startsWith('/api/check-in/')),
        path,
      ).toEqual([])
      wrapper.unmount()
      vi.unstubAllGlobals()
    }
  })
})
