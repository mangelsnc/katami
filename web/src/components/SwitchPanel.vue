<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { ownerCheckIn, readSwitchState, type SwitchState } from '../api'

const { t, locale } = useI18n()

type Reading = 'reading' | 'ready' | 'absent' | 'unreadable'
const reading = ref<Reading>('reading')
const state = ref<SwitchState | null>(null)
const sending = ref(false)
const checkedIn = ref(false)
const failed = ref(false)

type Status = 'onTrack' | 'attention' | 'notified'

const MARKERS: Record<Status, string> = {
  onTrack: '✓',
  attention: '!',
  notified: '✉',
}

const status = computed<Status>(() => {
  if (state.value?.activated) {
    return 'notified'
  }
  if (state.value?.undelivered || state.value?.finalGraceEndsAt != null) {
    return 'attention'
  }
  return 'onTrack'
})

function date(epochSeconds: number): string {
  return new Intl.DateTimeFormat(locale.value, { dateStyle: 'long' }).format(
    new Date(epochSeconds * 1000),
  )
}

const providers = computed(() => (state.value?.undeliveredProviders ?? []).join(', '))

async function load() {
  try {
    state.value = await readSwitchState()
    reading.value = state.value === null ? 'absent' : 'ready'
  } catch {
    reading.value = 'unreadable'
  }
}

async function checkIn() {
  if (sending.value) {
    return
  }
  sending.value = true
  failed.value = false
  checkedIn.value = false
  try {
    await ownerCheckIn()
    checkedIn.value = true
    await load()
  } catch {
    failed.value = true
  } finally {
    sending.value = false
  }
}

onMounted(load)
</script>

<template>
  <section class="panel" data-testid="switch-panel">
    <h2 class="title-2">{{ t('switch.title') }}</h2>

    <p v-if="reading === 'reading'" data-testid="loading">{{ t('app.loading') }}</p>

    <p v-else-if="reading === 'absent'" class="lead" data-testid="switch-absent">
      {{ t('switch.absent') }}
    </p>

    <p v-else-if="reading === 'unreadable'" class="error" data-testid="switch-unreadable">
      {{ t('switch.unreadable') }}
    </p>

    <template v-else-if="state">
      <p class="status" data-testid="switch-status" :data-status="status">
        <span class="marker" aria-hidden="true" data-testid="switch-marker">{{
          MARKERS[status]
        }}</span>
        <strong data-testid="switch-status-label">{{ t(`switch.status.${status}`) }}</strong>
      </p>

      <div
        v-if="state.activated"
        class="warning strong"
        role="alert"
        data-testid="switch-activated"
      >
        <p>{{ t('switch.activated.what') }}</p>
        <p>{{ t('switch.activated.checkIn') }}</p>
      </div>

      <div
        v-if="state.undelivered"
        class="warning"
        role="alert"
        data-testid="switch-undelivered"
      >
        <p>
          <strong>{{ t('switch.undelivered.title', { providers }) }}</strong>
        </p>
        <p>{{ t('switch.undelivered.consequence', { providers }) }}</p>
        <p>{{ t('switch.undelivered.fix') }}</p>
      </div>

      <div
        v-if="!state.activated && state.finalGraceEndsAt !== null"
        class="warning strong"
        role="alert"
        data-testid="switch-final-grace"
      >
        <p>{{ t('switch.finalGrace', { date: date(state.finalGraceEndsAt) }) }}</p>
      </div>

      <dl class="facts">
        <dt>{{ t('switch.lastCheckIn') }}</dt>
        <dd data-testid="switch-last-check-in">
          {{ state.lastCheckIn === null ? t('switch.never') : date(state.lastCheckIn) }}
        </dd>
        <dt>{{ t('switch.nextSend') }}</dt>
        <dd data-testid="switch-next-send">
          {{ state.nextSend === null ? t('switch.nothingMore') : date(state.nextSend) }}
        </dd>
        <template v-if="state.activeStep && !state.activated">
          <dt>{{ t('switch.activeStep') }}</dt>
          <dd data-testid="switch-active-step">
            {{
              t(`switch.channel.${state.activeStep.channel ?? 'unknown'}`, {
                provider: state.activeStep.provider,
              })
            }}
          </dd>
        </template>
      </dl>

      <p v-if="checkedIn" role="status" data-testid="switch-checked-in">
        {{ t('switch.checkedIn') }}
      </p>
      <p v-if="failed" class="error" role="alert" data-testid="switch-check-in-failed">
        {{ t('switch.checkInFailed') }}
      </p>

      <div class="actions">
        <button
          type="button"
          class="et-btn et-btn--secondary"
          data-testid="switch-check-in"
          :disabled="sending"
          @click="checkIn"
        >
          {{ t('switch.checkIn') }}
        </button>
      </div>
      <p class="muted body-sm">{{ t('switch.checkInHelp') }}</p>
    </template>
  </section>
</template>
