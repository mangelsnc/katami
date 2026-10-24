import { createI18n } from 'vue-i18n'
import en from './locales/en.json'
import es from './locales/es.json'

export const SUPPORTED_LOCALES = ['en', 'es'] as const
export type Locale = (typeof SUPPORTED_LOCALES)[number]

export const DEFAULT_LOCALE: Locale = 'en'

// Heirs reach the unlock page without having configured anything, so the
// language can only come from what their browser already states (ADR 0017).
export function preferredLocale(preferences: readonly string[]): Locale {
  for (const preference of preferences) {
    const base = preference.toLowerCase().split('-')[0]
    const match = SUPPORTED_LOCALES.find((locale) => locale === base)
    if (match) {
      return match
    }
  }
  return DEFAULT_LOCALE
}

export function createAppI18n(locale: Locale = preferredLocale(navigator.languages ?? [])) {
  return createI18n({
    legacy: false,
    locale,
    fallbackLocale: DEFAULT_LOCALE,
    messages: { en, es },
  })
}
