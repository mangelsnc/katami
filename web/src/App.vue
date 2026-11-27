<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watchEffect } from 'vue'
import { useI18n } from 'vue-i18n'
import { SUPPORTED_LOCALES, type Locale } from './i18n'
import AppHeader from './components/AppHeader.vue'
import LanguageSwitch from './components/LanguageSwitch.vue'
import OwnerLogin from './components/OwnerLogin.vue'
import VaultList from './components/VaultList.vue'
import CreateVault from './components/CreateVault.vue'
import VaultSecrets from './components/VaultSecrets.vue'
import VaultScreen from './components/VaultScreen.vue'
import CheckInPage from './components/CheckInPage.vue'
import UnlockPage from './components/UnlockPage.vue'
import SwitchPanel from './components/SwitchPanel.vue'
import { hasSession, listVaults, logout, type CreatedVault, type Vault } from './api'
import { useTheme } from './theme'

const { t, locale } = useI18n()

const current = computed<Locale>({
  get: () => locale.value as Locale,
  set: (value) => {
    locale.value = value
  },
})

// The check-in link is opened from an email, often without a session, and
// must not trigger any owner request (ADR 0016).
const checkInToken = window.location.pathname.match(/^\/check-in\/([^/]+)\/?$/)?.[1] ?? null

// The address an activation notice links to (crates/server/src/activation.rs).
// Heirs open it with no session, so it sends no owner request either.
const unlockId = window.location.pathname.match(/^\/unlock\/([^/]+)\/?$/)?.[1] ?? null
const standalone = checkInToken !== null || unlockId !== null

useTheme(unlockId !== null ? 'heir' : 'owner')

type Screen = 'loading' | 'login' | 'vaults' | 'create' | 'secrets' | 'vault'
const screen = ref<Screen>('loading')
const vaults = ref<Vault[]>([])
const created = ref<CreatedVault | null>(null)
const opened = ref<Vault | null>(null)

watchEffect(() => {
  document.documentElement.lang = current.value
})

async function showVaults() {
  opened.value = null
  vaults.value = await listVaults()
  screen.value = 'vaults'
}

function openVault(vault: Vault) {
  opened.value = vault
  screen.value = 'vault'
}

async function onDestroyed(id: string) {
  vaults.value = vaults.value.filter((vault) => vault.id !== id)
  await showVaults()
}

function onSignedOut() {
  opened.value = null
  vaults.value = []
  screen.value = 'login'
}

async function onLoggedIn() {
  await showVaults()
}

function onCreated(result: CreatedVault) {
  created.value = result
  screen.value = 'secrets'
}

// The secrets are in memory only: leaving the screen is what destroys them,
// so they are dropped at the same moment the screen is left.
async function onSecretsStored() {
  created.value = null
  await showVaults()
}

async function signOut() {
  await logout()
  onSignedOut()
}

// A reload or a closed tab loses secrets that exist nowhere else, so the
// browser's own warning is the last guard the page can raise.
function guardUnload(event: BeforeUnloadEvent) {
  if (screen.value === 'secrets') {
    event.preventDefault()
  }
}

onMounted(async () => {
  if (standalone) {
    return
  }
  window.addEventListener('beforeunload', guardUnload)
  screen.value = (await hasSession()) ? 'vaults' : 'login'
  if (screen.value === 'vaults') {
    await showVaults()
  }
})

onUnmounted(() => {
  window.removeEventListener('beforeunload', guardUnload)
})
</script>

<template>
  <div class="shell">
    <template v-if="standalone || screen === 'loading' || screen === 'login'">
      <div class="corner">
        <LanguageSwitch v-model="current" :locales="SUPPORTED_LOCALES" />
      </div>
      <main class="page page--narrow column">
        <p class="et-wordmark centred">{{ t('app.name') }}</p>

        <CheckInPage v-if="checkInToken !== null" :token="checkInToken" />

        <UnlockPage v-else-if="unlockId !== null" :vault="unlockId" />

        <p v-else-if="screen === 'loading'" data-testid="loading">{{ t('app.loading') }}</p>

        <OwnerLogin v-else @logged-in="onLoggedIn" />
      </main>
    </template>

    <template v-else>
      <AppHeader
        v-model:locale="current"
        :at-vaults="screen === 'vaults'"
        :can-leave="screen !== 'secrets'"
        @vaults="showVaults"
        @logout="signOut"
      />
      <main class="page column">
        <template v-if="screen === 'vaults'">
          <SwitchPanel />
          <VaultList :vaults="vaults" @create="screen = 'create'" @open="openVault" />
        </template>
        <CreateVault
          v-else-if="screen === 'create'"
          @created="onCreated"
          @cancel="screen = 'vaults'"
        />
        <VaultScreen
          v-else-if="screen === 'vault' && opened"
          :key="opened.id"
          :vault="opened"
          @back="showVaults"
          @destroyed="onDestroyed"
          @signed-out="onSignedOut"
        />
        <VaultSecrets
          v-else-if="screen === 'secrets' && created"
          :created="created"
          @done="onSecretsStored"
        />
      </main>
    </template>
  </div>
</template>
