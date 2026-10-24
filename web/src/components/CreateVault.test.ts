import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import CreateVault from './CreateVault.vue'
import { createAppI18n } from '../i18n'

vi.mock('../api', () => ({ createVault: vi.fn() }))

function mountForm() {
  return mount(CreateVault, { global: { plugins: [createAppI18n('en')] } })
}

async function nameHeirs(wrapper: ReturnType<typeof mountForm>, names: string[]) {
  for (let i = wrapper.findAll('[data-testid^="heir-name-"]').length; i < names.length; i += 1) {
    await wrapper.get('[data-testid="add-heir"]').trigger('click')
  }
  for (const [index, name] of names.entries()) {
    await wrapper.get(`[data-testid="heir-name-${index}"]`).setValue(name)
  }
}

describe('CreateVault', () => {
  it('create_form_rejects_invalid_threshold', async () => {
    const wrapper = mountForm()
    await wrapper.get('[data-testid="vault-name"]').setValue('Legacy')
    await nameHeirs(wrapper, ['Ana', 'Bruno', 'Carla'])

    const submit = () => wrapper.get('[data-testid="create-submit"]')

    await wrapper.get('[data-testid="threshold"]').setValue(2)
    expect(submit().attributes('disabled')).toBeUndefined()

    await wrapper.get('[data-testid="threshold"]').setValue(4)
    expect(submit().attributes('disabled')).toBeDefined()
    expect(wrapper.find('[data-testid="threshold-too-high"]').exists()).toBe(true)

    await wrapper.get('[data-testid="threshold"]').setValue(1)
    expect(submit().attributes('disabled')).toBeDefined()
    expect(wrapper.find('[data-testid="threshold-too-low"]').exists()).toBe(true)

    await wrapper.get('[data-testid="threshold"]').setValue(3)
    expect(submit().attributes('disabled')).toBeUndefined()

    // Removing an heir makes a threshold that was valid too high, so the
    // rule has to follow the rows rather than being checked once.
    await wrapper.get('[data-testid="remove-heir-2"]').trigger('click')
    expect(submit().attributes('disabled')).toBeDefined()
  })

  it('create_form_needs_a_name', async () => {
    const wrapper = mountForm()
    await nameHeirs(wrapper, ['Ana', 'Bruno'])
    await wrapper.get('[data-testid="threshold"]').setValue(2)

    expect(wrapper.get('[data-testid="create-submit"]').attributes('disabled')).toBeDefined()

    await wrapper.get('[data-testid="vault-name"]').setValue('Legacy')
    expect(wrapper.get('[data-testid="create-submit"]').attributes('disabled')).toBeUndefined()
  })
})
