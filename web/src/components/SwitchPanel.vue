<script setup lang="ts">
import { computed, onMounted, ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { ownerCheckIn, readSwitchState, type SwitchState } from '../api'

const { t, locale } = useI18n()

type Reading = 'reading' | 'ready' | 'absent' | 'unreadable'
const reading = ref<Reading>('reading')
const state = ref<SwitchState | null>(null)
const sending = ref(false)
const checkedIn = ref(false)
const failed = ref(false)

const titleId = useId()

type Status = 'onTrack' | 'attention' | 'notified'

const MODIFIERS: Record<Status, string> = {
  onTrack: 'et-switch__state--ok',
  attention: 'et-switch__state--warn',
  notified: 'et-switch__state--active',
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
  <div class="card">
    <section class="et-switch" :aria-labelledby="titleId" data-testid="switch-panel">
      <div class="et-switch__head">
        <div class="stack-tight">
          <h2 :id="titleId" class="title-2">{{ t('switch.title') }}</h2>
          <div
            v-if="reading === 'ready' && state"
            class="et-switch__state"
            :class="MODIFIERS[status]"
            data-testid="switch-status"
            :data-status="status"
          >
            <span class="et-switch__dot" aria-hidden="true" data-testid="switch-marker"></span>
            <span data-testid="switch-status-label">{{ t(`switch.status.${status}`) }}</span>
          </div>
        </div>
        <button
          v-if="reading === 'ready' && state"
          type="button"
          class="et-btn et-btn--secondary"
          data-testid="switch-check-in"
          :disabled="sending"
          @click="checkIn"
        >
          {{ t('switch.checkIn') }}
        </button>
      </div>

      <p v-if="reading === 'reading'" data-testid="loading">{{ t('app.loading') }}</p>

      <p v-else-if="reading === 'absent'" class="lead" data-testid="switch-absent">
        {{ t('switch.absent') }}
      </p>

      <p v-else-if="reading === 'unreadable'" class="error" data-testid="switch-unreadable">
        {{ t('switch.unreadable') }}
      </p>

      <template v-else-if="state">
        <div
          v-if="checkedIn"
          class="et-callout et-callout--success"
          role="status"
          data-testid="switch-checked-in"
        >
          <span class="et-callout__mark" aria-hidden="true">✓</span>
          <p class="et-callout__title">{{ t('switch.checkedIn') }}</p>
        </div>

        <div
          v-if="failed"
          class="et-callout et-callout--danger"
          role="alert"
          data-testid="switch-check-in-failed"
        >
          <span class="et-callout__mark" aria-hidden="true">×</span>
          <p class="et-callout__title">{{ t('switch.checkInFailed') }}</p>
        </div>

        <div
          v-if="state.activated"
          class="et-callout et-callout--danger"
          role="alert"
          data-testid="switch-activated"
        >
          <span class="et-callout__mark" aria-hidden="true">!</span>
          <p class="et-callout__title">{{ t('switch.activated.what') }}</p>
          <p class="et-callout__body">{{ t('switch.activated.checkIn') }}</p>
        </div>

        <div
          v-if="state.undelivered && !state.activated"
          class="et-callout et-callout--warning"
          role="status"
          data-testid="switch-undelivered"
        >
          <span class="et-callout__mark" aria-hidden="true">!</span>
          <p class="et-callout__title">{{ t('switch.undelivered.title', { providers }) }}</p>
          <p class="et-callout__body">
            {{ t('switch.undelivered.consequence', { providers }) }}
            {{ t('switch.undelivered.fix') }}
          </p>
        </div>

        <div
          v-if="!state.activated && state.finalGraceEndsAt !== null"
          class="warning strong"
          role="alert"
          data-testid="switch-final-grace"
        >
          <p>{{ t('switch.finalGrace', { date: date(state.finalGraceEndsAt) }) }}</p>
        </div>

        <dl class="et-facts">
          <div>
            <dt>{{ t('switch.lastCheckIn') }}</dt>
            <dd data-testid="switch-last-check-in">
              {{ state.lastCheckIn === null ? t('switch.never') : date(state.lastCheckIn) }}
            </dd>
          </div>
          <div v-if="state.activeStep && !state.activated">
            <dt>{{ t('switch.activeStep') }}</dt>
            <dd data-testid="switch-active-step">
              {{
                t(`switch.channel.${state.activeStep.channel ?? 'unknown'}`, {
                  provider: state.activeStep.provider,
                })
              }}
            </dd>
          </div>
          <div>
            <dt>{{ t('switch.nextSend') }}</dt>
            <dd data-testid="switch-next-send">
              {{ state.nextSend === null ? t('switch.nothingMore') : date(state.nextSend) }}
            </dd>
          </div>
        </dl>

        <p class="muted body-sm">{{ t('switch.checkInHelp') }}</p>
      </template>
    </section>
  </div>
</template>
