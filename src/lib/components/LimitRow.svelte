<script lang="ts">
  import { getColorFromPercentage, getLimitDisplayName, type UsageSummary } from '$lib/types/usage';
  import ProgressRing from './ProgressRing.svelte';

  interface Props {
    limit: UsageSummary;
  }

  let { limit }: Props = $props();

  const displayName = $derived(getLimitDisplayName(limit.limit_type));
  const color = $derived(getColorFromPercentage(limit.percentage));

  function toRoman(type: string): string {
    if (type === '5-Hour') return 'V-HOUR';
    if (type === '7-Day') return 'VII-DAY';
    return type.toUpperCase();
  }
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
    <div class="name">{toRoman(displayName)}</div>
    <div class="details">
      <span class="percentage" class:gold={color === 'gold'} class:bronze={color === 'bronze'} class:copper={color === 'copper'}>
        {limit.percentage}% USED
      </span>
      {#if limit.reset_time}
        <span class="separator">◆</span>
        <span class="reset">RESETS {limit.reset_time}</span>
      {/if}
    </div>
  </div>
</div>

<style>
  .limit-row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    margin-bottom: 8px;
    background: var(--color-bg-card, #141414);
    border: 1px solid rgba(212, 175, 55, 0.2);
    transition: all 0.3s ease;
    position: relative;
  }

  .limit-row::before,
  .limit-row::after {
    content: '';
    position: absolute;
    width: 8px;
    height: 8px;
  }

  .limit-row::before {
    top: 4px;
    left: 4px;
    border-top: 1px solid var(--color-gold, #D4AF37);
    border-left: 1px solid var(--color-gold, #D4AF37);
    opacity: 0.5;
    transition: opacity 0.3s ease;
  }

  .limit-row::after {
    bottom: 4px;
    right: 4px;
    border-bottom: 1px solid var(--color-gold, #D4AF37);
    border-right: 1px solid var(--color-gold, #D4AF37);
    opacity: 0.5;
    transition: opacity 0.3s ease;
  }

  .limit-row:hover {
    border-color: rgba(212, 175, 55, 0.5);
    transform: translateY(-2px);
    box-shadow: 0 0 20px rgba(212, 175, 55, 0.15);
  }

  .limit-row:hover::before,
  .limit-row:hover::after {
    opacity: 1;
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
    gap: 4px;
  }

  .name {
    font-family: var(--font-display, 'Marcellus', serif);
    font-weight: 400;
    font-size: 12px;
    color: var(--color-fg, #F2F0E4);
    letter-spacing: 0.15em;
  }

  .details {
    display: flex;
    align-items: center;
    gap: 8px;
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 10px;
    letter-spacing: 0.1em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .percentage {
    font-weight: 500;
  }

  .percentage.gold { 
    color: var(--color-gold, #D4AF37); 
    text-shadow: 0 0 10px rgba(212, 175, 55, 0.4); 
  }
  .percentage.bronze { 
    color: var(--color-bronze, #CD7F32); 
    text-shadow: 0 0 10px rgba(205, 127, 50, 0.4); 
  }
  .percentage.copper { 
    color: var(--color-deep-bronze, #8B4513); 
    text-shadow: 0 0 10px rgba(139, 69, 19, 0.4); 
  }

  .separator {
    color: var(--color-gold, #D4AF37);
    opacity: 0.4;
    font-size: 6px;
  }

  .reset {
    color: var(--color-fg-muted, #888888);
  }
</style>
