import { describe, expect, it } from 'vitest'
import en from './en.json'
import es from './es.json'

function flatKeys(value: unknown, prefix = ''): string[] {
  if (value === null || typeof value !== 'object') {
    return [prefix]
  }
  return Object.entries(value as Record<string, unknown>).flatMap(([key, child]) =>
    flatKeys(child, prefix ? `${prefix}.${key}` : key),
  )
}

describe('locales', () => {
  it('locale_catalogues_have_the_same_keys', () => {
    expect(flatKeys(es).sort()).toEqual(flatKeys(en).sort())
  })
})
