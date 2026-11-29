import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.vue'
import en from './locales/en.json'
import es from './locales/es.json'
import { createAppI18n, type Locale } from './i18n'

type Call = { url: string; method: string; body: unknown }

const ID = 'vault-7'
const ADDRESS = `/api/unlock/${ID}`
const ZIP = new Uint8Array([0x50, 0x4b, 0x03, 0x04, 0x00, 0xff, 0x10, 0x7f, 0x80, 0x0a])

// One share in the two forms the server reads (Q-057), and text that is
// neither, with the spaces a careless paste brings.
const SHARE_JSON =
  '{"v":1,"package":"pkg-41","custodian":"Ana","threshold":2,"total":3,"index":1,"value":"9f3a01c2"}'
const SHARE_LINE = 'ETERNIA-SHARE-1:eyJ2IjoxLCJwYWNrYWdlIjoicGtnLTQxIn0'
const UNRELATED = '  not a key at all  '

function json(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json' },
  })
}

function zip(): Response {
  return new Response(ZIP, {
    status: 200,
    headers: {
      'Content-Type': 'application/zip',
      'Content-Disposition': 'attachment; filename="documents.zip"',
    },
  })
}

const NOT_FOUND = () => json(404, { message: 'not found' })
const REFUSED = () => json(422, { message: 'the vault could not be opened' })

// fetch is stubbed on the wire rather than through ./api, so a request sent
// any other way is recorded too. The answers are T-098's as built.
function stubFetch(
  answers: { read?: () => Response; unlock?: Array<() => Response> } = {},
): Call[] {
  const calls: Call[] = []
  const unlocks = [...(answers.unlock ?? [REFUSED])]
  vi.stubGlobal('fetch', (url: string, init?: RequestInit) => {
    const method = init?.method ?? 'GET'
    calls.push({
      url,
      method,
      body: typeof init?.body === 'string' ? JSON.parse(init.body) : init?.body,
    })
    if (url !== ADDRESS) {
      return Promise.resolve(json(401, { message: 'unauthorized' }))
    }
    if (method === 'POST') {
      return Promise.resolve((unlocks.shift() ?? REFUSED)())
    }
    return Promise.resolve((answers.read ?? (() => json(200, { total: 3 })))())
  })
  return calls
}

const created: Blob[] = []

// jsdom implements neither, and the page needs both to offer the download.
function stubObjectUrls() {
  URL.createObjectURL = (blob: Blob) => {
    created.push(blob)
    return `blob:unlock-${created.length}`
  }
  URL.revokeObjectURL = () => undefined
}

const mounted: VueWrapper[] = []

async function mountUnlock(locale: Locale = 'en') {
  const wrapper = mount(App, { global: { plugins: [createAppI18n(locale)] }, attachTo: document.body })
  mounted.push(wrapper)
  await flushPromises()
  return wrapper
}

function inputs(wrapper: VueWrapper) {
  return wrapper.findAll('[data-testid="unlock-input"]')
}

async function fill(wrapper: VueWrapper, values: string[]) {
  const fields = inputs(wrapper)
  for (const [index, value] of values.entries()) {
    await fields[index].setValue(value)
  }
}

async function submit(wrapper: VueWrapper) {
  await wrapper.get('[data-testid="unlock-form"]').trigger('submit')
  await flushPromises()
}

function posts(calls: Call[]): Call[] {
  return calls.filter((call) => call.method === 'POST')
}

// "2 of 3", "2 de 3" and the words for the quorum itself.
function mentionsThreshold(text: string): boolean {
  return /\d+\s*(of|de)\s*\d+|threshold|umbral|needed|necesari|at least|al menos/i.test(text)
}

function stored(): string {
  const entries = (storage: Storage) =>
    Array.from({ length: storage.length }, (_, index) => {
      const key = storage.key(index) ?? ''
      return `${key}=${storage.getItem(key)}`
    })
  return [...entries(localStorage), ...entries(sessionStorage), document.cookie].join('\n')
}

beforeEach(() => {
  window.history.replaceState(null, '', `/unlock/${ID}`)
  stubObjectUrls()
})

afterEach(() => {
  mounted.splice(0).forEach((wrapper) => wrapper.unmount())
  vi.unstubAllGlobals()
  created.splice(0)
  localStorage.clear()
  sessionStorage.clear()
  delete document.documentElement.dataset.theme
  window.history.replaceState(null, '', '/')
})

describe('the unlock page', () => {
  it('unlock_page_renders_one_input_per_heir_without_threshold', async () => {
    for (const total of [3, 5]) {
      const calls = stubFetch({ read: () => json(200, { total }) })

      const wrapper = await mountUnlock()

      expect(calls).toEqual([{ url: ADDRESS, method: 'GET', body: undefined }])
      expect(inputs(wrapper)).toHaveLength(total)
      expect(wrapper.find('[data-testid="login-submit"]').exists()).toBe(false)
      expect(mentionsThreshold(wrapper.text())).toBe(false)
      wrapper.unmount()
      vi.unstubAllGlobals()
    }
  })

  it('unlock_key_fields_span_the_column', async () => {
    stubFetch()
    const wrapper = await mountUnlock()

    expect(wrapper.get('[data-testid="unlock-form"]').classes()).not.toContain('et-unlock')
    expect(wrapper.findAll('.et-unlock .et-unlock')).toHaveLength(0)
    expect(inputs(wrapper)).toHaveLength(3)
    for (const field of inputs(wrapper)) {
      expect(field.classes()).toContain('et-input')
    }
  })

  it('unlock_key_fields_are_boxes_that_wrap', async () => {
    stubFetch()
    const wrapper = await mountUnlock()

    expect(inputs(wrapper)).toHaveLength(3)
    for (const field of inputs(wrapper)) {
      expect(field.element.tagName).toBe('TEXTAREA')
      expect(field.classes()).toContain('et-input')
      expect(field.classes()).toContain('et-input--mono')
    }
    expect(wrapper.get('[data-testid="unlock-form"]').findAll('input')).toHaveLength(0)
  })

  it('unlock_page_sends_line_breaks_as_entered', async () => {
    const calls = stubFetch()
    const wrapper = await mountUnlock()
    const brokenLine = `${SHARE_LINE.slice(0, 12)}\n${SHARE_LINE.slice(12, 30)}\n${SHARE_LINE.slice(30)}`
    const brokenJson = `${SHARE_JSON.slice(0, 40)}\n${SHARE_JSON.slice(40)}`

    await fill(wrapper, [brokenLine, brokenJson])
    await submit(wrapper)

    const [post] = posts(calls)
    expect(post.body).toEqual({ inputs: [brokenLine, brokenJson, ''] })
  })

  it('unlock_page_gives_no_per_input_feedback', async () => {
    const calls = stubFetch()
    const wrapper = await mountUnlock()
    const before = wrapper.html()

    await inputs(wrapper)[1].setValue('this is not a share')
    await inputs(wrapper)[1].trigger('blur')
    await flushPromises()

    expect(wrapper.html()).toBe(before)
    expect(posts(calls)).toEqual([])
    for (const field of inputs(wrapper)) {
      expect(field.attributes('aria-invalid')).toBeUndefined()
    }
  })

  it('download_warns_plaintext_on_device', async () => {
    stubFetch({ unlock: [zip] })
    const wrapper = await mountUnlock()
    expect(wrapper.text()).not.toContain(en.unlock.plaintextTitle)

    await fill(wrapper, [SHARE_JSON, SHARE_JSON])
    await submit(wrapper)

    const warning = wrapper.get('[data-testid="unlock-plaintext-warning"]')
    expect(warning.text()).toContain(en.unlock.plaintextTitle)
    expect(warning.text()).toContain(en.unlock.plaintextBody)
    const download = wrapper.get('[data-testid="unlock-download"]')
    expect(
      warning.element.compareDocumentPosition(download.element) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy()
  })

  it('unlock_page_submits_every_input_in_one_request', async () => {
    const calls = stubFetch({ unlock: [REFUSED] })
    const wrapper = await mountUnlock()

    await fill(wrapper, ['first', '', 'third'])
    await submit(wrapper)

    expect(posts(calls)).toEqual([
      { url: ADDRESS, method: 'POST', body: { inputs: ['first', '', 'third'] } },
    ])
    const failure = wrapper.get('[data-testid="unlock-failed"]')
    expect(failure.text()).toContain(en.unlock.failedTitle)
    expect(failure.text()).toContain(en.unlock.failedBody)
    expect(wrapper.findAll('[role="alert"]')).toHaveLength(1)
    expect(inputs(wrapper)).toHaveLength(3)
    for (const field of inputs(wrapper)) {
      expect(field.attributes('aria-invalid')).toBeUndefined()
      expect(field.attributes('class')).toBe(inputs(wrapper)[0].attributes('class'))
    }
  })

  it('unlock_page_uses_the_heir_theme', async () => {
    for (const dark of [false, true]) {
      vi.stubGlobal('matchMedia', (query: string) => ({
        matches: dark && query === '(prefers-color-scheme: dark)',
        addEventListener: () => {},
        removeEventListener: () => {},
      }))
      stubFetch()

      const wrapper = await mountUnlock()

      expect(document.documentElement.dataset.theme).toBe(dark ? 'heir-dark' : 'heir-light')
      wrapper.unmount()
      vi.unstubAllGlobals()
    }
  })

  it('unlock_page_in_spanish_never_uses_vosotros', async () => {
    const forbidden = /^(os|vosotros|vosotras|vuestro|vuestra|vuestros|vuestras|abrid|pegad|reuníos)$/
    const words = (text: string) => text.toLowerCase().split(/[^\p{L}]+/u)

    stubFetch({ unlock: [REFUSED, zip] })
    const wrapper = await mountUnlock('es')
    const empty = wrapper.text()
    expect(empty).toContain(es.unlock.title)

    await fill(wrapper, ['a', 'b', 'c'])
    await submit(wrapper)
    const failed = wrapper.text()
    expect(failed).toContain(es.unlock.failedTitle)

    await submit(wrapper)
    const opened = wrapper.text()
    expect(opened).toContain(es.unlock.plaintextTitle)

    for (const [state, text] of Object.entries({ empty, failed, opened })) {
      expect(words(text).filter((word) => forbidden.test(word)), state).toEqual([])
    }
  })

  it('unlock_page_sends_inputs_as_entered', async () => {
    const calls = stubFetch()
    const wrapper = await mountUnlock()

    await fill(wrapper, [SHARE_JSON, SHARE_LINE, UNRELATED])
    await submit(wrapper)

    const [post] = posts(calls)
    expect(post.body).toEqual({ inputs: [SHARE_JSON, SHARE_LINE, UNRELATED] })
    for (const field of inputs(wrapper)) {
      expect(field.attributes('placeholder')).toBeUndefined()
    }
  })

  it('unlock_download_is_documents_zip_with_the_answered_bytes', async () => {
    stubFetch({ unlock: [zip] })
    const wrapper = await mountUnlock()
    expect(wrapper.find('[data-testid="unlock-download"]').exists()).toBe(false)

    await fill(wrapper, [SHARE_JSON, SHARE_LINE])
    await submit(wrapper)

    expect(wrapper.find('[data-testid="unlock-plaintext-warning"]').exists()).toBe(true)
    const download = wrapper.get('[data-testid="unlock-download"]')
    expect(download.element.tagName).toBe('A')
    expect(download.attributes('download')).toBe('documents.zip')
    expect(created).toHaveLength(1)
    expect(download.attributes('href')).toBe('blob:unlock-1')
    expect(new Uint8Array(await created[0].arrayBuffer())).toEqual(ZIP)
  })

  it('unlock_page_shows_the_closed_view_on_not_found', async () => {
    const closedOnOpening = async () => {
      stubFetch({ read: NOT_FOUND })
      return mountUnlock()
    }
    const closedOnSubmit = async () => {
      const calls = stubFetch({ unlock: [NOT_FOUND] })
      const wrapper = await mountUnlock()
      await fill(wrapper, ['first', 'second'])
      await submit(wrapper)
      expect(posts(calls)).toHaveLength(1)
      return wrapper
    }

    for (const reach of [closedOnOpening, closedOnSubmit]) {
      const wrapper = await reach()

      expect(wrapper.find('[data-testid="unlock-closed"]').exists(), reach.name).toBe(true)
      expect(wrapper.text(), reach.name).toContain(en.unlock.closedTitle)
      expect(wrapper.findAll('input, textarea'), reach.name).toHaveLength(0)
      expect(wrapper.find('[data-testid="unlock-form"]').exists(), reach.name).toBe(false)
      expect(wrapper.find('button[type="submit"]').exists(), reach.name).toBe(false)
      expect(wrapper.text(), reach.name).not.toContain(en.unlock.failedTitle)
      expect(mentionsThreshold(wrapper.text()), reach.name).toBe(false)
      wrapper.unmount()
      vi.unstubAllGlobals()
    }
  })

  it('unlock_page_says_when_it_could_not_be_read', async () => {
    stubFetch({ read: () => json(500, { message: 'internal error' }) })

    const wrapper = await mountUnlock()

    expect(wrapper.text()).toContain(en.unlock.unknown)
    expect(wrapper.find('[data-testid="unlock-closed"]').exists()).toBe(false)
    expect(inputs(wrapper)).toHaveLength(0)
  })

  it('unlock_page_keeps_the_inputs_when_the_instance_cannot_answer', async () => {
    const calls = stubFetch({ unlock: [() => json(500, { message: 'internal error' })] })
    const wrapper = await mountUnlock()

    await fill(wrapper, ['first', 'second', 'third'])
    await submit(wrapper)

    const failure = wrapper.get('[data-testid="unlock-failed"]')
    expect(failure.text()).toContain(en.unlock.unreachableTitle)
    expect(failure.text()).not.toContain(en.unlock.failedTitle)
    expect(inputs(wrapper).map((field) => (field.element as HTMLInputElement).value)).toEqual([
      'first',
      'second',
      'third',
    ])
    expect(posts(calls)).toHaveLength(1)
  })

  it('unlock_page_stores_no_input', async () => {
    const entered = [SHARE_JSON, SHARE_LINE, 'third key']
    stubFetch({ unlock: [REFUSED, zip] })
    const wrapper = await mountUnlock()

    await fill(wrapper, entered)
    await submit(wrapper)
    expect(wrapper.find('[data-testid="unlock-failed"]').exists()).toBe(true)
    await submit(wrapper)
    expect(wrapper.find('[data-testid="unlock-download"]').exists()).toBe(true)

    const kept = stored()
    for (const value of [...entered, 'pkg-41', 'ETERNIA-SHARE-1', new TextDecoder().decode(ZIP)]) {
      expect(kept).not.toContain(value)
    }
    expect(localStorage.length + sessionStorage.length).toBe(0)
    expect(document.cookie).toBe('')
  })
})
