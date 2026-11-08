<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watchEffect } from 'vue'
import { useI18n } from 'vue-i18n'
import { SUPPORTED_LOCALES, type Locale } from './i18n'
import LanguageSwitcher from './components/LanguageSwitcher.vue'
import OwnerLogin from './components/OwnerLogin.vue'
import VaultList from './components/VaultList.vue'
import CreateVault from './components/CreateVault.vue'
import VaultSecrets from './components/VaultSecrets.vue'
import CheckInPage from './components/CheckInPage.vue'
import SwitchPanel from './components/SwitchPanel.vue'
import { hasSession, listVaults, logout, type CreatedVault, type Vault } from './api'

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

type Screen = 'loading' | 'login' | 'vaults' | 'create' | 'secrets'
const screen = ref<Screen>('loading')
const vaults = ref<Vault[]>([])
const created = ref<CreatedVault | null>(null)

watchEffect(() => {
  document.documentElement.lang = current.value
})

async function showVaults() {
  vaults.value = await listVaults()
  screen.value = 'vaults'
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
  vaults.value = []
  screen.value = 'login'
}

// A reload or a closed tab loses secrets that exist nowhere else, so the
// browser's own warning is the last guard the page can raise.
function guardUnload(event: BeforeUnloadEvent) {
  if (screen.value === 'secrets') {
    event.preventDefault()
  }
}

onMounted(async () => {
  if (checkInToken !== null) {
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
  <main>
    <header>
      <h1 class="title-2">{{ t('app.name') }}</h1>
      <LanguageSwitcher v-model="current" :locales="SUPPORTED_LOCALES" />
    </header>

    <CheckInPage v-if="checkInToken !== null" :token="checkInToken" />

    <p v-else-if="screen === 'loading'" data-testid="loading">{{ t('app.loading') }}</p>

    <OwnerLogin v-else-if="screen === 'login'" @logged-in="onLoggedIn" />

    <template v-else>
      <VaultList
        v-if="screen === 'vaults'"
        :vaults="vaults"
        @create="screen = 'create'"
      />
      <SwitchPanel v-if="screen === 'vaults'" />
      <CreateVault
        v-else-if="screen === 'create'"
        @created="onCreated"
        @cancel="screen = 'vaults'"
      />
      <VaultSecrets
        v-else-if="screen === 'secrets' && created"
        :created="created"
        @done="onSecretsStored"
      />

      <button
        v-if="screen !== 'secrets'"
        type="button"
        class="quiet"
        data-testid="logout"
        @click="signOut"
      >
        {{ t('app.logout') }}
      </button>
    </template>
  </main>
</template>
