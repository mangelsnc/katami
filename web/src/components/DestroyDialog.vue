<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { destroyVault, hasStatus, type Vault } from '../api'
import { useModal } from '../modal'

// documents is known only inside the opened vault; from the password prompt
// the dialog says nothing about what the vault holds (ADR 0026, row 2).
const props = defineProps<{ vault: Vault; documents?: number }>()
const emit = defineEmits<{ destroyed: []; cancel: []; 'signed-out': [] }>()
const { t } = useI18n()

const ids = { title: useId(), limits: useId(), key: useId(), hint: useId(), error: useId() }

const layer = ref<HTMLElement | null>(null)
const dialog = ref<HTMLElement | null>(null)
const input = ref<HTMLInputElement | null>(null)
const key = ref('')
const busy = ref(false)
type Failure = 'refused' | 'failed'
const failure = ref<Failure | null>(null)

const lead = computed(() =>
  props.documents === undefined
    ? t('destroy.lead')
    : t('destroy.leadCount', { n: props.documents }, props.documents),
)

const describedBy = computed(() =>
  failure.value === null ? ids.hint : `${ids.hint} ${ids.error}`,
)

async function confirm() {
  if (busy.value || key.value.trim() === '') {
    return
  }
  busy.value = true
  failure.value = null
  try {
    await destroyVault(props.vault.id, key.value.trim())
    emit('destroyed')
  } catch (error) {
    if (hasStatus(error, 401)) {
      emit('signed-out')
      return
    }
    failure.value = hasStatus(error, 403) ? 'refused' : 'failed'
  } finally {
    busy.value = false
  }
}

// The server destroys the vault whether or not the dialog is still there, so
// a cancel while the request is in flight would lose the outcome.
function cancel() {
  if (!busy.value) {
    emit('cancel')
  }
}

useModal(layer, dialog, input, cancel)
</script>

<template>
  <div ref="layer" class="dialog-layer">
    <div
      class="dialog-scrim"
      aria-hidden="true"
      data-testid="destroy-scrim"
      @click="cancel"
    ></div>
    <div class="dialog-frame">
      <form
        ref="dialog"
        class="et-dialog"
        role="dialog"
        aria-modal="true"
        :aria-labelledby="ids.title"
        data-testid="destroy-dialog"
        @submit.prevent="confirm"
      >
        <div class="dialog-head">
          <h2 :id="ids.title" class="et-dialog__title">
            {{ t('destroy.title', { name: vault.name }) }}
          </h2>
          <p data-testid="destroy-lead">{{ lead }}</p>
        </div>

        <div class="dialog-head">
          <p :id="ids.limits" class="label">{{ t('destroy.limitsTitle') }}</p>
          <ul class="et-dialog__limits" :aria-labelledby="ids.limits" data-testid="destroy-limits">
            <li>{{ t('destroy.limitLostKey') }}</li>
            <li>{{ t('destroy.limitBackups') }}</li>
          </ul>
        </div>

        <div
          v-if="failure !== null"
          :id="ids.error"
          class="et-callout et-callout--danger"
          role="alert"
          data-testid="destroy-error"
        >
          <span class="et-callout__mark" aria-hidden="true">×</span>
          <p class="et-callout__title">
            {{ failure === 'refused' ? t('destroy.refused') : t('destroy.failed') }}
          </p>
          <p class="et-callout__body">
            {{ failure === 'refused' ? t('destroy.refusedNext') : t('destroy.failedNext') }}
          </p>
        </div>

        <div class="et-field">
          <label class="et-field__label" :for="ids.key">{{ t('destroy.key') }}</label>
          <p :id="ids.hint" class="et-field__hint">{{ t('destroy.keyHint') }}</p>
          <input
            :id="ids.key"
            ref="input"
            v-model="key"
            class="et-input et-input--mono"
            type="text"
            autocomplete="off"
            spellcheck="false"
            :aria-invalid="failure === 'refused' ? 'true' : undefined"
            :aria-describedby="describedBy"
            data-testid="destruction-key"
          />
        </div>

        <div class="et-dialog__actions">
          <button
            type="button"
            class="et-btn et-btn--quiet"
            data-testid="destroy-keep"
            @click="cancel"
          >
            {{ t('destroy.keep') }}
          </button>
          <button
            type="submit"
            class="et-btn et-btn--danger"
            :disabled="busy || key.trim() === ''"
            data-testid="destroy-confirm"
          >
            {{ t('destroy.confirm') }}
          </button>
        </div>
      </form>
    </div>
  </div>
</template>
