import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import CreateVault from './components/CreateVault.vue'
import VaultSecrets from './components/VaultSecrets.vue'
import { createAppI18n } from './i18n'
import type { CreatedVault } from './api'
import appStylesheet from './style.css?raw'
import designStylesheet from './design/bundle.css?raw'

vi.mock('./api', () => ({ createVault: vi.fn() }))

const CREATED: CreatedVault = {
  vault: { id: 'abc123', name: 'Legacy', threshold: 2, total: 3 },
  password: 'AAAAA-BBBBB-CCCCC-DDDDD-EEEEE-FFFFF-GGGGG',
  destruction_key: 'HHHHH-JJJJJ-KKKKK-LLLLL-MMMMM-NNNNN-PPPPP',
  shares: ['Ana', 'Bruno', 'Carla'].map((heir, i) => ({
    heir,
    heir_id: `id${i}`.padEnd(32, '0'),
    share: `{"data":"share-${i}"}`,
  })),
}

const COLOUR_ATTRIBUTES = ['fill', 'stroke', 'color', 'stop-color']

const mounted: VueWrapper[] = []

const options = () => ({ attachTo: document.body, global: { plugins: [createAppI18n('en')] } })

function attach(wrapper: VueWrapper) {
  mounted.push(wrapper)
  return wrapper
}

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
// own (.et-stepper button, .et-check input), so those count as its elements.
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

// Each state is a step that brings one screen to the state to inspect, and
// returns the screen's root.
type State = { name: string; reach: () => Promise<Element> }

function states(): State[] {
  let form: VueWrapper
  let secrets: VueWrapper
  return [
    {
      name: 'create form with three rows',
      reach: async () => {
        form = attach(mount(CreateVault, options()))
        await form.get('[data-testid="add-heir"]').trigger('click')
        expect(form.findAll('fieldset')).toHaveLength(3)
        return form.element
      },
    },
    {
      name: 'create form after a stepper press',
      reach: async () => {
        await form.get('[data-testid="threshold-more"]').trigger('click')
        expect(form.get('[data-testid="threshold"]').text()).toBe('3')
        return form.element
      },
    },
    {
      name: 'create form after a row is removed',
      reach: async () => {
        await form.get('[data-testid="remove-heir-2"]').trigger('click')
        expect(form.findAll('fieldset')).toHaveLength(2)
        return form.element
      },
    },
    {
      name: 'secrets screen before the checkbox',
      reach: async () => {
        secrets = attach(mount(VaultSecrets, { ...options(), props: { created: CREATED } }))
        return secrets.element
      },
    },
    {
      name: 'secrets screen after a copy',
      reach: async () => {
        await secrets.get('[data-testid="copy-share-0"]').trigger('click')
        await flushPromises()
        expect(secrets.get('[data-testid="status-share-0"]').text()).not.toBe('')
        return secrets.element
      },
    },
    {
      name: 'secrets screen after the checkbox',
      reach: async () => {
        await secrets.get('[data-testid="confirm-stored"]').setValue(true)
        expect(secrets.get('[data-testid="secrets-done"]').attributes('disabled')).toBeUndefined()
        return secrets.element
      },
    },
  ]
}

beforeEach(() => {
  vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText: vi.fn(async () => {}) } })
})

afterEach(() => {
  mounted.splice(0).forEach((wrapper) => wrapper.unmount())
  vi.unstubAllGlobals()
})

describe('vault creation screens', () => {
  let sheet: HTMLStyleElement

  beforeEach(() => {
    sheet = document.createElement('style')
    sheet.textContent = appStylesheet
    document.head.append(sheet)
  })

  afterEach(() => {
    sheet.remove()
  })

  it('create_and_secrets_design_elements_take_no_rule_from_the_app_stylesheet', async () => {
    const all = selectors(sheet.sheet!.cssRules)
    expect(all.length).toBeGreaterThan(0)
    expect(COMPONENT_SELECTORS.length).toBeGreaterThan(0)
    const found: string[] = []
    const seen = new Set<string>()

    for (const state of states()) {
      const root = await state.reach()
      const elements = designElements(root)
      expect(elements.length, `${state.name} renders no element with an et- class`).toBeGreaterThan(0)
      seen.add(root.matches('.et-onetime') ? 'secrets' : 'create')
      for (const selector of all) {
        for (const element of elements.filter((candidate) => candidate.matches(selector))) {
          found.push(`${state.name}: ${selector} matches ${describeElement(element)}`)
        }
      }
    }

    expect([...seen].sort()).toEqual(['create', 'secrets'])
    expect(found).toEqual([])
  })

  it('create_and_secrets_screens_carry_no_inline_styling', async () => {
    const found: string[] = []
    let sawStepper = false
    let sawSecret = false

    for (const state of states()) {
      const root = await state.reach()
      sawStepper ||= root.querySelector('.et-stepper') !== null
      sawSecret ||= root.matches('.et-secret') || root.querySelector('.et-secret') !== null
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

    expect(sawStepper, 'no state rendered the stepper').toBe(true)
    expect(sawSecret, 'no state rendered a SecretValue').toBe(true)
    expect(found).toEqual([])
  })
})
