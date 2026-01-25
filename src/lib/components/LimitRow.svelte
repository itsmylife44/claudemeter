<script lang="ts">
  import { getColorFromPercentage, getLimitDisplayName, type UsageSummary } from '$lib/types/usage';
  import ProgressRing from './ProgressRing.svelte';

  interface Props {
    limit: UsageSummary;
  }

  let { limit }: Props = $props();

  const displayName = $derived(getLimitDisplayName(limit.limit_type));
  const color = $derived(getColorFromPercentage(limit.percentage));
</script>

<div class="limit-row">
  <div class="ring-container">
    <ProgressRing 
      percentage={limit.percentage} 
      size={36} 
      strokeWidth={3}
      {color}
      showLabel={false}
    />
  </div>
  <div class="info">
    <div class="name">{displayName}</div>
    <div class="details">
      <span class="percentage" class:green={color === 'green'} class:orange={color === 'orange'} class:red={color === 'red'}>
        {limit.percentage}% used
      </span>
      {#if limit.reset_time}
        <span class="separator">•</span>
        <span class="reset">Resets in {limit.reset_time}</span>
      {/if}
    </div>
  </div>
</div>

<style>
  .limit-row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    margin-bottom: 8px;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.05);
    border-radius: 12px;
    transition: all 0.2s ease;
  }

  .limit-row:hover {
    background: rgba(255, 255, 255, 0.06);
    border-color: rgba(255, 255, 255, 0.1);
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
  }

  .ring-container {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .name {
    font-weight: 500;
    font-size: 13px;
    color: rgba(255, 255, 255, 0.9);
    letter-spacing: 0.01em;
  }

  .details {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .percentage {
    font-weight: 600;
  }

  .percentage.green { color: #4ade80; text-shadow: 0 0 10px rgba(74, 222, 128, 0.3); }
  .percentage.orange { color: #fbbf24; text-shadow: 0 0 10px rgba(251, 191, 36, 0.3); }
  .percentage.red { color: #f87171; text-shadow: 0 0 10px rgba(248, 113, 113, 0.3); }

  .separator {
    color: rgba(255, 255, 255, 0.2);
  }

  .reset {
    color: rgba(255, 255, 255, 0.5);
  }
</style>
