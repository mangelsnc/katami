<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { Locale } from '../i18n'

defineProps<{ locales: readonly Locale[] }>()
const selected = defineModel<Locale>({ required: true })

const { t } = useI18n()
</script>

<template>
  <label>
    {{ t('language.label') }}
    <select v-model="selected" data-testid="language-switcher">
      <option v-for="locale in locales" :key="locale" :value="locale">
        {{ t(`language.${locale}`) }}
      </option>
    </select>
  </label>
</template>
