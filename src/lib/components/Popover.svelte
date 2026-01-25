<script lang="ts">
  import type { UsageState } from '$lib/types/usage';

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
  
  const primaryLimit = $derived(limits.find(l => l.limit_type === 'FiveHour') ?? limits[0]);
  const secondaryLimit = $derived(limits.find(l => l.limit_type === 'SevenDay') ?? limits[1]);

  function getColor(percentage: number): string {
    if (percentage >= 90) return '#ef4444';
    if (percentage >= 70) return '#f59e0b';
    return '#22c55e';
  }

  function getStrokeDasharray(percentage: number, radius: number): string {
    const circumference = 2 * Math.PI * radius;
    const filled = (percentage / 100) * circumference;
    return `${filled} ${circumference}`;
  }
</script>

<div class="popover">
  {#if error}
    <div class="error-state">
      <div class="error-icon">⚠️</div>
      <span class="error-msg">{error}</span>
      <button class="retry-btn" onclick={onRefresh}>Retry</button>
    </div>
  {:else if !usageState}
    <div class="loading-state">
      <div class="spinner"></div>
      <span>Loading usage data...</span>
    </div>
  {:else}
    <header class="header">
      <h1>Usage Overview</h1>
      <div class="header-actions">
        <button class="icon-btn" onclick={onRefresh} disabled={loading} title="Refresh">
          <svg class:spinning={loading} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
          </svg>
        </button>
        <button class="icon-btn" onclick={onSettings} title="Settings">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
            <path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
          </svg>
        </button>
      </div>
    </header>

    {#if primaryLimit}
      <div class="primary-ring">
        <svg viewBox="0 0 120 120">
          <circle 
            cx="60" cy="60" r="50" 
            fill="none" 
            stroke="#3f3f5a" 
            stroke-width="8"
          />
          <circle 
            cx="60" cy="60" r="50" 
            fill="none" 
            stroke={getColor(primaryLimit.percentage)}
            stroke-width="8"
            stroke-linecap="round"
            stroke-dasharray={getStrokeDasharray(primaryLimit.percentage, 50)}
            transform="rotate(-90 60 60)"
            class="progress-ring"
          />
        </svg>
        <div class="ring-content">
          <span class="percentage">{Math.round(primaryLimit.percentage)}%</span>
          <span class="limit-label">5-hour limit</span>
        </div>
      </div>
    {/if}

    {#if secondaryLimit}
      <div class="secondary-bar">
        <div class="bar-track">
          <div 
            class="bar-fill" 
            style="width: {secondaryLimit.percentage}%; background: {getColor(secondaryLimit.percentage)}"
          ></div>
        </div>
        <div class="bar-labels">
          <span class="bar-label">7-day: {Math.round(secondaryLimit.percentage)}%</span>
          {#if primaryLimit?.reset_time}
            <span class="reset-time">Resets in {primaryLimit.reset_time}</span>
          {/if}
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    background: transparent;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    -webkit-font-smoothing: antialiased;
  }

  .popover {
    width: 300px;
    min-height: 250px;
    background: #1e1e2e;
    border-radius: 12px;
    padding: 20px;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    box-shadow: 
      0 20px 40px rgba(0, 0, 0, 0.5),
      0 0 0 1px rgba(255, 255, 255, 0.1);
    animation: popoverIn 0.2s ease-out;
  }

  @keyframes popoverIn {
    from {
      opacity: 0;
      transform: translateY(-8px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 16px;
  }

  .header h1 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    color: white;
  }

  .header-actions {
    display: flex;
    gap: 4px;
  }

  .icon-btn {
    background: transparent;
    border: none;
    padding: 6px;
    cursor: pointer;
    border-radius: 6px;
    color: #a1a1aa;
    transition: all 0.15s ease;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .icon-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    color: white;
  }

  .icon-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .icon-btn svg {
    width: 16px;
    height: 16px;
  }

  .icon-btn svg.spinning {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  .primary-ring {
    position: relative;
    width: 120px;
    height: 120px;
    margin: 0 auto 20px;
  }

  .primary-ring svg {
    width: 100%;
    height: 100%;
  }

  .progress-ring {
    transition: stroke-dasharray 0.5s ease;
  }

  .ring-content {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }

  .percentage {
    font-size: 24px;
    font-weight: 700;
    color: white;
  }

  .limit-label {
    font-size: 11px;
    color: #a1a1aa;
    margin-top: 2px;
  }

  .secondary-bar {
    margin-top: auto;
  }

  .bar-track {
    width: 100%;
    height: 8px;
    background: #3f3f5a;
    border-radius: 4px;
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    border-radius: 4px;
    transition: width 0.5s ease;
  }

  .bar-labels {
    display: flex;
    justify-content: space-between;
    margin-top: 8px;
  }

  .bar-label {
    font-size: 11px;
    color: #a1a1aa;
  }

  .reset-time {
    font-size: 11px;
    color: #a1a1aa;
  }

  .loading-state,
  .error-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    color: #a1a1aa;
  }

  .spinner {
    width: 32px;
    height: 32px;
    border: 3px solid #3f3f5a;
    border-top-color: #6366f1;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  .loading-state span {
    font-size: 13px;
  }

  .error-icon {
    font-size: 32px;
  }

  .error-msg {
    font-size: 13px;
    color: #f87171;
    text-align: center;
  }

  .retry-btn {
    background: rgba(255, 255, 255, 0.1);
    color: white;
    border: none;
    padding: 8px 16px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 12px;
    transition: background 0.15s ease;
  }

  .retry-btn:hover {
    background: rgba(255, 255, 255, 0.15);
  }
</style>
