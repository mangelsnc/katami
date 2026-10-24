<script setup lang="ts">
import { computed, onMounted, ref, watchEffect } from 'vue'
import { useI18n } from 'vue-i18n'
import { SUPPORTED_LOCALES, type Locale } from './i18n'
import LanguageSwitcher from './components/LanguageSwitcher.vue'

const { t, locale } = useI18n()

const current = computed<Locale>({
  get: () => locale.value as Locale,
  set: (value) => {
    locale.value = value
  },
})

type Health = 'checking' | 'reachable' | 'unreachable'
const health = ref<Health>('checking')

watchEffect(() => {
  document.documentElement.lang = current.value
})

onMounted(async () => {
  try {
    const response = await fetch('/health')
    health.value = response.ok ? 'reachable' : 'unreachable'
  } catch {
    health.value = 'unreachable'
  }
})
</script>

<template>
  <main>
    <LanguageSwitcher v-model="current" :locales="SUPPORTED_LOCALES" />
    <h1>{{ t('app.name') }}</h1>
    <p>{{ t('app.tagline') }}</p>
    <p data-testid="health">{{ t(`health.${health}`) }}</p>
  </main>
</template>
