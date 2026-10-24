import { describe, expect, it } from 'vitest'
import { preferredLocale } from './i18n'

describe('preferredLocale', () => {
  it('browser_preference_selects_a_supported_language', () => {
    expect(preferredLocale(['es-ES', 'en'])).toBe('es')
    expect(preferredLocale(['en-GB'])).toBe('en')
  })

  it('unsupported_browser_preference_falls_back_to_english', () => {
    expect(preferredLocale(['fr-FR', 'de'])).toBe('en')
    expect(preferredLocale([])).toBe('en')
  })
})
