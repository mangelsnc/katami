import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import OwnerLogin from './components/OwnerLogin.vue'
import en from './locales/en.json'
import es from './locales/es.json'
import { createAppI18n, type Locale } from './i18n'

const CATALOGUES = [
  ['en', en],
  ['es', es],
] as const

type Answer = { status: number; body?: unknown } | 'unreachable'

// Stubbed on the wire rather than through ./api, so the screen reads the
// refusal exactly as the client parses it.
function stubLogin(answer: Answer) {
  vi.stubGlobal('fetch', () => {
    if (answer === 'unreachable') {
      return Promise.reject(new TypeError('network down'))
    }
    return Promise.resolve({
      ok: answer.status < 400,
      status: answer.status,
      json: () =>
        answer.body === undefined
          ? Promise.reject(new SyntaxError('no body'))
          : Promise.resolve(answer.body),
    } as Response)
  })
}

const mounted: VueWrapper[] = []

async function refusedLogin(answer: Answer, locale: Locale) {
  stubLogin(answer)
  const wrapper = mount(OwnerLogin, {
    attachTo: document.body,
    global: { plugins: [createAppI18n(locale)] },
  })
  mounted.push(wrapper)
  await wrapper.get('[data-testid="login-username"]').setValue('owner')
  await wrapper.get('[data-testid="login-password"]').setValue('a-password')
  await wrapper.get('form').trigger('submit')
  await flushPromises()
  return wrapper
}

function interpolate(template: string, values: Record<string, number>) {
  return template.replace(/\{(\w+)\}/g, (_, key: string) => String(values[key]))
}

function fragments(template: string) {
  return template
    .split(/\{\w+\}/)
    .map((part) => part.trim())
    .filter((part) => part !== '')
}

function theOneCallout(wrapper: VueWrapper) {
  const callouts = wrapper.findAll('.et-callout')
  expect(callouts).toHaveLength(1)
  const callout = callouts[0]
  expect(callout.classes()).toContain('et-callout--danger')
  expect(callout.attributes('role')).toBe('alert')
  const id = callout.attributes('id')
  expect(id).toBeTruthy()
  for (const input of ['login-username', 'login-password']) {
    const describedBy = wrapper.get(`[data-testid="${input}"]`).attributes('aria-describedby')
    expect(describedBy?.split(/\s+/)).toContain(id)
  }
  return callout
}

afterEach(() => {
  mounted.splice(0).forEach((wrapper) => wrapper.unmount())
  vi.unstubAllGlobals()
})

describe('the login refusal', () => {
  it('refused_login_copy_reads_the_limits_from_the_response', async () => {
    for (const [, catalogue] of CATALOGUES) {
      for (const [key, text] of Object.entries(catalogue.login)) {
        expect(text, `login.${key}`).not.toMatch(/\d/)
      }
    }

    const reported = [
      { maxFailures: 7, windowSeconds: 1200, failures: '7', minutes: '20' },
      { maxFailures: 3, windowSeconds: 300, failures: '3', minutes: '5' },
    ]
    for (const [locale, catalogue] of CATALOGUES) {
      for (const { maxFailures, windowSeconds, failures, minutes } of reported) {
        const wrapper = await refusedLogin(
          { status: 401, body: { message: 'login refused', maxFailures, windowSeconds } },
          locale,
        )
        const callout = theOneCallout(wrapper)
        expect(callout.get('.et-callout__title').text()).toBe(catalogue.login.refused)
        const body = callout.get('.et-callout__body').text()
        expect(body).toContain(catalogue.login.refusedNext)
        expect(body).toContain(
          interpolate(catalogue.login.limits, { failures: maxFailures, minutes: Number(minutes) }),
        )
        expect(body).toContain(failures)
        expect(body).toContain(minutes)
      }

      for (const answer of [
        { status: 401, body: { message: 'login refused' } },
        { status: 401 },
        'unreachable',
      ] as Answer[]) {
        const callout = theOneCallout(await refusedLogin(answer, locale))
        expect(callout.get('.et-callout__title').text()).toBe(catalogue.login.refused)
        expect(callout.get('.et-callout__body').text()).toBe(catalogue.login.refusedNext)
        for (const part of fragments(catalogue.login.limits)) {
          expect(callout.text()).not.toContain(part)
        }
      }
    }
  })

  it('throttled_login_says_so_not_that_the_password_is_wrong', async () => {
    for (const [locale, catalogue] of CATALOGUES) {
      const throttled = theOneCallout(
        await refusedLogin(
          {
            status: 429,
            body: { message: 'too many failed logins', maxFailures: 5, windowSeconds: 900 },
          },
          locale,
        ),
      )
      expect(throttled.get('.et-callout__title').text()).toBe(catalogue.login.throttled)
      expect(throttled.get('.et-callout__body').text()).toBe(
        interpolate(catalogue.login.throttledNext, { minutes: 15 }),
      )
      expect(throttled.text()).not.toContain(catalogue.login.refused)
      expect(throttled.text()).not.toContain(catalogue.login.refusedNext)

      const mismatch = theOneCallout(
        await refusedLogin(
          { status: 401, body: { message: 'login refused', maxFailures: 5, windowSeconds: 900 } },
          locale,
        ),
      )
      expect(mismatch.get('.et-callout__title').text()).toBe(catalogue.login.refused)
      expect(mismatch.text()).not.toContain(catalogue.login.throttled)
    }
  })
})
