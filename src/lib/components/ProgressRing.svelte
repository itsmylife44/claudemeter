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
    green: 'stroke-green-500',
    orange: 'stroke-orange-500',
    red: 'stroke-red-500'
  };

  const textColorClasses: Record<IconColor, string> = {
    green: 'text-green-500',
    orange: 'text-orange-500',
    red: 'text-red-500'
  };
</script>

<div class="progress-ring" style="width: {size}px; height: {size}px;">
  <svg width={size} height={size} class="transform -rotate-90">
    <circle
      class="stroke-gray-200 dark:stroke-gray-700"
      fill="none"
      stroke-width={strokeWidth}
      r={radius}
      cx={size / 2}
      cy={size / 2}
    />
    <circle
      class={colorClasses[displayColor]}
      fill="none"
      stroke-width={strokeWidth}
      stroke-linecap="round"
      r={radius}
      cx={size / 2}
      cy={size / 2}
      style="stroke-dasharray: {circumference}; stroke-dashoffset: {offset}; transition: stroke-dashoffset 0.5s ease-in-out;"
    />
  </svg>
  {#if showLabel}
    <div class="absolute inset-0 flex items-center justify-center">
      <span class="text-2xl font-bold {textColorClasses[displayColor]}">{percentage}%</span>
    </div>
  {/if}
</div>

<style>
  .progress-ring {
    position: relative;
    display: inline-block;
  }

  .stroke-green-500 { stroke: #22c55e; }
  .stroke-orange-500 { stroke: #f97316; }
  .stroke-red-500 { stroke: #ef4444; }
  .stroke-gray-200 { stroke: #e5e7eb; }

  .text-green-500 { color: #22c55e; }
  .text-orange-500 { color: #f97316; }
  .text-red-500 { color: #ef4444; }

  @media (prefers-color-scheme: dark) {
    .stroke-gray-200 { stroke: #374151; }
  }
</style>
