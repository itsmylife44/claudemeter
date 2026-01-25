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

  const colorClasses: Record<IconColor, string> = {
    green: 'stroke-green',
    orange: 'stroke-orange',
    red: 'stroke-red'
  };

  const textColorClasses: Record<IconColor, string> = {
    green: 'text-green',
    orange: 'text-orange',
    red: 'text-red'
  };

  const fontSize = $derived(Math.max(size * 0.28, 10));
</script>

<div class="progress-ring" style="width: {size}px; height: {size}px;">
  <svg width={size} height={size} class="transform -rotate-90">
    <circle
      class="stroke-bg"
      fill="none"
      stroke-width={strokeWidth}
      r={radius}
      cx={size / 2}
      cy={size / 2}
    />
    <circle
      class="{colorClasses[displayColor]} glow-effect"
      fill="none"
      stroke-width={strokeWidth}
      stroke-linecap="round"
      r={radius}
      cx={size / 2}
      cy={size / 2}
      style="stroke-dasharray: {circumference}; stroke-dashoffset: {offset};"
    />
  </svg>
  {#if showLabel}
    <div class="label-container">
      <span class="percentage {textColorClasses[displayColor]}" style="font-size: {fontSize}px">{percentage}%</span>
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
    overflow: visible; /* Allow glow to spill out */
  }

  .stroke-bg {
    stroke: rgba(255, 255, 255, 0.08);
  }

  /* Modern Palette - slightly brighter for better visibility */
  .stroke-green { stroke: #4ade80; }
  .stroke-orange { stroke: #fbbf24; }
  .stroke-red { stroke: #fb7185; }

  .text-green { color: #4ade80; }
  .text-orange { color: #fbbf24; }
  .text-red { color: #fb7185; }

  /* Glow Effects - enhanced */
  .glow-effect {
    transition: stroke-dashoffset 0.5s cubic-bezier(0.34, 1.56, 0.64, 1);
  }
  
  .stroke-green.glow-effect { 
    filter: drop-shadow(0 0 6px rgba(74, 222, 128, 0.5)) drop-shadow(0 0 2px rgba(74, 222, 128, 0.3)); 
  }
  .stroke-orange.glow-effect { 
    filter: drop-shadow(0 0 6px rgba(251, 191, 36, 0.5)) drop-shadow(0 0 2px rgba(251, 191, 36, 0.3)); 
  }
  .stroke-red.glow-effect { 
    filter: drop-shadow(0 0 6px rgba(251, 113, 133, 0.5)) drop-shadow(0 0 2px rgba(251, 113, 133, 0.3)); 
  }

  .label-container {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .percentage {
    font-weight: 700;
    letter-spacing: -0.03em;
    text-shadow: 0 1px 8px rgba(0,0,0,0.3);
  }
</style>
