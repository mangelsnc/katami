<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { Locale } from '../i18n'

defineProps<{ locales: readonly Locale[] }>()
const selected = defineModel<Locale>({ required: true })

const { t } = useI18n()
</script>

<template>
  <div class="et-lang" role="group" :aria-label="t('language.label')" data-testid="language-switcher">
    <button
      v-for="locale in locales"
      :key="locale"
      type="button"
      :lang="locale"
      :aria-pressed="selected === locale"
      @click="selected = locale"
    >
      {{ locale.toUpperCase() }}
    </button>
  </div>
</template>
