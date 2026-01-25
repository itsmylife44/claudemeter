<script lang="ts">
  import type { UsageState } from '$lib/types/usage';
  import ProgressRing from './ProgressRing.svelte';
  import { getLimitDisplayName } from '$lib/types/usage';

  interface Props {
    usageState: UsageState | null;
    loading?: boolean;
    error?: string | null;
    onRefresh?: () => void;
    onSettings?: () => void;
  }

  let { 
    usageState, 
    loading = false, 
    error = null,
    onRefresh,
    onSettings
  }: Props = $props();

  const limits = $derived(usageState?.limits ?? []);
</script>

<div class="popover">
  {#if error}
    <div class="error-row">
      <span class="error-icon">⚠️</span>
      <span class="error-msg">{error}</span>
      <button class="retry-btn" onclick={onRefresh}>Retry</button>
    </div>
  {:else if !usageState}
    <div class="loading-row">
      <div class="spinner"></div>
      <span>Syncing...</span>
    </div>
  {:else}
    <div class="content">
      <div class="limits-section">
        {#each limits as limit (limit.limit_type)}
          <div class="limit-item">
            <span class="limit-name">{getLimitDisplayName(limit.limit_type)}</span>
            <ProgressRing percentage={limit.percentage} size={36} strokeWidth={3} />
            {#if limit.reset_time}
              <span class="reset-time">{limit.reset_time}</span>
            {/if}
          </div>
        {/each}
      </div>

      <div class="actions">
        <button class="icon-btn" onclick={onRefresh} disabled={loading} title="Refresh">
          <svg class="icon" class:spinning={loading} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
          </svg>
        </button>
        <button class="icon-btn" onclick={onSettings} title="Settings">
          <svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
            <path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
          </svg>
        </button>
      </div>
    </div>
  {/if}
</div>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    background: transparent;
    color: white;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    -webkit-font-smoothing: antialiased;
  }

  .popover {
    width: 100%;
    height: 100vh;
    background: linear-gradient(135deg, rgba(15, 15, 20, 0.95) 0%, rgba(10, 10, 14, 0.98) 100%);
    backdrop-filter: blur(24px);
    -webkit-backdrop-filter: blur(24px);
    display: flex;
    align-items: center;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 14px;
    overflow: hidden;
    box-shadow: 
      0 20px 40px rgba(0, 0, 0, 0.4),
      0 0 0 1px rgba(255, 255, 255, 0.05) inset;
    animation: popoverIn 0.2s ease-out;
  }

  @keyframes popoverIn {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .content {
    display: flex;
    align-items: center;
    width: 100%;
    height: 100%;
    padding: 0 14px;
    gap: 10px;
  }

  .limits-section {
    display: flex;
    flex-wrap: nowrap;
    gap: 10px;
    flex: 1;
    justify-content: center;
  }

  .limit-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    padding: 8px 18px;
    background: rgba(255, 255, 255, 0.03);
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.06);
    min-width: 75px;
    transition: all 0.2s ease;
  }

  .limit-item:hover {
    background: rgba(255, 255, 255, 0.06);
    border-color: rgba(255, 255, 255, 0.1);
    transform: translateY(-1px);
  }

  .limit-name {
    font-size: 9px;
    color: rgba(255, 255, 255, 0.5);
    text-transform: uppercase;
    letter-spacing: 0.05em;
    font-weight: 600;
  }

  .reset-time {
    font-size: 8px;
    color: rgba(255, 255, 255, 0.35);
    margin-top: -1px;
  }

  .actions {
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex-shrink: 0;
  }

  .icon-btn {
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.06);
    padding: 8px;
    cursor: pointer;
    border-radius: 8px;
    color: rgba(255, 255, 255, 0.5);
    transition: all 0.2s ease;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .icon-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    border-color: rgba(255, 255, 255, 0.15);
    color: white;
    transform: translateY(-1px);
  }

  .icon-btn:active {
    transform: translateY(0);
  }

  .icon-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
    transform: none;
  }

  .icon {
    width: 15px;
    height: 15px;
  }

  .icon.spinning {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  .loading-row, .error-row {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
    width: 100%;
    padding: 0 16px;
  }

  .spinner {
    width: 20px;
    height: 20px;
    border: 2px solid rgba(255, 255, 255, 0.1);
    border-top-color: #6366f1;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  .loading-row span {
    color: rgba(255, 255, 255, 0.5);
    font-size: 12px;
  }

  .error-icon {
    font-size: 16px;
  }

  .error-msg {
    color: #f87171;
    font-size: 12px;
    flex: 1;
  }

  .retry-btn {
    background: rgba(255, 255, 255, 0.1);
    color: white;
    border: none;
    padding: 4px 10px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 11px;
  }

  .retry-btn:hover {
    background: rgba(255, 255, 255, 0.15);
  }
</style>
