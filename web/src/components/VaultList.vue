<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { Vault } from '../api'

defineProps<{ vaults: Vault[] }>()
const emit = defineEmits<{ create: [] }>()
const { t } = useI18n()
</script>

<template>
  <section class="panel">
    <h2 class="title-2">{{ t('vaults.title') }}</h2>

    <p v-if="vaults.length === 0" class="lead" data-testid="vaults-empty">
      {{ t('vaults.empty') }}
    </p>

    <ul v-else class="vaults" data-testid="vault-list">
      <li v-for="vault in vaults" :key="vault.id">
        <strong>{{ vault.name }}</strong>
        <span class="muted body-sm">{{
          t('vaults.threshold', { k: vault.threshold, n: vault.total })
        }}</span>
      </li>
    </ul>

    <button type="button" data-testid="create-vault" @click="emit('create')">
      {{ t('vaults.create') }}
    </button>
  </section>
</template>
