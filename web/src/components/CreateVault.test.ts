import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import CreateVault from './CreateVault.vue'
import en from '../locales/en.json'
import es from '../locales/es.json'
import { createAppI18n, type Locale } from '../i18n'

vi.mock('../api', () => ({ createVault: vi.fn() }))

function mountForm(locale: Locale = 'en') {
  return mount(CreateVault, { global: { plugins: [createAppI18n(locale)] } })
}

type Form = ReturnType<typeof mountForm>

function interpolate(template: string, values: Record<string, number>) {
  return template.replace(/\{(\w+)\}/g, (_, key: string) => String(values[key]))
}

async function nameHeirs(wrapper: Form, names: string[]) {
  for (let i = wrapper.findAll('[data-testid^="heir-name-"]').length; i < names.length; i += 1) {
    await wrapper.get('[data-testid="add-heir"]').trigger('click')
  }
  for (const [index, name] of names.entries()) {
    await wrapper.get(`[data-testid="heir-name-${index}"]`).setValue(name)
  }
}

async function fillHeirs(wrapper: Form, names: string[]) {
  await nameHeirs(wrapper, names)
  for (const [index, name] of names.entries()) {
    await email(wrapper, index).setValue(`${name.toLowerCase()}@example.org`)
  }
}

const threshold = (wrapper: Form) => Number(wrapper.get('[data-testid="threshold"]').text())
const fewer = (wrapper: Form) => wrapper.get('[data-testid="threshold-fewer"]')
const more = (wrapper: Form) => wrapper.get('[data-testid="threshold-more"]')
const email = (wrapper: Form, index: number) => wrapper.get(`[data-testid="heir-email-${index}"]`)
const submit = (wrapper: Form) => wrapper.get('[data-testid="create-submit"]')
const rowCount = (wrapper: Form) => wrapper.findAll('fieldset').length

describe('CreateVault', () => {
  it('create_form_rejects_invalid_threshold', async () => {
    const wrapper = mountForm()
    await wrapper.get('[data-testid="vault-name"]').setValue('Legacy')
    await fillHeirs(wrapper, ['Ana', 'Bruno', 'Carla'])

    const enabledOnlyInRange = () => {
      const k = threshold(wrapper)
      const enabled = submit(wrapper).attributes('disabled') === undefined
      expect(enabled).toBe(k >= 2 && k <= rowCount(wrapper))
    }

    expect(threshold(wrapper)).toBe(2)
    expect(submit(wrapper).attributes('disabled')).toBeUndefined()

    // k = 1 is unreachable: the stepper stops at 2.
    expect(fewer(wrapper).attributes('disabled')).toBeDefined()
    await fewer(wrapper).trigger('click')
    expect(threshold(wrapper)).toBe(2)
    enabledOnlyInRange()

    await more(wrapper).trigger('click')
    expect(threshold(wrapper)).toBe(3)
    expect(submit(wrapper).attributes('disabled')).toBeUndefined()

    // k = 4 of 3 is unreachable: the stepper stops at the number of rows.
    expect(more(wrapper).attributes('disabled')).toBeDefined()
    await more(wrapper).trigger('click')
    expect(threshold(wrapper)).toBe(3)
    enabledOnlyInRange()

    // Removing an heir would leave k above the rows, so the rule has to
    // follow the rows rather than being checked once.
    await wrapper.get('[data-testid="remove-heir-2"]').trigger('click')
    enabledOnlyInRange()

    await wrapper.get('[data-testid="remove-heir-1"]').trigger('click')
    enabledOnlyInRange()
    expect(submit(wrapper).attributes('disabled')).toBeDefined()
  })

  it('create_form_needs_a_name', async () => {
    const wrapper = mountForm()
    await fillHeirs(wrapper, ['Ana', 'Bruno'])

    expect(submit(wrapper).attributes('disabled')).toBeDefined()

    await wrapper.get('[data-testid="vault-name"]').setValue('Legacy')
    expect(submit(wrapper).attributes('disabled')).toBeUndefined()

    await wrapper.get('[data-testid="add-heir"]').trigger('click')
    expect(submit(wrapper).attributes('disabled')).toBeDefined()

    await wrapper.get('[data-testid="heir-name-2"]').setValue('Carla')
    await email(wrapper, 2).setValue('carla@example.org')
    expect(submit(wrapper).attributes('disabled')).toBeUndefined()
  })

  it('create_vault_requires_every_heir_email', async () => {
    const wrapper = mountForm()
    await wrapper.get('[data-testid="vault-name"]').setValue('Legacy')
    await nameHeirs(wrapper, ['Ana', 'Bruno'])

    expect(submit(wrapper).attributes('disabled')).toBeDefined()

    await email(wrapper, 0).setValue('ana@example.org')
    expect(submit(wrapper).attributes('disabled')).toBeDefined()

    await email(wrapper, 1).setValue('   ')
    expect(submit(wrapper).attributes('disabled')).toBeDefined()

    await email(wrapper, 1).setValue('bruno@example.org')
    expect(submit(wrapper).attributes('disabled')).toBeUndefined()

    await email(wrapper, 0).setValue('  ')
    expect(submit(wrapper).attributes('disabled')).toBeDefined()

    await email(wrapper, 0).setValue('ana@example.org')
    expect(submit(wrapper).attributes('disabled')).toBeUndefined()
  })

  it('threshold_stepper_is_bounded_by_two_and_the_heir_count', async () => {
    for (const [locale, catalogue] of [
      ['en', en],
      ['es', es],
    ] as const) {
      const wrapper = mountForm(locale)
      await wrapper.get('[data-testid="add-heir"]').trigger('click')
      expect(rowCount(wrapper)).toBe(3)

      const sentence = () => wrapper.get('[data-testid="threshold-explained"]').text()
      const dots = wrapper.get('[data-testid="threshold-dots"]')
      expect(dots.attributes('aria-hidden')).toBe('true')
      expect(dots.findAll('span')).toHaveLength(3)

      expect(threshold(wrapper)).toBe(2)
      expect(fewer(wrapper).attributes('disabled')).toBeDefined()
      expect(more(wrapper).attributes('disabled')).toBeUndefined()
      expect(sentence()).toBe(interpolate(catalogue.create.thresholdExplained, { k: 2, n: 3 }))

      await more(wrapper).trigger('click')
      expect(threshold(wrapper)).toBe(3)
      expect(fewer(wrapper).attributes('disabled')).toBeUndefined()
      expect(more(wrapper).attributes('disabled')).toBeDefined()
      expect(sentence()).toBe(interpolate(catalogue.create.thresholdExplainedAll, { n: 3 }))
      expect(sentence()).not.toBe(interpolate(catalogue.create.thresholdExplained, { k: 3, n: 3 }))

      await fewer(wrapper).trigger('click')
      expect(threshold(wrapper)).toBe(2)
      expect(sentence()).toBe(interpolate(catalogue.create.thresholdExplained, { k: 2, n: 3 }))
    }
  })

  it('removing_an_heir_below_k_lowers_k_and_says_so', async () => {
    const wrapper = mountForm()
    await wrapper.get('[data-testid="vault-name"]').setValue('Legacy')
    await fillHeirs(wrapper, ['Ana', 'Bruno', 'Carla'])
    await more(wrapper).trigger('click')
    expect(threshold(wrapper)).toBe(3)
    expect(wrapper.find('[data-testid="threshold-lowered"]').exists()).toBe(false)

    await wrapper.get('[data-testid="remove-heir-2"]').trigger('click')

    expect(threshold(wrapper)).toBe(2)
    const lowered = wrapper.get('[data-testid="threshold-lowered"]')
    expect(lowered.attributes('role')).toBe('status')
    expect(lowered.text()).toBe(interpolate(en.create.thresholdLowered, { k: 2 }))
    expect(wrapper.get('[data-testid="threshold-explained"]').text()).toBe(
      interpolate(en.create.thresholdExplainedAll, { n: 2 }),
    )
    expect(submit(wrapper).attributes('disabled')).toBeUndefined()
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)

    await wrapper.get('[data-testid="remove-heir-1"]').trigger('click')

    expect(submit(wrapper).attributes('disabled')).toBeDefined()
    const alert = wrapper.get('[role="alert"]')
    expect(alert.text()).toBe(en.create.tooFewHeirs)
  })

  it('heir_rows_are_numbered_with_their_own_remove', async () => {
    const wrapper = mountForm()
    await nameHeirs(wrapper, ['Ana', 'Bruno', 'Carla'])

    const legends = () => wrapper.findAll('fieldset > legend').map((legend) => legend.text())
    const removeNames = () =>
      wrapper.findAll('[data-testid^="remove-heir-"]').map((button) => button.attributes('aria-label'))
    const heirNumber = (number: number) => interpolate(en.create.heirNumber, { number })
    const removeName = (number: number) => interpolate(en.create.removeHeirNumber, { number })

    expect(legends()).toEqual([1, 2, 3].map(heirNumber))
    expect(removeNames()).toEqual([1, 2, 3].map(removeName))
    expect(removeNames()).toEqual(['Remove heir 1', 'Remove heir 2', 'Remove heir 3'])

    await wrapper.get('[data-testid="remove-heir-0"]').trigger('click')

    expect(legends()).toEqual([1, 2].map(heirNumber))
    expect(removeNames()).toEqual([1, 2].map(removeName))
    const names = wrapper
      .findAll('[data-testid^="heir-name-"]')
      .map((input) => (input.element as HTMLInputElement).value)
    expect(names).toEqual(['Bruno', 'Carla'])
  })
})
