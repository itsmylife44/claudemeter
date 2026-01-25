<script lang="ts">
  import { getColorFromPercentage, type IconColor } from '$lib/types/usage';

  interface Props {
    percentage: number;
    size?: number;
    strokeWidth?: number;
    color?: IconColor;
    showLabel?: boolean;
  }

  let { 
    percentage, 
    size = 120, 
    strokeWidth = 8,
    color,
    showLabel = true 
  }: Props = $props();

  const radius = $derived((size - strokeWidth) / 2);
  const circumference = $derived(2 * Math.PI * radius);
  const offset = $derived(circumference - (Math.min(percentage, 100) / 100) * circumference);
  const displayColor = $derived(color ?? getColorFromPercentage(percentage));

  const colorValues: Record<IconColor, string> = {
    gold: '#D4AF37',
    bronze: '#CD7F32',
    copper: '#8B4513'
  };

  const glowValues: Record<IconColor, string> = {
    gold: 'drop-shadow(0 0 8px rgba(212, 175, 55, 0.6)) drop-shadow(0 0 20px rgba(212, 175, 55, 0.3))',
    bronze: 'drop-shadow(0 0 8px rgba(205, 127, 50, 0.6)) drop-shadow(0 0 20px rgba(205, 127, 50, 0.3))',
    copper: 'drop-shadow(0 0 8px rgba(139, 69, 19, 0.6)) drop-shadow(0 0 20px rgba(139, 69, 19, 0.3))'
  };

  const fontSize = $derived(Math.max(size * 0.24, 10));
</script>

<div class="progress-ring" style="width: {size}px; height: {size}px;">
  <svg width={size} height={size}>
    <circle
      class="track"
      fill="none"
      stroke-width={strokeWidth}
      r={radius}
      cx={size / 2}
      cy={size / 2}
    />
    <circle
      class="progress"
      fill="none"
      stroke={colorValues[displayColor]}
      stroke-width={strokeWidth}
      stroke-linecap="square"
      r={radius}
      cx={size / 2}
      cy={size / 2}
      style="
        stroke-dasharray: {circumference}; 
        stroke-dashoffset: {offset};
        filter: {glowValues[displayColor]};
      "
    />
    <circle
      class="outer-ring"
      fill="none"
      stroke-width="1"
      r={radius + strokeWidth / 2 + 4}
      cx={size / 2}
      cy={size / 2}
    />
  </svg>
  {#if showLabel}
    <div class="label-container">
      <span class="percentage" style="font-size: {fontSize}px; color: {colorValues[displayColor]}">{percentage}%</span>
    </div>
  {/if}
</div>

<style>
  .progress-ring {
    position: relative;
    display: inline-block;
  }

  svg {
    transform: rotate(-90deg);
    overflow: visible;
  }

  .track {
    stroke: rgba(212, 175, 55, 0.15);
  }

  .outer-ring {
    stroke: rgba(212, 175, 55, 0.2);
  }

  .progress {
    transition: stroke-dashoffset 0.5s cubic-bezier(0.4, 0, 0.2, 1);
  }

  .label-container {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .percentage {
    font-family: var(--font-display, 'Marcellus', serif);
    font-weight: 400;
    letter-spacing: 0.05em;
  }
</style>
