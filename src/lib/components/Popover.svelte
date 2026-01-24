<script lang="ts">
  import type { UsageState } from '$lib/types/usage';
  import ProgressRing from './ProgressRing.svelte';
  import LimitRow from './LimitRow.svelte';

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

  const mostUrgent = $derived(usageState?.most_urgent);
  const limits = $derived(usageState?.limits ?? []);
</script>

<div class="popover">
  <header class="header">
    <h1 class="title">Usage4Claude</h1>
    <div class="actions">
      <button class="icon-btn" onclick={onRefresh} disabled={loading} title="Refresh">
        <svg class="icon" class:spinning={loading} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
        </svg>
      </button>
      <button class="icon-btn" onclick={onSettings} title="Settings">
        <svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <circle cx="12" cy="12" r="3" />
          <path d="M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 010 2.83 2 2 0 01-2.83 0l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-2 2 2 2 0 01-2-2v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83 0 2 2 0 010-2.83l.06-.06a1.65 1.65 0 00.33-1.82 1.65 1.65 0 00-1.51-1H3a2 2 0 01-2-2 2 2 0 012-2h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 010-2.83 2 2 0 012.83 0l.06.06a1.65 1.65 0 001.82.33H9a1.65 1.65 0 001-1.51V3a2 2 0 012-2 2 2 0 012 2v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 0 2 2 0 010 2.83l-.06.06a1.65 1.65 0 00-.33 1.82V9a1.65 1.65 0 001.51 1H21a2 2 0 012 2 2 2 0 01-2 2h-.09a1.65 1.65 0 00-1.51 1z" />
        </svg>
      </button>
    </div>
  </header>

  {#if error}
    <div class="error">
      <p>{error}</p>
      <button class="retry-btn" onclick={onRefresh}>Retry</button>
    </div>
  {:else if !usageState}
    <div class="loading">
      <div class="spinner"></div>
      <p>Loading usage data...</p>
    </div>
  {:else}
    <div class="content">
      <div class="org-name">{usageState.organization_name}</div>
      
      {#if mostUrgent}
        <div class="primary-ring">
          <ProgressRing percentage={mostUrgent.percentage} size={120} strokeWidth={10} />
          {#if mostUrgent.reset_time}
            <div class="reset-info">Resets in {mostUrgent.reset_time}</div>
          {/if}
        </div>
      {/if}

      <div class="limits-list">
        {#each limits as limit (limit.limit_type)}
          <LimitRow {limit} />
        {/each}
      </div>

      {#if usageState.extra_usage}
        <div class="extra-usage">
          <div class="extra-label">Extra Usage</div>
          <div class="extra-details">
            {#if usageState.extra_usage.balance_formatted}
              <span class="balance">{usageState.extra_usage.balance_formatted} remaining</span>
            {/if}
            {#if usageState.extra_usage.limit_formatted}
              <span class="limit">of {usageState.extra_usage.limit_formatted}</span>
            {/if}
          </div>
        </div>
      {/if}
    </div>
  {/if}

  <footer class="footer">
    <span class="last-updated">
      {#if usageState?.last_updated}
        Updated: {new Date(usageState.last_updated).toLocaleTimeString()}
      {/if}
    </span>
  </footer>
</div>

<style>
  .popover {
    width: 320px;
    background: #ffffff;
    border-radius: 12px;
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
    overflow: hidden;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 16px;
    border-bottom: 1px solid #e5e7eb;
  }

  .title {
    font-size: 16px;
    font-weight: 600;
    margin: 0;
    color: #1f2937;
  }

  .actions {
    display: flex;
    gap: 8px;
  }

  .icon-btn {
    background: none;
    border: none;
    padding: 6px;
    cursor: pointer;
    border-radius: 6px;
    color: #6b7280;
    transition: background-color 0.2s, color 0.2s;
  }

  .icon-btn:hover {
    background: #f3f4f6;
    color: #1f2937;
  }

  .icon-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .icon {
    width: 20px;
    height: 20px;
  }

  .icon.spinning {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  .content {
    padding: 16px;
  }

  .org-name {
    text-align: center;
    font-size: 12px;
    color: #6b7280;
    margin-bottom: 16px;
  }

  .primary-ring {
    display: flex;
    flex-direction: column;
    align-items: center;
    margin-bottom: 20px;
  }

  .reset-info {
    margin-top: 8px;
    font-size: 12px;
    color: #6b7280;
  }

  .limits-list {
    border-top: 1px solid #e5e7eb;
    padding-top: 12px;
  }

  .extra-usage {
    margin-top: 12px;
    padding-top: 12px;
    border-top: 1px solid #e5e7eb;
  }

  .extra-label {
    font-size: 12px;
    font-weight: 500;
    color: #6b7280;
    margin-bottom: 4px;
  }

  .extra-details {
    font-size: 14px;
  }

  .balance {
    color: #22c55e;
    font-weight: 500;
  }

  .limit {
    color: #6b7280;
    margin-left: 4px;
  }

  .loading, .error {
    padding: 40px 16px;
    text-align: center;
  }

  .spinner {
    width: 32px;
    height: 32px;
    border: 3px solid #e5e7eb;
    border-top-color: #3b82f6;
    border-radius: 50%;
    animation: spin 1s linear infinite;
    margin: 0 auto 12px;
  }

  .error p {
    color: #ef4444;
    margin-bottom: 12px;
  }

  .retry-btn {
    background: #3b82f6;
    color: white;
    border: none;
    padding: 8px 16px;
    border-radius: 6px;
    cursor: pointer;
    font-weight: 500;
  }

  .retry-btn:hover {
    background: #2563eb;
  }

  .footer {
    padding: 8px 16px;
    border-top: 1px solid #e5e7eb;
    background: #f9fafb;
  }

  .last-updated {
    font-size: 11px;
    color: #9ca3af;
  }

  @media (prefers-color-scheme: dark) {
    .popover {
      background: #1f2937;
    }

    .header {
      border-bottom-color: #374151;
    }

    .title {
      color: #f3f4f6;
    }

    .icon-btn {
      color: #9ca3af;
    }

    .icon-btn:hover {
      background: #374151;
      color: #f3f4f6;
    }

    .org-name, .reset-info, .extra-label, .limit {
      color: #9ca3af;
    }

    .limits-list, .extra-usage {
      border-top-color: #374151;
    }

    .footer {
      background: #111827;
      border-top-color: #374151;
    }

    .spinner {
      border-color: #374151;
      border-top-color: #3b82f6;
    }
  }
</style>
