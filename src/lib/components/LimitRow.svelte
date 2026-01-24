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
      size={40} 
      strokeWidth={4}
      {color}
      showLabel={false}
    />
  </div>
  <div class="info">
    <div class="name">{displayName}</div>
    <div class="details">
      <span class="percentage" class:green={color === 'green'} class:orange={color === 'orange'} class:red={color === 'red'}>
        {limit.percentage}%
      </span>
      {#if limit.reset_time}
        <span class="reset">resets in {limit.reset_time}</span>
      {/if}
    </div>
  </div>
</div>

<style>
  .limit-row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 0;
  }

  .ring-container {
    flex-shrink: 0;
  }

  .info {
    flex: 1;
    min-width: 0;
  }

  .name {
    font-weight: 500;
    font-size: 14px;
    color: #1f2937;
  }

  .details {
    display: flex;
    gap: 8px;
    font-size: 12px;
  }

  .percentage {
    font-weight: 600;
  }

  .percentage.green { color: #22c55e; }
  .percentage.orange { color: #f97316; }
  .percentage.red { color: #ef4444; }

  .reset {
    color: #6b7280;
  }

  @media (prefers-color-scheme: dark) {
    .name {
      color: #f3f4f6;
    }
    .reset {
      color: #9ca3af;
    }
  }
</style>
