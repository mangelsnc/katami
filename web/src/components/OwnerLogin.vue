<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { login } from '../api'

const emit = defineEmits<{ 'logged-in': [] }>()
const { t } = useI18n()

const username = ref('')
const password = ref('')
const refused = ref(false)
const busy = ref(false)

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
  <section class="panel">
    <h2 class="title-2">{{ t('login.title') }}</h2>
    <p class="lead">{{ t('login.lead') }}</p>

    <form @submit.prevent="submit">
      <label>
        {{ t('login.username') }}
        <input v-model="username" data-testid="login-username" autocomplete="username" />
      </label>
      <label>
        {{ t('login.password') }}
        <input
          v-model="password"
          type="password"
          data-testid="login-password"
          autocomplete="current-password"
        />
      </label>

      <p v-if="refused" class="error" data-testid="login-error" role="alert">
        {{ t('login.refused') }}
      </p>

      <button type="submit" :disabled="busy" data-testid="login-submit">
        {{ t('login.submit') }}
      </button>
    </form>
  </section>
</template>
