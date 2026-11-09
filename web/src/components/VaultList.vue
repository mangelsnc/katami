<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { Vault } from '../api'

defineProps<{ vaults: Vault[] }>()
const emit = defineEmits<{ create: []; open: [Vault] }>()
const { t } = useI18n()
</script>

<template>
  <section class="stack-tight" aria-labelledby="vaults-title">
    <div class="section-head">
      <h1 id="vaults-title" class="title-1">{{ t('vaults.title') }}</h1>
      <button
        v-if="vaults.length > 0"
        type="button"
        class="et-btn et-btn--primary"
        data-testid="create-vault"
        @click="emit('create')"
      >
        {{ t('vaults.create') }}
      </button>
    </div>

    <div v-if="vaults.length === 0" class="et-vaults">
      <div class="et-empty stack-tight" data-testid="vaults-empty">
        <p>{{ t('vaults.empty') }}</p>
        <div>
          <button
            type="button"
            class="et-btn et-btn--primary"
            data-testid="create-vault"
            @click="emit('create')"
          >
            {{ t('vaults.create') }}
          </button>
        </div>
      </div>
    </div>

    <ul v-else class="et-vaults" data-testid="vault-list">
      <li v-for="vault in vaults" :key="vault.id" class="et-vault" data-testid="vault-row">
        <span class="et-vault__lock">
          <svg
            aria-hidden="true"
            width="24"
            height="24"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <rect x="5" y="11" width="14" height="9" rx="1.5" />
            <path d="M8 11V8a4 4 0 0 1 8 0v3" />
          </svg>
        </span>
        <div class="et-vault__main">
          <p class="et-vault__name">{{ vault.name }}</p>
          <p class="et-vault__meta" data-testid="vault-meta">
            {{
              vault.threshold === vault.total
                ? t('vaults.thresholdAll', { n: vault.total })
                : t('vaults.threshold', { k: vault.threshold, n: vault.total })
            }}
          </p>
        </div>
        <button
          type="button"
          class="et-btn et-btn--secondary et-btn--sm"
          :aria-label="t('vaults.openNamed', { name: vault.name })"
          data-testid="open-vault"
          @click="emit('open', vault)"
        >
          {{ t('vaults.open') }}
        </button>
      </li>
    </ul>
  </section>
</template>
