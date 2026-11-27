<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { SUPPORTED_LOCALES, type Locale } from '../i18n'
import LanguageSwitch from './LanguageSwitch.vue'

defineProps<{ atVaults: boolean; canLeave: boolean }>()
const emit = defineEmits<{ vaults: []; logout: [] }>()
const locale = defineModel<Locale>('locale', { required: true })

const { t } = useI18n()
</script>

<template>
  <header class="et-header" data-testid="app-header">
    <div class="page header-row">
      <span class="et-wordmark">{{ t('app.name') }}</span>
      <nav :aria-label="t('header.nav')" class="header-nav">
        <a
          v-if="canLeave"
          href="/"
          class="label"
          :aria-current="atVaults ? 'page' : undefined"
          @click.prevent="emit('vaults')"
          >{{ t('vaults.title') }}</a
        >
      </nav>
      <div class="et-header__end">
        <LanguageSwitch v-model="locale" :locales="SUPPORTED_LOCALES" />
        <button
          v-if="canLeave"
          type="button"
          class="et-btn et-btn--secondary et-btn--sm"
          data-testid="logout"
          @click="emit('logout')"
        >
          {{ t('app.logout') }}
        </button>
      </div>
    </div>
  </header>
</template>
