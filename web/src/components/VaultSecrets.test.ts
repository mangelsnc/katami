import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import VaultSecrets from './VaultSecrets.vue'
import { createAppI18n, type Locale } from '../i18n'
import type { CreatedVault } from '../api'

const HEIRS = ['Ana', 'Bruno', 'Carla']

function created(): CreatedVault {
  return {
    vault: { id: 'abc123', name: 'Legacy', threshold: 2, total: HEIRS.length },
    password: 'AAAAA-BBBBB-CCCCC-DDDDD-EEEEE-FFFFF-GGGGG',
    destruction_key: 'HHHHH-JJJJJ-KKKKK-LLLLL-MMMMM-NNNNN-PPPPP',
    shares: HEIRS.map((heir, i) => ({
      heir,
      heir_id: `id${i}`.padEnd(32, '0'),
      share: `{"custodian":"${heir}","data":"share-${i}"}`,
    })),
  }
}

function mountScreen(locale: Locale = 'en', vault: CreatedVault = created()) {
  return mount(VaultSecrets, {
    props: { created: vault },
    global: { plugins: [createAppI18n(locale)] },
  })
}

// Two people the owner called the same thing. Only the identifier separates
// them.
function namesakes(): CreatedVault {
  const base = created()
  return {
    ...base,
    vault: { ...base.vault, total: 2 },
    shares: [
      { heir: 'José', heir_id: 'aaaaaaaa1111111111111111111111aa', share: '{"data":"first"}' },
      { heir: 'José', heir_id: 'bbbbbbbb2222222222222222222222bb', share: '{"data":"second"}' },
    ],
  }
}

const writeText = vi.fn(async () => undefined)
const click = vi.fn()
const downloaded: string[] = []

beforeEach(() => {
  writeText.mockClear()
  click.mockClear()
  downloaded.length = 0
  vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText } })
  vi.stubGlobal('URL', { ...URL, createObjectURL: () => 'blob:x', revokeObjectURL: () => {} })
  vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
    downloaded.push(this.download)
    click()
  })
})

describe('VaultSecrets', () => {
  it('secrets_screen_requires_confirmation', async () => {
    const wrapper = mountScreen()
    const done = () => wrapper.get('[data-testid="secrets-done"]')
    const confirm = () => wrapper.get('[data-testid="confirm-stored"]')

    expect(done().attributes('disabled')).toBeDefined()
    expect(confirm().attributes('disabled')).toBeDefined()

    const boxes = wrapper.findAll('[data-testid^="stored-"]')
    expect(boxes).toHaveLength(2 + HEIRS.length)

    for (const box of boxes.slice(0, -1)) {
      await box.setValue(true)
    }
    expect(confirm().attributes('disabled')).toBeDefined()
    expect(done().attributes('disabled')).toBeDefined()

    await boxes[boxes.length - 1].setValue(true)
    expect(confirm().attributes('disabled')).toBeUndefined()

    // Every item is saved, and the screen still refuses to be left until the
    // owner states it in their own act.
    expect(done().attributes('disabled')).toBeDefined()
    expect(wrapper.emitted('done')).toBeUndefined()

    await done().trigger('click')
    expect(wrapper.emitted('done')).toBeUndefined()

    await confirm().setValue(true)
    expect(done().attributes('disabled')).toBeUndefined()
    await done().trigger('click')
    expect(wrapper.emitted('done')).toHaveLength(1)
  })

  it('secrets_screen_offers_each_share', async () => {
    const wrapper = mountScreen()
    const sample = created()

    for (const [index, share] of sample.shares.entries()) {
      const key = `share-${index}`
      const shown = wrapper.get(`[data-testid="value-${key}"]`).text()
      expect(shown).toBe(share.share)
      expect(wrapper.get(`[data-testid="secret-${key}"]`).text()).toContain(share.heir)

      await wrapper.get(`[data-testid="copy-${key}"]`).trigger('click')
      expect(writeText).toHaveBeenLastCalledWith(share.share)

      await wrapper.get(`[data-testid="download-${key}"]`).trigger('click')
    }

    expect(writeText).toHaveBeenCalledTimes(sample.shares.length)
    expect(click).toHaveBeenCalledTimes(sample.shares.length)

    // The owner's own two secrets are offered the same way, so no item on the
    // screen is left without a way to keep it.
    for (const key of ['password', 'destruction']) {
      expect(wrapper.find(`[data-testid="copy-${key}"]`).exists()).toBe(true)
      expect(wrapper.find(`[data-testid="download-${key}"]`).exists()).toBe(true)
    }
    expect(wrapper.get('[data-testid="value-password"]').text()).toBe(sample.password)
    expect(wrapper.get('[data-testid="value-destruction"]').text()).toBe(sample.destruction_key)
  })

  it('secrets_screen_says_each_secret_is_shown_once', () => {
    for (const locale of ['en', 'es'] as const) {
      const wrapper = mountScreen(locale)
      expect(wrapper.get('[data-testid="secrets-warning"]').text()).not.toBe('')
      for (const key of ['password', 'destruction', 'share-0']) {
        // Purpose and keeper: what the secret does and who holds it. A screen
        // that showed the value alone would leave the owner to guess both.
        const item = wrapper.get(`[data-testid="secret-${key}"]`)
        expect(item.find('.purpose').text()).not.toBe('')
        expect(item.find('.keeper').text()).not.toBe('')
      }
    }
  })

  it('two_heirs_sharing_a_name_download_to_different_files', async () => {
    for (const locale of ['en', 'es'] as const) {
      const wrapper = mountScreen(locale, namesakes())
      downloaded.length = 0

      await wrapper.get('[data-testid="download-share-0"]').trigger('click')
      await wrapper.get('[data-testid="download-share-1"]').trigger('click')

      expect(downloaded).toHaveLength(2)
      expect(downloaded[0]).not.toBe(downloaded[1])
      expect(downloaded[0]).toContain('aaaaaaaa')
      expect(downloaded[1]).toContain('bbbbbbbb')

      // The screen itself must tell them apart too, or the owner cannot say
      // which file belongs to which of the two.
      const first = wrapper.get('[data-testid="secret-share-0"] h3').text()
      const second = wrapper.get('[data-testid="secret-share-1"] h3').text()
      expect(first).toContain('José')
      expect(second).toContain('José')
      expect(first).not.toBe(second)
    }
  })
})
