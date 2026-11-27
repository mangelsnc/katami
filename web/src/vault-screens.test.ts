import { flushPromises, mount, type DOMWrapper, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.vue'
import en from './locales/en.json'
import es from './locales/es.json'
import { createAppI18n, type Locale } from './i18n'
import type { Vault, VaultDocument } from './api'
import appStylesheet from './style.css?raw'
import designStylesheet from './design/bundle.css?raw'

// The screens run against the real api.ts; only fetch is replaced, by an
// in-memory instance that answers T-094's routes with T-094's shapes.

type Sent = { method: string; path: string; body: unknown }

type Held = {
  vault: Vault
  password: string
  destructionKey: string
  documents: VaultDocument[]
  open: boolean
}

type Answer = { status: number; body?: unknown }

const FAMILY: Vault = { id: 'a1', name: 'Family passwords', threshold: 2, total: 3 }
const LETTERS: Vault = { id: 'b2', name: 'Letters for the children', threshold: 3, total: 5 }

const PASSWORD = 'AAAAA-BBBBB-CCCCC-DDDDD'
const DESTRUCTION_KEY = 'HHHHH-JJJJJ-KKKKK-LLLLL'

const BANK: VaultDocument = { id: 'd1', title: 'Bank and pension accounts', body: 'Ask Ana.' }
const HOUSE: VaultDocument = {
  id: 'd2',
  title: 'Where the house papers are',
  body: 'Grey folder.\n\nTop drawer.',
}

class Instance {
  sent: Sent[] = []
  session = true
  private vaults = new Map<string, Held>()
  private forced: { method: string; path: string; status: number }[] = []
  private gates: { method: string; path: string; release: Promise<void> }[] = []
  private created = 0

  constructor(...held: { vault: Vault; documents?: VaultDocument[] }[]) {
    for (const { vault, documents } of held) {
      this.vaults.set(vault.id, {
        vault,
        password: PASSWORD,
        destructionKey: DESTRUCTION_KEY,
        documents: [...(documents ?? [])],
        open: false,
      })
    }
  }

  // The next requests matching method and path answer these statuses in
  // order, whatever the instance holds.
  force(method: string, path: string, ...statuses: number[]) {
    for (const status of statuses) {
      this.forced.push({ method, path, status })
    }
  }

  // The next request matching method and path waits until the returned
  // function is called.
  hold(method: string, path: string): () => void {
    let release = () => {}
    this.gates.push({ method, path, release: new Promise<void>((resolve) => (release = resolve)) })
    return release
  }

  expire(id: string) {
    this.vaults.get(id)!.open = false
  }

  has(id: string) {
    return this.vaults.has(id)
  }

  requests(method: string, path: string) {
    return this.sent.filter((request) => request.method === method && request.path === path)
  }

  async fetch(url: string, init?: RequestInit): Promise<Response> {
    const method = init?.method ?? 'GET'
    const body = typeof init?.body === 'string' ? JSON.parse(init.body) : undefined
    this.sent.push({ method, path: url, body })
    const gate = this.gates.findIndex((g) => g.method === method && g.path === url)
    if (gate >= 0) {
      const [{ release }] = this.gates.splice(gate, 1)
      await release
    }
    const forced = this.forced.findIndex((f) => f.method === method && f.path === url)
    const answer =
      forced >= 0
        ? { status: this.forced.splice(forced, 1)[0].status, body: { message: 'forced' } }
        : this.answer(method, url, body)
    return {
      ok: answer.status < 400,
      status: answer.status,
      json: () => Promise.resolve(answer.body),
    } as Response
  }

  private answer(method: string, path: string, body: unknown): Answer {
    if (path === '/api/logout') {
      return { status: 204 }
    }
    if (!this.session) {
      return { status: 401, body: { message: 'no session' } }
    }
    if (path === '/api/owner/session') {
      return { status: 200, body: {} }
    }
    if (path === '/api/owner/switch') {
      return { status: 404, body: { message: 'no pipeline' } }
    }
    if (path === '/api/owner/vaults' && method === 'GET') {
      return { status: 200, body: [...this.vaults.values()].map((held) => held.vault) }
    }
    const match = path.match(/^\/api\/owner\/vaults\/([^/]+)\/(open|destroy|documents)(?:\/([^/]+))?$/)
    const held = match ? this.vaults.get(match[1]) : undefined
    if (!match || !held) {
      return { status: 404, body: { message: 'unknown' } }
    }
    const [, id, action, document] = match
    const sent = body as Record<string, string>
    if (action === 'open') {
      held.open = sent.password === held.password
      return held.open ? { status: 204 } : { status: 403, body: { message: 'the vault is not open' } }
    }
    if (action === 'destroy') {
      if (sent.destruction_key !== held.destructionKey) {
        return { status: 403, body: { message: "the destruction key is not this vault's" } }
      }
      this.vaults.delete(id)
      return { status: 204 }
    }
    if (!held.open) {
      return { status: 403, body: { message: 'the vault is not open' } }
    }
    if (document === undefined && method === 'GET') {
      return { status: 200, body: held.documents.map(({ id, title }) => ({ id, title })) }
    }
    if (document === undefined && method === 'POST') {
      this.created += 1
      const added = { id: `new${this.created}`, title: sent.title, body: sent.body }
      held.documents.push(added)
      return { status: 201, body: { id: added.id } }
    }
    const found = held.documents.find((candidate) => candidate.id === document)
    if (!found) {
      return { status: 404, body: { message: 'unknown' } }
    }
    if (method === 'DELETE') {
      held.documents = held.documents.filter((candidate) => candidate !== found)
      return { status: 204 }
    }
    return { status: 200, body: { ...found } }
  }
}

const vaultPath = (id: string, rest = '') => `/api/owner/vaults/${id}${rest}`
const listing = (id: string) => vaultPath(id, '/documents')
const documentPath = (id: string, document: string) => vaultPath(id, `/documents/${document}`)

let instance: Instance
const mounted: VueWrapper[] = []

beforeEach(() => {
  instance = new Instance({ vault: FAMILY, documents: [BANK, HOUSE] }, { vault: LETTERS })
  vi.stubGlobal('fetch', (url: string, init?: RequestInit) => instance.fetch(url, init))
})

afterEach(() => {
  mounted.splice(0).forEach((wrapper) => wrapper.unmount())
  vi.unstubAllGlobals()
})

async function mountApp(locale: Locale = 'en') {
  const wrapper = mount(App, {
    attachTo: document.body,
    global: { plugins: [createAppI18n(locale)] },
  })
  mounted.push(wrapper)
  await flushPromises()
  return wrapper
}

function rowOf(wrapper: VueWrapper, vault: Vault) {
  const row = wrapper
    .findAll('[data-testid="vault-row"]')
    .find((candidate) => candidate.text().includes(vault.name))
  expect(row, `no dashboard row for ${vault.name}`).toBeDefined()
  return row!
}

async function showPrompt(vault: Vault = FAMILY, locale: Locale = 'en') {
  const wrapper = await mountApp(locale)
  await rowOf(wrapper, vault).get('[data-testid="open-vault"]').trigger('click')
  await flushPromises()
  expect(wrapper.find('[data-testid="vault-prompt"]').exists()).toBe(true)
  return wrapper
}

async function submitPassword(wrapper: VueWrapper, password: string) {
  await wrapper.get('[data-testid="vault-password"]').setValue(password)
  await wrapper.get('[data-testid="vault-prompt"]').trigger('submit')
  await flushPromises()
}

async function openVault(vault: Vault = FAMILY, locale: Locale = 'en') {
  const wrapper = await showPrompt(vault, locale)
  await submitPassword(wrapper, PASSWORD)
  return wrapper
}

function screenOf(wrapper: VueWrapper) {
  return wrapper.get('[data-testid="vault-screen"]')
}

function titles(wrapper: VueWrapper) {
  return wrapper.findAll('[data-testid="document-title"]').map((title) => title.text())
}

function rowFor(wrapper: VueWrapper, title: string) {
  const row = wrapper
    .findAll('[data-testid="document-row"]')
    .find((candidate) => candidate.get('[data-testid="document-title"]').text() === title)
  expect(row, `no document row for ${title}`).toBeDefined()
  return row!
}

async function addDocument(wrapper: VueWrapper, title: string, body: string) {
  await wrapper.get('[data-testid="add-document"]').trigger('click')
  await wrapper.get('[data-testid="document-title-input"]').setValue(title)
  await wrapper.get('[data-testid="document-body-input"]').setValue(body)
  await wrapper.get('[data-testid="document-form"]').trigger('submit')
  await flushPromises()
}

async function deleteRow(wrapper: VueWrapper, title: string) {
  await rowFor(wrapper, title).get('[data-testid="delete-document"]').trigger('click')
  await wrapper.get('[data-testid="delete-confirm"]').trigger('click')
  await flushPromises()
}

async function readRow(wrapper: VueWrapper, title: string) {
  await rowFor(wrapper, title).get('[data-testid="read-document"]').trigger('click')
  await flushPromises()
}

async function showDestroy(wrapper: VueWrapper) {
  await wrapper.get('[data-testid="vault-destroy"]').trigger('click')
  await flushPromises()
  return wrapper.get('[data-testid="destroy-dialog"]')
}

function countForms(catalogue: typeof en, n: number) {
  const [one, many] = catalogue.vault.count.split('|').map((form) => form.trim())
  return (n === 1 ? one : many).replace('{n}', String(n))
}

function countPattern(catalogue: typeof en) {
  return new RegExp(
    catalogue.vault.count
      .split('|')
      .map((form) => form.trim().replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace('\\{n\\}', '\\d+'))
      .join('|'),
  )
}

function dangers(wrapper: VueWrapper) {
  return wrapper.findAll('.et-callout--danger')
}

describe('the vault screens', () => {
  it('vault_opens_only_through_its_password_prompt', async () => {
    const wrapper = await mountApp()
    const rows = wrapper.findAll('[data-testid="vault-row"]')
    expect(rows).toHaveLength(2)
    for (const row of rows) {
      const open = row.get('[data-testid="open-vault"]')
      expect(open.element.tagName).toBe('BUTTON')
      expect(open.classes()).toContain('et-btn')
      expect(open.classes()).not.toContain('et-btn--primary')
    }

    await rowOf(wrapper, FAMILY).get('[data-testid="open-vault"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="vault-prompt"]').exists()).toBe(true)
    expect(screenOf(wrapper).get('[data-testid="vault-name"]').text()).toBe(FAMILY.name)
    expect(instance.sent.filter((request) => request.path.startsWith(listing(FAMILY.id)))).toEqual([])

    const release = instance.hold('POST', vaultPath(FAMILY.id, '/open'))
    await wrapper.get('[data-testid="vault-password"]').setValue(PASSWORD)
    await wrapper.get('[data-testid="vault-prompt"]').trigger('submit')
    await flushPromises()

    const opens = instance.requests('POST', vaultPath(FAMILY.id, '/open'))
    expect(opens).toHaveLength(1)
    expect(opens[0].body).toEqual({ password: PASSWORD })
    expect(Object.keys(opens[0].body as object)).toEqual(['password'])
    expect(instance.requests('GET', listing(FAMILY.id))).toHaveLength(0)
    expect(titles(wrapper)).toEqual([])

    release()
    await flushPromises()

    expect(instance.requests('GET', listing(FAMILY.id))).toHaveLength(1)
    expect(titles(wrapper)).toEqual([BANK.title, HOUSE.title])
  })

  it('wrong_vault_password_shows_one_alert_and_no_document', async () => {
    const wrapper = await showPrompt()

    await submitPassword(wrapper, 'not-the-password')

    const callouts = dangers(wrapper)
    expect(callouts).toHaveLength(1)
    expect(callouts[0].attributes('role')).toBe('alert')
    expect(callouts[0].text()).toContain(en.vault.refused)
    const id = callouts[0].attributes('id')
    expect(id).toBeTruthy()
    const describedBy = wrapper.get('[data-testid="vault-password"]').attributes('aria-describedby')
    expect(describedBy?.split(/\s+/)).toContain(id)
    expect(wrapper.find('[data-testid="vault-prompt"]').exists()).toBe(true)
    expect(wrapper.findAll('[data-testid="document-row"]')).toHaveLength(0)
    for (const document of [BANK, HOUSE]) {
      expect(wrapper.text()).not.toContain(document.title)
    }
    expect(instance.requests('GET', listing(FAMILY.id))).toHaveLength(0)
  })

  it('document_form_submits_textarea_unchanged', async () => {
    const wrapper = await openVault()
    await wrapper.get('[data-testid="add-document"]').trigger('click')

    const form = wrapper.get('[data-testid="document-form"]')
    expect(form.findAll('input')).toHaveLength(1)
    expect(form.findAll('textarea')).toHaveLength(1)
    expect(form.findAll('input[type="password"]')).toHaveLength(0)

    const body = 'First paragraph.\n\nSecond one, with trailing spaces   \n  and an indent   '
    await form.get('[data-testid="document-title-input"]').setValue('A note for Lucía')
    await form.get('[data-testid="document-body-input"]').setValue(body)
    await form.trigger('submit')
    await flushPromises()

    const posts = instance.requests('POST', listing(FAMILY.id))
    expect(posts).toHaveLength(1)
    expect(posts[0].body).toEqual({ title: 'A note for Lucía', body })
    expect(Object.keys(posts[0].body as object).sort()).toEqual(['body', 'title'])
    expect((posts[0].body as { body: string }).body).toBe(body)
    expect(titles(wrapper)).toContain('A note for Lucía')
  })

  it('document_view_shows_the_body_as_text', async () => {
    const body = 'First line.\n\n  Indented, after a blank line.\n<b>x</b><img src=x>'
    instance = new Instance({
      vault: FAMILY,
      documents: [{ id: 'm1', title: 'Markup', body }],
    })
    const wrapper = await openVault()

    await readRow(wrapper, 'Markup')

    expect(wrapper.get('[data-testid="document-heading"]').text()).toBe('Markup')
    const shown = wrapper.get('[data-testid="document-body"]').element
    expect(shown.textContent).toBe(body)
    expect(screenOf(wrapper).element.querySelectorAll('b, img')).toHaveLength(0)
  })

  it('deleting_a_document_removes_its_row_after_the_server_agrees', async () => {
    const wrapper = await openVault()
    const release = instance.hold('DELETE', documentPath(FAMILY.id, BANK.id))

    await deleteRow(wrapper, BANK.title)

    expect(instance.requests('DELETE', documentPath(FAMILY.id, BANK.id))).toHaveLength(1)
    expect(titles(wrapper)).toEqual([BANK.title, HOUSE.title])

    release()
    await flushPromises()
    expect(titles(wrapper)).toEqual([HOUSE.title])
    expect(dangers(wrapper)).toHaveLength(0)

    instance.force('DELETE', documentPath(FAMILY.id, HOUSE.id), 500)
    await deleteRow(wrapper, HOUSE.title)

    expect(instance.requests('DELETE', documentPath(FAMILY.id, HOUSE.id))).toHaveLength(1)
    expect(titles(wrapper)).toEqual([HOUSE.title])
    const callouts = dangers(wrapper)
    expect(callouts).toHaveLength(1)
    expect(callouts[0].attributes('role')).toBe('alert')
    expect(callouts[0].text()).toContain(en.vault.deleteFailed)
  })

  it('destroy_dialog_states_its_limits', async () => {
    const wrapper = await showPrompt()
    await showDestroy(wrapper)

    for (const [locale, catalogue] of [
      ['en', en],
      ['es', es],
    ] as const) {
      if (locale === 'es') {
        await wrapper.get('header .et-lang button[lang="es"]').trigger('click')
      }
      const lists = wrapper.findAll('.et-dialog__limits')
      expect(lists).toHaveLength(1)
      const items = lists[0].findAll('li').map((item) => item.text())
      expect(items).toEqual([catalogue.destroy.limitLostKey, catalogue.destroy.limitBackups])
      expect(catalogue.destroy.limitLostKey).not.toBe(catalogue.destroy.limitBackups)
    }
    expect(es.destroy.limitLostKey).not.toBe(en.destroy.limitLostKey)
    expect(es.destroy.limitBackups).not.toBe(en.destroy.limitBackups)
  })

  it('destroy_dialog_focuses_the_key_and_escape_keeps_the_vault', async () => {
    const wrapper = await showPrompt()
    const dialog = await showDestroy(wrapper)

    expect(dialog.attributes('role')).toBe('dialog')
    expect(dialog.attributes('aria-modal')).toBe('true')
    const title = document.getElementById(dialog.attributes('aria-labelledby')!)
    expect(title?.classList.contains('et-dialog__title')).toBe(true)
    expect(dialog.element.contains(title)).toBe(true)

    const key = dialog.get('[data-testid="destruction-key"]')
    expect(document.activeElement).toBe(key.element)
    expect(key.classes()).toContain('et-input--mono')
    expect(key.attributes('autocomplete')).toBe('off')
    expect(key.attributes('spellcheck')).toBe('false')

    const actions = dialog.get('.et-dialog__actions').findAll('button')
    const danger = actions.findIndex((button) => button.classes().includes('et-btn--danger'))
    const keep = actions.findIndex((button) => button.attributes('data-testid') === 'destroy-keep')
    expect(actions.filter((button) => button.classes().includes('et-btn--danger'))).toHaveLength(1)
    expect(keep).toBeGreaterThanOrEqual(0)
    expect(keep).toBeLessThan(danger)

    const before = instance.sent.length
    key.element.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await flushPromises()

    expect(wrapper.find('[data-testid="destroy-dialog"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="vault-prompt"]').exists()).toBe(true)
    expect(instance.sent.length).toBe(before)
    expect(instance.has(FAMILY.id)).toBe(true)
  })

  it('a_vault_can_be_destroyed_without_its_password', async () => {
    const wrapper = await showPrompt()
    const dialog = await showDestroy(wrapper)

    await dialog.get('[data-testid="destruction-key"]').setValue(DESTRUCTION_KEY)
    await dialog.trigger('submit')
    await flushPromises()

    const destroys = instance.requests('POST', vaultPath(FAMILY.id, '/destroy'))
    expect(destroys).toHaveLength(1)
    expect(destroys[0].body).toEqual({ destruction_key: DESTRUCTION_KEY })
    expect(Object.keys(destroys[0].body as object)).toEqual(['destruction_key'])
    expect(instance.sent.filter((request) => request.path.endsWith('/open'))).toEqual([])

    expect(wrapper.find('[data-testid="vault-screen"]').exists()).toBe(false)
    const rows = wrapper.findAll('[data-testid="vault-row"]')
    expect(rows.map((row) => row.get('.et-vault__name').text())).toEqual([LETTERS.name])
  })

  it('a_refused_destruction_keeps_the_dialog_and_the_vault', async () => {
    const wrapper = await showPrompt()
    const dialog = await showDestroy(wrapper)

    await dialog.get('[data-testid="destruction-key"]').setValue('not-the-key')
    await dialog.trigger('submit')
    await flushPromises()
    const sent = instance.sent.length
    await flushPromises()

    expect(instance.requests('POST', vaultPath(FAMILY.id, '/destroy'))).toHaveLength(1)
    expect(wrapper.find('[data-testid="destroy-dialog"]').exists()).toBe(true)
    const callouts = dangers(wrapper)
    expect(callouts).toHaveLength(1)
    expect(callouts[0].attributes('role')).toBe('alert')
    expect(instance.sent.length).toBe(sent)
    expect(instance.sent[instance.sent.length - 1].path).toBe(vaultPath(FAMILY.id, '/destroy'))

    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await flushPromises()
    await wrapper.get('header nav a').trigger('click')
    await flushPromises()
    expect(rowOf(wrapper, FAMILY).text()).toContain(FAMILY.name)
  })

  it('cancelling_a_destroy_in_flight_still_reaches_the_dashboard', async () => {
    const cancels: [string, (wrapper: VueWrapper) => Promise<void>][] = [
      [
        'escape',
        async () => {
          document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
        },
      ],
      ['scrim', (wrapper) => wrapper.get('[data-testid="destroy-scrim"]').trigger('click')],
      ['keep', (wrapper) => wrapper.get('[data-testid="destroy-keep"]').trigger('click')],
    ]

    for (const [cancel, perform] of cancels.slice(1)) {
      mounted.splice(0).forEach((wrapper) => wrapper.unmount())
      const wrapper = await showPrompt()
      await showDestroy(wrapper)
      const before = instance.sent.length
      await perform(wrapper)
      await flushPromises()
      expect(wrapper.find('[data-testid="destroy-dialog"]').exists(), `idle ${cancel}`).toBe(false)
      expect(instance.sent.length, `idle ${cancel}`).toBe(before)
    }

    for (const [cancel, perform] of cancels) {
      mounted.splice(0).forEach((wrapper) => wrapper.unmount())
      instance = new Instance({ vault: FAMILY, documents: [BANK, HOUSE] }, { vault: LETTERS })
      const wrapper = await showPrompt()
      const dialog = await showDestroy(wrapper)
      const release = instance.hold('POST', vaultPath(FAMILY.id, '/destroy'))

      await dialog.get('[data-testid="destruction-key"]').setValue(DESTRUCTION_KEY)
      await dialog.trigger('submit')
      await flushPromises()
      await perform(wrapper)
      await flushPromises()
      release()
      await flushPromises()

      expect(wrapper.find('[data-testid="destroy-dialog"]').exists(), cancel).toBe(false)
      expect(wrapper.find('[data-testid="vault-screen"]').exists(), cancel).toBe(false)
      const rows = wrapper.findAll('[data-testid="vault-row"]')
      expect(
        rows.map((row) => row.get('.et-vault__name').text()),
        cancel,
      ).toEqual([LETTERS.name])
      expect(instance.has(FAMILY.id), cancel).toBe(false)
      expect(instance.requests('POST', vaultPath(FAMILY.id, '/destroy')), cancel).toHaveLength(1)
    }
  })

  it('an_open_dialog_keeps_focus_and_makes_the_page_behind_inert', async () => {
    const FOCUSABLE = 'a, button, input, textarea, select, [tabindex]'
    const hidden = (element: Element) =>
      element.closest('[inert], [aria-hidden="true"]') !== null
    const marked = () =>
      new Set([...document.body.querySelectorAll('[inert], [aria-hidden="true"]')])

    type Opener = Pick<DOMWrapper<HTMLElement>, 'element' | 'trigger'>
    const dialogs: [string, string, () => Promise<Opener>][] = [
      [
        'destroy dialog',
        'destroy-dialog',
        async () => (await showPrompt()).get<HTMLElement>('[data-testid="vault-destroy"]'),
      ],
      [
        'delete confirmation',
        'delete-dialog',
        async () =>
          rowFor(await openVault(), BANK.title).get<HTMLElement>('[data-testid="delete-document"]'),
      ],
    ]

    for (const [name, testid, reachOpener] of dialogs) {
      mounted.splice(0).forEach((wrapper) => wrapper.unmount())
      const opener = await reachOpener()
      const before = marked()
      opener.element.focus()
      await opener.trigger('click')
      await flushPromises()
      const dialog = document.querySelector(`[data-testid="${testid}"]`)!
      expect(dialog, name).not.toBeNull()
      expect(dialog.contains(document.activeElement), `${name}: initial focus`).toBe(true)

      const link = document.querySelector<HTMLElement>('header nav a')!
      expect(link, name).not.toBeNull()
      for (const [what, target] of [
        ['header link', link],
        ['opener', opener.element],
      ] as const) {
        target.focus()
        await flushPromises()
        expect(dialog.contains(document.activeElement), `${name}: focus on the ${what}`).toBe(
          true,
        )
      }

      const outside = [...document.body.querySelectorAll(FOCUSABLE)].filter(
        (element) => !dialog.contains(element),
      )
      expect(outside.length, `${name}: nothing outside the dialog`).toBeGreaterThan(0)
      for (const element of outside) {
        expect(hidden(element), `${name}: ${describeElement(element)} is reachable`).toBe(true)
      }
      for (let node: Element | null = dialog; node !== null; node = node.parentElement) {
        expect(node.hasAttribute('inert'), `${name}: ${describeElement(node)} is inert`).toBe(
          false,
        )
        expect(node.getAttribute('aria-hidden'), `${name}: ${describeElement(node)}`).not.toBe(
          'true',
        )
      }

      const inside = [...dialog.querySelectorAll<HTMLElement>(FOCUSABLE)].filter(
        (element) => !(element as HTMLButtonElement).disabled,
      )
      const first = inside[0]
      const last = inside[inside.length - 1]
      last.focus()
      last.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true }))
      await flushPromises()
      expect(dialog.contains(document.activeElement), `${name}: Tab from the last`).toBe(true)
      expect(document.activeElement, `${name}: Tab wraps to the first`).toBe(first)
      first.focus()
      first.dispatchEvent(
        new KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true }),
      )
      await flushPromises()
      expect(dialog.contains(document.activeElement), `${name}: Shift+Tab from the first`).toBe(
        true,
      )
      expect(document.activeElement, `${name}: Shift+Tab wraps to the last`).toBe(last)

      document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
      await flushPromises()
      expect(document.querySelector(`[data-testid="${testid}"]`), name).toBeNull()
      const added = [...marked()].filter((element) => !before.has(element))
      expect(added.map(describeElement), `${name}: left inert or hidden`).toEqual([])
      expect(document.activeElement, `${name}: focus returned`).toBe(opener.element)
    }
  })

  it('an_expired_vault_returns_to_its_password_prompt', async () => {
    const expectClosed = (wrapper: VueWrapper, step: string) => {
      expect(wrapper.find('[data-testid="vault-prompt"]').exists(), step).toBe(true)
      expect(
        (wrapper.get('[data-testid="vault-password"]').element as HTMLInputElement).value,
        step,
      ).toBe('')
      for (const title of [BANK.title, HOUSE.title, 'Unsaved']) {
        expect(wrapper.text(), step).not.toContain(title)
      }
      expect(dangers(wrapper), step).toHaveLength(0)
      expect(wrapper.text(), step).not.toContain(en.vault.refused)
      const infos = wrapper.findAll('.et-callout--info')
      expect(infos, step).toHaveLength(1)
      expect(infos[0].text(), step).toContain(en.vault.closed)
    }

    const steps: [string, (wrapper: VueWrapper) => Promise<void>][] = [
      ['listing', async () => {}],
      [
        'read',
        async (wrapper) => {
          instance.expire(FAMILY.id)
          await readRow(wrapper, BANK.title)
        },
      ],
      [
        'add',
        async (wrapper) => {
          instance.expire(FAMILY.id)
          await addDocument(wrapper, 'Unsaved', 'A body')
        },
      ],
      [
        'delete',
        async (wrapper) => {
          instance.expire(FAMILY.id)
          await deleteRow(wrapper, HOUSE.title)
        },
      ],
    ]

    for (const [step, expire] of steps) {
      mounted.splice(0).forEach((wrapper) => wrapper.unmount())
      if (step === 'listing') {
        instance.force('GET', listing(FAMILY.id), 403)
      }
      const wrapper = await openVault()
      await expire(wrapper)
      expectClosed(wrapper, step)
    }

    mounted.splice(0).forEach((wrapper) => wrapper.unmount())
    const wrapper = await openVault()
    instance.session = false
    await readRow(wrapper, BANK.title)
    expect(wrapper.find('[data-testid="vault-screen"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="login-username"]').exists()).toBe(true)
  })

  it('a_draft_survives_the_vault_closing_under_it', async () => {
    const wrapper = await openVault()
    instance.expire(FAMILY.id)
    await addDocument(wrapper, 'Long letter', 'Written slowly.\n\nStill here.')
    expect(wrapper.find('[data-testid="vault-prompt"]').exists()).toBe(true)
    expect(wrapper.get('.et-callout--info').text()).toContain(en.vault.draftKept)

    await submitPassword(wrapper, PASSWORD)

    const form = wrapper.get('[data-testid="document-form"]')
    expect((form.get('[data-testid="document-title-input"]').element as HTMLInputElement).value).toBe(
      'Long letter',
    )
    expect(
      (form.get('[data-testid="document-body-input"]').element as HTMLTextAreaElement).value,
    ).toBe('Written slowly.\n\nStill here.')
  })

  it('a_failed_listing_is_not_an_empty_vault', async () => {
    const expectFailed = (wrapper: VueWrapper, step: string) => {
      const screen = screenOf(wrapper)
      expect(screen.findAll('[data-testid="document-row"]'), step).toHaveLength(0)
      expect(screen.text(), step).not.toContain(en.vault.empty)
      expect(screen.text(), step).not.toMatch(countPattern(en))
      const callouts = screen.findAll('.et-callout--danger')
      expect(callouts, step).toHaveLength(1)
      expect(callouts[0].attributes('role'), step).toBe('alert')
      expect(callouts[0].text(), step).toContain(en.vault.loadFailed)
      const retry = callouts[0]
        .findAll('button')
        .find((button) => button.text() === en.vault.retry)
      expect(retry, `${step}: no retry button`).toBeDefined()
      expect(retry!.classes(), step).not.toContain('et-btn--primary')
      return retry!
    }

    let wrapper = await (async () => {
      instance.force('GET', listing(FAMILY.id), 500)
      return openVault()
    })()
    expect(instance.requests('GET', listing(FAMILY.id))).toHaveLength(2)
    expect(titles(wrapper)).toEqual([BANK.title, HOUSE.title])
    expect(dangers(wrapper)).toHaveLength(0)

    const recover = async (step: string, before: number, expected: string[]) => {
      expect(instance.requests('GET', listing(FAMILY.id)), step).toHaveLength(before + 2)
      const retry = expectFailed(wrapper, step)
      await retry.trigger('click')
      await flushPromises()
      expect(instance.requests('GET', listing(FAMILY.id)), step).toHaveLength(before + 3)
      expect(titles(wrapper), step).toEqual(expected)
      expect(dangers(wrapper), step).toHaveLength(0)
    }

    mounted.splice(0).forEach((mountedWrapper) => mountedWrapper.unmount())
    instance = new Instance({ vault: FAMILY, documents: [BANK, HOUSE] })
    instance.force('GET', listing(FAMILY.id), 500, 500)
    wrapper = await openVault()
    await recover('after open', 0, [BANK.title, HOUSE.title])

    let before = instance.requests('GET', listing(FAMILY.id)).length
    instance.force('GET', listing(FAMILY.id), 500, 500)
    await addDocument(wrapper, 'Added', 'Its body')
    expect(instance.requests('POST', listing(FAMILY.id))).toHaveLength(1)
    await recover('after add', before, [BANK.title, HOUSE.title, 'Added'])

    before = instance.requests('GET', listing(FAMILY.id)).length
    instance.force('GET', listing(FAMILY.id), 500, 500)
    await deleteRow(wrapper, BANK.title)
    expect(instance.requests('DELETE', documentPath(FAMILY.id, BANK.id))).toHaveLength(1)
    await recover('after delete', before, [HOUSE.title, 'Added'])
  })

  it('a_failed_read_is_retried_not_shown_blank', async () => {
    const wrapper = await openVault()
    const read = documentPath(FAMILY.id, HOUSE.id)

    instance.force('GET', read, 500)
    await readRow(wrapper, HOUSE.title)
    expect(instance.requests('GET', read)).toHaveLength(2)
    expect(wrapper.get('[data-testid="document-heading"]').text()).toBe(HOUSE.title)
    expect(wrapper.get('[data-testid="document-body"]').element.textContent).toBe(HOUSE.body)

    await wrapper.get('[data-testid="document-done"]').trigger('click')
    await flushPromises()
    instance.force('GET', read, 500, 500)
    await readRow(wrapper, HOUSE.title)

    expect(instance.requests('GET', read)).toHaveLength(4)
    expect(wrapper.find('[data-testid="document-heading"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="document-body"]').exists()).toBe(false)
    expect(titles(wrapper)).toContain(HOUSE.title)
    const callouts = dangers(wrapper)
    expect(callouts).toHaveLength(1)
    expect(callouts[0].attributes('role')).toBe('alert')
    expect(callouts[0].text()).toContain(en.vault.loadFailed)
    const retry = callouts[0].findAll('button').find((button) => button.text() === en.vault.retry)
    expect(retry).toBeDefined()

    await retry!.trigger('click')
    await flushPromises()
    expect(instance.requests('GET', read)).toHaveLength(5)
    expect(wrapper.get('[data-testid="document-heading"]').text()).toBe(HOUSE.title)
  })

  it('document_count_is_shown_only_inside_the_opened_vault', async () => {
    const opened = await openVault()
    expect(opened.get('[data-testid="vault-count"]').text()).toBe(countForms(en, 2))

    await deleteRow(opened, BANK.title)
    expect(opened.get('[data-testid="vault-count"]').text()).toBe(countForms(en, 1))
    mounted.splice(0).forEach((wrapper) => wrapper.unmount())

    expect(LETTERS.name).not.toMatch(/\d/)
    const wrapper = await showPrompt(LETTERS)
    const prompt = screenOf(wrapper)
    expect(prompt.find('[data-testid="vault-count"]').exists()).toBe(false)
    expect(prompt.text()).not.toMatch(countPattern(en))
    expect(prompt.text()).not.toMatch(/\d/)

    const dialog = await showDestroy(wrapper)
    expect(dialog.text()).not.toMatch(countPattern(en))
    expect(dialog.text()).not.toMatch(/\d/)
    expect(screenOf(wrapper).text()).not.toMatch(/\d/)
  })

  it('vault_screens_have_one_primary_action', async () => {
    const primaries = (wrapper: VueWrapper) => screenOf(wrapper).findAll('.et-btn--primary')

    const wrapper = await showPrompt()
    expect(primaries(wrapper), 'password prompt').toHaveLength(1)

    await submitPassword(wrapper, PASSWORD)
    expect(titles(wrapper)).toHaveLength(2)
    expect(primaries(wrapper), 'opened vault').toHaveLength(1)

    await wrapper.get('[data-testid="add-document"]').trigger('click')
    expect(wrapper.find('[data-testid="document-form"]').exists()).toBe(true)
    expect(primaries(wrapper), 'add form').toHaveLength(1)
    await wrapper.get('[data-testid="document-form"] .et-btn--secondary').trigger('click')
    await flushPromises()

    await readRow(wrapper, BANK.title)
    expect(wrapper.find('[data-testid="document-body"]').exists()).toBe(true)
    expect(primaries(wrapper), 'document view').toHaveLength(1)
    await wrapper.get('[data-testid="document-done"]').trigger('click')
    await flushPromises()

    const dialog = await showDestroy(wrapper)
    expect(dialog.findAll('.et-btn--primary'), 'destroy dialog').toHaveLength(0)
    expect(dialog.findAll('.et-btn--danger'), 'destroy dialog').toHaveLength(1)
    mounted.splice(0).forEach((mountedWrapper) => mountedWrapper.unmount())

    const empty = await openVault(LETTERS)
    expect(empty.find('[data-testid="vault-empty"]').text()).toBe(en.vault.empty)
    expect(primaries(empty), 'empty vault').toHaveLength(1)
  })
})

const COLOUR_ATTRIBUTES = ['fill', 'stroke', 'color', 'stop-color']

function describeElement(element: Element) {
  return element.outerHTML.slice(0, element.outerHTML.indexOf('>') + 1)
}

function selectors(rules: CSSRuleList): string[] {
  return [...rules].flatMap((rule) => {
    if (rule instanceof CSSStyleRule) {
      return [rule.selectorText]
    }
    return 'cssRules' in rule ? selectors((rule as CSSGroupingRule).cssRules) : []
  })
}

function selectorsOf(css: string): string[] {
  const style = document.createElement('style')
  style.textContent = css
  document.head.append(style)
  const all = selectors(style.sheet!.cssRules)
  style.remove()
  return all
}

// A design component also styles children that carry no et- class of their
// own (.et-dialog__limits li), so those count as its elements.
const COMPONENT_SELECTORS = selectorsOf(designStylesheet)
  .flatMap((selector) => selector.split(','))
  .map((selector) => selector.trim())
  .filter((selector) => selector.includes('.et-') && !selector.includes('::'))

function designElements(root: Element): Element[] {
  return [root, ...root.querySelectorAll('*')].filter(
    (element) =>
      [...element.classList].some((name) => name.startsWith('et-')) ||
      COMPONENT_SELECTORS.some((selector) => element.matches(selector)),
  )
}

// Each state brings the screens to one state to inspect and returns their root.
type State = { name: string; reach: () => Promise<Element> }

function states(): State[] {
  let wrapper: VueWrapper
  const root = () => screenOf(wrapper).element
  const fresh = async (reach: () => Promise<VueWrapper>) => {
    mounted.splice(0).forEach((mountedWrapper) => mountedWrapper.unmount())
    wrapper = await reach()
    return root()
  }
  return [
    { name: 'password prompt', reach: () => fresh(() => showPrompt()) },
    {
      name: 'refused password prompt',
      reach: async () => {
        await submitPassword(wrapper, 'not-the-password')
        expect(dangers(wrapper)).toHaveLength(1)
        return root()
      },
    },
    {
      name: 'destroy dialog from the prompt',
      reach: async () => {
        await showDestroy(wrapper)
        return root()
      },
    },
    {
      name: 'refused destroy dialog',
      reach: async () => {
        const dialog = wrapper.get('[data-testid="destroy-dialog"]')
        await dialog.get('[data-testid="destruction-key"]').setValue('not-the-key')
        await dialog.trigger('submit')
        await flushPromises()
        expect(dialog.findAll('.et-callout--danger')).toHaveLength(1)
        return root()
      },
    },
    {
      name: 'opened vault with two documents',
      reach: async () => {
        await fresh(() => openVault())
        expect(titles(wrapper)).toHaveLength(2)
        return root()
      },
    },
    {
      name: 'destroy dialog from the opened vault',
      reach: async () => {
        await showDestroy(wrapper)
        return root()
      },
    },
    {
      name: 'add form',
      reach: async () => {
        document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
        await flushPromises()
        await wrapper.get('[data-testid="add-document"]').trigger('click')
        return root()
      },
    },
    {
      name: 'document view',
      reach: async () => {
        await wrapper.get('[data-testid="document-form"] .et-btn--secondary').trigger('click')
        await flushPromises()
        await readRow(wrapper, HOUSE.title)
        expect(wrapper.find('[data-testid="document-body"]').exists()).toBe(true)
        return root()
      },
    },
    {
      name: 'opened vault whose listing failed twice',
      reach: async () => {
        instance.force('GET', listing(FAMILY.id), 500, 500)
        await fresh(() => openVault())
        expect(dangers(wrapper)).toHaveLength(1)
        return root()
      },
    },
  ]
}

describe('the vault screens and the app stylesheet', () => {
  let sheet: HTMLStyleElement

  beforeEach(() => {
    sheet = document.createElement('style')
    sheet.textContent = appStylesheet
    document.head.append(sheet)
  })

  afterEach(() => {
    sheet.remove()
  })

  it('vault_screens_take_no_rule_from_the_app_stylesheet', async () => {
    const all = selectors(sheet.sheet!.cssRules)
    expect(all.length).toBeGreaterThan(0)
    expect(COMPONENT_SELECTORS.length).toBeGreaterThan(0)
    const found: string[] = []
    const seen = new Set<string>()

    for (const state of states()) {
      const root = await state.reach()
      const elements = designElements(root)
      for (const component of ['et-dialog', 'et-field', 'et-btn', 'et-callout']) {
        if (root.querySelector(`.${component}`) !== null) {
          seen.add(component)
        }
      }
      for (const selector of all) {
        for (const element of elements.filter((candidate) => candidate.matches(selector))) {
          found.push(`${state.name}: ${selector} matches ${describeElement(element)}`)
        }
      }
    }

    expect([...seen].sort()).toEqual(['et-btn', 'et-callout', 'et-dialog', 'et-field'])
    expect(found).toEqual([])
  })

  it('vault_screens_carry_no_inline_styling', async () => {
    const found: string[] = []
    let sawDialog = false

    for (const state of states()) {
      const root = await state.reach()
      sawDialog ||= root.querySelector('.et-dialog') !== null
      for (const element of [root, ...root.querySelectorAll('*')]) {
        if (element.hasAttribute('style')) {
          found.push(`${state.name}: style="${element.getAttribute('style')}" on ${describeElement(element)}`)
        }
        for (const name of COLOUR_ATTRIBUTES) {
          const value = element.getAttribute(name)
          if (value !== null && value !== 'currentColor' && value !== 'none') {
            found.push(`${state.name}: ${name}="${value}" on ${describeElement(element)}`)
          }
        }
      }
    }

    expect(sawDialog, 'no state rendered the destroy dialog').toBe(true)
    expect(found).toEqual([])
  })
})
