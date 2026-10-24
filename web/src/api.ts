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

export class ApiError extends Error {}

async function send(path: string, init?: RequestInit): Promise<unknown> {
  const response = await fetch(path, {
    ...init,
    headers: { 'Content-Type': 'application/json', ...(init?.headers ?? {}) },
  })
  if (!response.ok) {
    throw new ApiError(String(response.status))
  }
  return response.status === 204 ? null : response.json()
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
