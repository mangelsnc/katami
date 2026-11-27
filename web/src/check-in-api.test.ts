import { afterEach, describe, expect, it, vi } from 'vitest'
import { confirmCheckIn, ownerCheckIn, readCheckIn } from './api'

type Call = { url: string; method: string }

function stubFetch(status: number): Call[] {
  const calls: Call[] = []
  vi.stubGlobal('fetch', (url: string, init?: RequestInit) => {
    calls.push({ url, method: init?.method ?? 'GET' })
    return Promise.resolve({
      ok: status < 400,
      status,
      json: () => Promise.resolve({ message: 'stub' }),
    } as Response)
  })
  return calls
}

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('the check-in client', () => {
  it('check_in_state_is_read_with_a_get', async () => {
    const calls = stubFetch(200)

    await expect(readCheckIn('a-token')).resolves.toBe('live')

    expect(calls).toEqual([{ url: '/api/check-in/a-token', method: 'GET' }])
  })

  it('a_spent_link_reads_as_spent_rather_than_throwing', async () => {
    stubFetch(410)

    await expect(readCheckIn('a-token')).resolves.toBe('spent')
  })

  it('check_in_read_reports_unknown_unless_the_server_says_gone', async () => {
    const calls: Call[] = []
    const answers: (() => Promise<Response>)[] = [
      () => Promise.resolve({ ok: false, status: 404, json: () => Promise.resolve({}) } as Response),
      () => Promise.resolve({ ok: false, status: 500, json: () => Promise.resolve({}) } as Response),
      () => Promise.reject(new TypeError('network down')),
    ]
    vi.stubGlobal('fetch', (url: string, init?: RequestInit) => {
      calls.push({ url, method: init?.method ?? 'GET' })
      return answers[calls.length - 1]()
    })

    for (let i = 0; i < answers.length; i++) {
      await expect(readCheckIn('a-token')).resolves.toBe('unknown')
    }

    expect(calls).toEqual(Array(3).fill({ url: '/api/check-in/a-token', method: 'GET' }))
  })

  it('confirming_a_check_in_posts', async () => {
    const calls = stubFetch(200)

    await confirmCheckIn('a-token')

    expect(calls).toEqual([{ url: '/api/check-in/a-token', method: 'POST' }])
  })

  it('a_token_is_escaped_into_the_path', async () => {
    const calls = stubFetch(200)

    await confirmCheckIn('../owner/vaults')

    expect(calls[0].url).toBe('/api/check-in/..%2Fowner%2Fvaults')
  })

  it('the_dashboard_check_in_posts_and_carries_no_token', async () => {
    const calls = stubFetch(200)

    await ownerCheckIn()

    expect(calls).toEqual([{ url: '/api/owner/check-in', method: 'POST' }])
  })
})
