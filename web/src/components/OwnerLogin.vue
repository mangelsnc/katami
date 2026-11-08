<script setup lang="ts">
import { ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { login } from '../api'

const emit = defineEmits<{ 'logged-in': [] }>()
const { t } = useI18n()

const username = ref('')
const password = ref('')
const refused = ref(false)
const busy = ref(false)

const ids = { username: useId(), password: useId(), error: useId() }

async function submit() {
  busy.value = true
  refused.value = false
  try {
    await login(username.value, password.value)
    emit('logged-in')
  } catch {
    refused.value = true
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <form class="card stack" @submit.prevent="submit">
    <div class="stack-tight">
      <h1 class="title-1">{{ t('login.title') }}</h1>
      <p class="body-sm muted">{{ t('login.lead') }}</p>
    </div>

    <div
      v-if="refused"
      :id="ids.error"
      class="et-callout et-callout--danger"
      role="alert"
      data-testid="login-error"
    >
      <span class="et-callout__mark" aria-hidden="true">×</span>
      <p class="et-callout__title">{{ t('login.refused') }}</p>
      <p class="et-callout__body">{{ t('login.refusedNext') }}</p>
    </div>

    <div class="et-field">
      <label class="et-field__label" :for="ids.username">{{ t('login.username') }}</label>
      <input
        :id="ids.username"
        v-model="username"
        class="et-input"
        autocomplete="username"
        :aria-describedby="refused ? ids.error : undefined"
        data-testid="login-username"
      />
    </div>
    <div class="et-field">
      <label class="et-field__label" :for="ids.password">{{ t('login.password') }}</label>
      <input
        :id="ids.password"
        v-model="password"
        class="et-input"
        type="password"
        autocomplete="current-password"
        :aria-describedby="refused ? ids.error : undefined"
        data-testid="login-password"
      />
    </div>

    <button
      type="submit"
      class="et-btn et-btn--primary et-btn--block"
      :disabled="busy"
      data-testid="login-submit"
    >
      {{ t('login.submit') }}
    </button>
  </form>
  <p class="caption muted centred">{{ t('login.forgot') }}</p>
</template>
