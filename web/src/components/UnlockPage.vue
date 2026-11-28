<script setup lang="ts">
import { onMounted, onUnmounted, ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { hasStatus, readUnlock, unlockVault } from '../api'

const props = defineProps<{ vault: string }>()

const { t } = useI18n()

type State = 'reading' | 'unknown' | 'closed' | 'form' | 'opened'
const state = ref<State>('reading')
const entries = ref<string[]>([])
const failure = ref<'refused' | 'unreachable' | null>(null)
const sending = ref(false)
const download = ref<string | null>(null)

const baseId = useId()

onMounted(async () => {
  try {
    const answer = await readUnlock(props.vault)
    if (answer === 'closed') {
      state.value = 'closed'
      return
    }
    entries.value = Array.from({ length: answer.total }, () => '')
    state.value = 'form'
  } catch {
    state.value = 'unknown'
  }
})

onUnmounted(() => {
  if (download.value !== null) {
    URL.revokeObjectURL(download.value)
  }
})

// The inputs leave this page only in this one request, and are dropped as
// soon as the vault opens (ADR 0027).
async function submit() {
  if (sending.value) {
    return
  }
  sending.value = true
  failure.value = null
  try {
    const zip = await unlockVault(props.vault, entries.value)
    entries.value = []
    download.value = URL.createObjectURL(zip)
    state.value = 'opened'
  } catch (error) {
    if (hasStatus(error, 404)) {
      entries.value = []
      state.value = 'closed'
    } else {
      failure.value = hasStatus(error, 422) ? 'refused' : 'unreachable'
    }
  } finally {
    sending.value = false
  }
}
</script>

<template>
  <section class="et-unlock" data-testid="unlock-page">
    <p v-if="state === 'reading'" data-testid="loading">{{ t('unlock.loading') }}</p>

    <template v-else-if="state === 'unknown'">
      <h1 class="display">{{ t('unlock.title') }}</h1>
      <p class="et-unlock__intro" role="alert">{{ t('unlock.unknown') }}</p>
    </template>

    <template v-else-if="state === 'closed'">
      <h1 class="display" data-testid="unlock-closed">{{ t('unlock.closedTitle') }}</h1>
      <p class="et-unlock__intro">{{ t('unlock.closedBody') }}</p>
      <p class="et-unlock__intro">{{ t('unlock.closedNext') }}</p>
    </template>

    <template v-else-if="state === 'opened'">
      <h1 class="display">{{ t('unlock.openedTitle') }}</h1>
      <div class="et-callout et-callout--success" data-testid="unlock-opened">
        <span class="et-callout__mark" aria-hidden="true">✓</span>
        <p class="et-callout__title">{{ t('unlock.openedLead') }}</p>
        <p class="et-callout__body">{{ t('unlock.openedBody') }}</p>
      </div>
      <div class="et-callout et-callout--warning" data-testid="unlock-plaintext-warning">
        <span class="et-callout__mark" aria-hidden="true">!</span>
        <p class="et-callout__title">{{ t('unlock.plaintextTitle') }}</p>
        <p class="et-callout__body">{{ t('unlock.plaintextBody') }}</p>
      </div>
      <a
        v-if="download !== null"
        class="et-btn et-btn--primary et-btn--block"
        :href="download"
        download="documents.zip"
        data-testid="unlock-download"
      >
        {{ t('unlock.download') }}
      </a>
    </template>

    <template v-else>
      <h1 class="display">{{ t('unlock.title') }}</h1>
      <p class="et-unlock__intro">{{ t('unlock.intro') }}</p>

      <div class="et-callout et-callout--info">
        <span class="et-callout__mark" aria-hidden="true">i</span>
        <p class="et-callout__title">{{ t('unlock.keptTitle') }}</p>
        <p class="et-callout__body">{{ t('unlock.keptBody') }}</p>
      </div>

      <div
        v-if="failure !== null"
        class="et-callout et-callout--danger"
        role="alert"
        data-testid="unlock-failed"
      >
        <span class="et-callout__mark" aria-hidden="true">×</span>
        <template v-if="failure === 'refused'">
          <p class="et-callout__title">{{ t('unlock.failedTitle') }}</p>
          <p class="et-callout__body">{{ t('unlock.failedBody') }}</p>
        </template>
        <template v-else>
          <p class="et-callout__title">{{ t('unlock.unreachableTitle') }}</p>
          <p class="et-callout__body">{{ t('unlock.unreachableBody') }}</p>
        </template>
      </div>

      <form class="unlock-form" data-testid="unlock-form" @submit.prevent="submit">
        <div class="et-unlock__inputs">
          <div v-for="(_, index) in entries" :key="index" class="et-field">
            <label class="et-field__label" :for="`${baseId}-${index}`">
              {{ t('unlock.key', { number: index + 1 }) }}
            </label>
            <input
              :id="`${baseId}-${index}`"
              v-model="entries[index]"
              class="et-input et-input--mono"
              type="text"
              autocomplete="off"
              autocapitalize="off"
              autocorrect="off"
              spellcheck="false"
              data-testid="unlock-input"
            />
          </div>
        </div>

        <button
          type="submit"
          class="et-btn et-btn--primary et-btn--block"
          :disabled="sending"
          data-testid="unlock-submit"
        >
          {{ sending ? t('unlock.opening') : t('unlock.submit') }}
        </button>
      </form>
    </template>
  </section>
</template>
