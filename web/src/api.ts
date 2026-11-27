export type Vault = {
  id: string
  name: string
  threshold: number
  total: number
}

export type HeirInput = {
  name: string
  email: string
  phone: string
}

export type HeirShare = {
  heir: string
  heir_id: string
  share: string
}

// Everything the instance will ever say about these secrets. Held in memory
// for as long as the screen shows it and never requested again (ADR 0015).
export type CreatedVault = {
  vault: Vault
  password: string
  destruction_key: string
  shares: HeirShare[]
}

// body is the refusal's parsed JSON, or undefined when it carried none.
export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly body?: unknown,
  ) {
    super(String(status))
  }
}

async function send(path: string, init?: RequestInit): Promise<unknown> {
  const response = await fetch(path, {
    ...init,
    headers: { 'Content-Type': 'application/json', ...(init?.headers ?? {}) },
  })
  if (!response.ok) {
    let body: unknown
    try {
      body = await response.json()
    } catch {
      body = undefined
    }
    throw new ApiError(response.status, body)
  }
  return response.status === 204 ? null : response.json()
}

// What the instance enforces on failed logins, as a refused login reports it.
export type LoginLimits = { maxFailures: number; windowSeconds: number }

export function loginLimits(body: unknown): LoginLimits | null {
  if (typeof body !== 'object' || body === null) {
    return null
  }
  const { maxFailures, windowSeconds } = body as Record<string, unknown>
  return typeof maxFailures === 'number' && typeof windowSeconds === 'number'
    ? { maxFailures, windowSeconds }
    : null
}

export async function login(username: string, password: string): Promise<void> {
  await send('/api/login', { method: 'POST', body: JSON.stringify({ username, password }) })
}

export async function logout(): Promise<void> {
  await send('/api/logout', { method: 'POST' })
}

export async function hasSession(): Promise<boolean> {
  try {
    await send('/api/owner/session')
    return true
  } catch {
    return false
  }
}

export async function listVaults(): Promise<Vault[]> {
  return (await send('/api/owner/vaults')) as Vault[]
}

export async function createVault(
  name: string,
  threshold: number,
  heirs: HeirInput[],
): Promise<CreatedVault> {
  return (await send('/api/owner/vaults', {
    method: 'POST',
    body: JSON.stringify({ name, threshold, heirs }),
  })) as CreatedVault
}

export type DocumentSummary = { id: string; title: string }

export type VaultDocument = { id: string; title: string; body: string }

function vaultPath(vault: string, rest = ''): string {
  return `/api/owner/vaults/${encodeURIComponent(vault)}${rest}`
}

function documentPath(vault: string, document: string): string {
  return vaultPath(vault, `/documents/${encodeURIComponent(document)}`)
}

// The instance holds the vault's data key for this session from here on, so
// the document requests below carry no password (ADR 0015).
export async function openVault(vault: string, password: string): Promise<void> {
  await send(vaultPath(vault, '/open'), { method: 'POST', body: JSON.stringify({ password }) })
}

export async function listDocuments(vault: string): Promise<DocumentSummary[]> {
  return (await send(vaultPath(vault, '/documents'))) as DocumentSummary[]
}

export async function addDocument(vault: string, title: string, body: string): Promise<string> {
  const created = (await send(vaultPath(vault, '/documents'), {
    method: 'POST',
    body: JSON.stringify({ title, body }),
  })) as { id: string }
  return created.id
}

export async function readDocument(vault: string, document: string): Promise<VaultDocument> {
  return (await send(documentPath(vault, document))) as VaultDocument
}

export async function deleteDocument(vault: string, document: string): Promise<void> {
  await send(documentPath(vault, document), { method: 'DELETE' })
}

export async function destroyVault(vault: string, destructionKey: string): Promise<void> {
  await send(vaultPath(vault, '/destroy'), {
    method: 'POST',
    body: JSON.stringify({ destruction_key: destructionKey }),
  })
}

export function hasStatus(error: unknown, status: number): boolean {
  return error instanceof ApiError && error.status === status
}

// 'unknown' is any failed read that is not a 410: the server answers 410 for
// every unusable token, so nothing else proves the link is dead.
export type CheckInState = 'live' | 'spent' | 'unknown'

// A GET only reads whether the link is still usable. The instance treats it
// as inert on purpose: mail gateways open links on their own, so opening one
// must never stand in for the owner (ADR 0016).
export async function readCheckIn(token: string): Promise<CheckInState> {
  try {
    await send(`/api/check-in/${encodeURIComponent(token)}`)
    return 'live'
  } catch (error) {
    return isGone(error) ? 'spent' : 'unknown'
  }
}

export function isGone(error: unknown): boolean {
  return error instanceof ApiError && error.status === 410
}

// The confirmation button's target, and the only request that checks in.
export async function confirmCheckIn(token: string): Promise<void> {
  await send(`/api/check-in/${encodeURIComponent(token)}`, { method: 'POST' })
}

export async function ownerCheckIn(): Promise<void> {
  await send('/api/owner/check-in', { method: 'POST' })
}

// Instants are seconds since the Unix epoch, as the instance stores them.
export type SwitchState = {
  lastCheckIn: number | null
  activeStep: { order: number; provider: string; channel: 'mail' | 'sms' | null } | null
  nextSend: number | null
  undelivered: boolean
  undeliveredProviders: string[]
  finalGraceEndsAt: number | null
  activated: boolean
}

// null when the instance has no check-in pipeline configured.
export async function readSwitchState(): Promise<SwitchState | null> {
  try {
    return (await send('/api/owner/switch')) as SwitchState
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) {
      return null
    }
    throw error
  }
}

function unlockPath(vault: string): string {
  return `/api/unlock/${encodeURIComponent(vault)}`
}

// The instance answers 404 for an unknown id, a vault before activation and
// one closed again by a check-in alike (ADR 0027), so all three read as closed.
export async function readUnlock(vault: string): Promise<{ total: number } | 'closed'> {
  try {
    return (await send(unlockPath(vault))) as { total: number }
  } catch (error) {
    if (hasStatus(error, 404)) {
      return 'closed'
    }
    throw error
  }
}

// Every input goes as entered: the core alone judges what is a share (Q-057).
// A 422 is the same answer for every cause, so it carries nothing to show.
export async function unlockVault(vault: string, inputs: string[]): Promise<Blob> {
  const response = await fetch(unlockPath(vault), {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ inputs }),
  })
  if (!response.ok) {
    throw new ApiError(response.status)
  }
  return response.blob()
}
