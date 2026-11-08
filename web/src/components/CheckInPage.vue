<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { confirmCheckIn, isGone, readCheckIn } from '../api'

const props = defineProps<{ token: string }>()

const { t } = useI18n()

type State = 'reading' | 'live' | 'unknown' | 'spent' | 'confirmed'
const state = ref<State>('reading')
const failed = ref(false)
const sending = ref(false)

// Only a read happens on load: link scanners open this page on their own, so
// a POST from anywhere but the button would check in for an absent owner
// (ADR 0016). check-in-page.test.ts holds that property.
onMounted(async () => {
  state.value = await readCheckIn(props.token)
})

async function confirm() {
  if (sending.value) {
    return
  }
  sending.value = true
  failed.value = false
  try {
    await confirmCheckIn(props.token)
    state.value = 'confirmed'
  } catch (error) {
    if (isGone(error)) {
      state.value = 'spent'
    } else {
      failed.value = true
    }
  } finally {
    sending.value = false
  }
}
</script>

<template>
  <section class="panel" data-testid="check-in-page">
    <h2 class="title-2">{{ t('checkIn.title') }}</h2>

    <p v-if="state === 'reading'" data-testid="loading">{{ t('app.loading') }}</p>

    <p v-else-if="state === 'spent'" data-testid="check-in-spent">{{ t('checkIn.spent') }}</p>

    <p v-else-if="state === 'confirmed'" data-testid="check-in-confirmed">
      {{ t('checkIn.confirmed') }}
    </p>

    <template v-else>
      <p>{{ t('checkIn.lead') }}</p>
      <p>{{ t('checkIn.why') }}</p>
      <p v-if="state === 'unknown'" data-testid="check-in-unchecked">{{ t('checkIn.unchecked') }}</p>
      <p v-if="failed" role="alert" data-testid="check-in-failed">{{ t('checkIn.failed') }}</p>
      <button type="button" data-testid="check-in-confirm" :disabled="sending" @click="confirm">
        {{ t('checkIn.confirm') }}
      </button>
    </template>
  </section>
</template>
