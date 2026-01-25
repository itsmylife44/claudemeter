<script lang="ts">
  import type { UsageState } from '$lib/types/usage';

  interface Props {
    usageState: UsageState | null;
    loading?: boolean;
    error?: string | null;
    compact?: boolean;
    onRefresh?: () => void;
    onSettings?: () => void;
  }

  let { 
    usageState, 
    loading = false, 
    error = null,
    compact = false,
    onRefresh,
    onSettings
  }: Props = $props();

  const limits = $derived(usageState?.limits ?? []);
  const primaryLimit = $derived(limits.find(l => l.limit_type === 'FiveHour') ?? limits[0]);
  const secondaryLimit = $derived(limits.find(l => l.limit_type === 'SevenDay') ?? limits[1]);
  const sonnetLimit = $derived(limits.find(l => l.limit_type === 'Sonnet'));

  function getColor(percentage: number): string {
    if (percentage >= 90) return 'var(--color-deep-bronze, #8B4513)';
    if (percentage >= 70) return 'var(--color-bronze, #CD7F32)';
    return 'var(--color-gold, #D4AF37)';
  }

  function getStrokeDasharray(percentage: number, radius: number): string {
    const circumference = 2 * Math.PI * radius;
    const filled = (percentage / 100) * circumference;
    return `${filled} ${circumference}`;
  }

  function getGlow(percentage: number): string {
    if (percentage >= 90) return '0 0 15px rgba(139, 69, 19, 0.5)';
    if (percentage >= 70) return '0 0 15px rgba(205, 127, 50, 0.5)';
    return '0 0 15px rgba(212, 175, 55, 0.5)';
  }
</script>

<div class="popover" class:compact>
  <div class="drag-region" data-tauri-drag-region></div>
  <div class="corner-decor top-left"></div>
  <div class="corner-decor top-right"></div>
  <div class="corner-decor bottom-left"></div>
  <div class="corner-decor bottom-right"></div>

  {#if error}
    <div class="error-state">
      <div class="error-diamond">
        <span>!</span>
      </div>
      <span class="error-msg">{error}</span>
      <button class="btn-art-deco" onclick={onRefresh}>RETRY</button>
    </div>
  {:else if !usageState}
    <div class="loading-state">
      <div class="spinner-deco"></div>
      <span>LOADING USAGE DATA</span>
    </div>
  {:else if compact}
    <div class="compact-content">
      <div class="compact-row">
        <span class="compact-label">5H</span>
        <div class="compact-bar-track">
          <div 
            class="compact-bar-fill" 
            style="width: {primaryLimit?.percentage ?? 0}%; background: {getColor(primaryLimit?.percentage ?? 0)}; box-shadow: {getGlow(primaryLimit?.percentage ?? 0)}"
          ></div>
        </div>
        <span class="compact-value" style="color: {getColor(primaryLimit?.percentage ?? 0)}">{Math.round(primaryLimit?.percentage ?? 0)}%</span>
        {#if primaryLimit?.reset_time}<span class="compact-reset">↻{primaryLimit.reset_time}</span>{/if}
      </div>
      {#if sonnetLimit}
        <div class="compact-row">
          <span class="compact-label">Sonnet</span>
          <div class="compact-bar-track">
            <div 
              class="compact-bar-fill" 
              style="width: {sonnetLimit.percentage}%; background: {getColor(sonnetLimit.percentage)}; box-shadow: {getGlow(sonnetLimit.percentage)}"
            ></div>
          </div>
          <span class="compact-value" style="color: {getColor(sonnetLimit.percentage)}">{Math.round(sonnetLimit.percentage)}%</span>
        </div>
      {/if}
      <div class="compact-row">
        <span class="compact-label">7D</span>
        <div class="compact-bar-track">
          <div 
            class="compact-bar-fill" 
            style="width: {secondaryLimit?.percentage ?? 0}%; background: {getColor(secondaryLimit?.percentage ?? 0)}; box-shadow: {getGlow(secondaryLimit?.percentage ?? 0)}"
          ></div>
        </div>
        <span class="compact-value" style="color: {getColor(secondaryLimit?.percentage ?? 0)}">{Math.round(secondaryLimit?.percentage ?? 0)}%</span>
        <button class="dot-btn" class:loading onclick={onRefresh} disabled={loading} title="Refresh">●</button>
        <button class="icon-btn small" onclick={onSettings} title="Settings">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
            <path stroke-linecap="square" stroke-linejoin="miter" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
            <path stroke-linecap="square" stroke-linejoin="miter" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
          </svg>
        </button>
      </div>
    </div>
  {:else}
    <header class="header">
      <div class="header-line left"></div>
      <h1>USAGE</h1>
      <div class="header-line right"></div>
      <div class="header-actions">
        <button class="icon-btn" onclick={onRefresh} disabled={loading} title="Refresh">
          <svg class:spinning={loading} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
            <path stroke-linecap="square" stroke-linejoin="miter" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
          </svg>
        </button>
        <button class="icon-btn" onclick={onSettings} title="Settings">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
            <path stroke-linecap="square" stroke-linejoin="miter" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
            <path stroke-linecap="square" stroke-linejoin="miter" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
          </svg>
        </button>
      </div>
    </header>

    {#if primaryLimit}
      <div class="primary-ring">
        <svg viewBox="0 0 120 120">
          <circle 
            cx="60" cy="60" r="54" 
            fill="none" 
            stroke="rgba(212, 175, 55, 0.15)" 
            stroke-width="1"
          />
          <circle 
            cx="60" cy="60" r="50" 
            fill="none" 
            stroke="rgba(212, 175, 55, 0.2)" 
            stroke-width="6"
          />
          <circle 
            cx="60" cy="60" r="50" 
            fill="none" 
            stroke={getColor(primaryLimit.percentage)}
            stroke-width="6"
            stroke-linecap="square"
            stroke-dasharray={getStrokeDasharray(primaryLimit.percentage, 50)}
            transform="rotate(-90 60 60)"
            class="progress-ring"
            style="filter: {getGlow(primaryLimit.percentage)}"
          />
        </svg>
        <div class="ring-content">
          <span class="percentage" style="color: {getColor(primaryLimit.percentage)}">{Math.round(primaryLimit.percentage)}%</span>
          <span class="limit-label">V-HOUR LIMIT</span>
        </div>
      </div>
    {/if}

    {#if secondaryLimit}
      <div class="secondary-section">
        <div class="divider">
          <div class="divider-line"></div>
          <div class="divider-diamond"></div>
          <div class="divider-line"></div>
        </div>
        <div class="secondary-bar">
          <div class="bar-track">
            <div 
              class="bar-fill" 
              style="width: {secondaryLimit.percentage}%; background: {getColor(secondaryLimit.percentage)}; box-shadow: {getGlow(secondaryLimit.percentage)}"
            ></div>
          </div>
          <div class="bar-labels">
            <span class="bar-label">VII-DAY: {Math.round(secondaryLimit.percentage)}%</span>
            {#if primaryLimit?.reset_time}
              <span class="reset-time">RESETS {primaryLimit.reset_time}</span>
            {/if}
          </div>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .popover {
    width: 300px;
    min-height: 280px;
    background: var(--color-bg, #0A0A0A);
    padding: 24px;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    position: relative;
    border: 1px solid rgba(212, 175, 55, 0.3);
    animation: popoverIn 0.4s cubic-bezier(0.16, 1, 0.3, 1);
  }

  .drag-region {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 40px;
    cursor: grab;
    z-index: 50;
  }

  .drag-region:active {
    cursor: grabbing;
  }

  .popover.compact {
    width: 300px;
    min-height: auto;
    padding: 12px 16px;
  }

  .popover.compact .drag-region {
    height: 24px;
  }

  .popover.compact .corner-decor {
    width: 10px;
    height: 10px;
  }

  .popover.compact .corner-decor.top-left,
  .popover.compact .corner-decor.top-right {
    top: 4px;
  }

  .popover.compact .corner-decor.bottom-left,
  .popover.compact .corner-decor.bottom-right {
    bottom: 4px;
  }

  .popover.compact .corner-decor.top-left,
  .popover.compact .corner-decor.bottom-left {
    left: 4px;
  }

  .popover.compact .corner-decor.top-right,
  .popover.compact .corner-decor.bottom-right {
    right: 4px;
  }

  .compact-content {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .compact-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .compact-label {
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 11px;
    color: var(--color-gold, #D4AF37);
    width: 38px;
    text-align: right;
  }

  .compact-bar-track {
    flex: 1;
    height: 6px;
    background: rgba(212, 175, 55, 0.15);
  }

  .compact-bar-fill {
    height: 100%;
    transition: width 0.5s ease;
  }

  .compact-value {
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 12px;
    width: 32px;
    text-align: right;
  }

  .compact-reset {
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 9px;
    color: var(--color-fg-muted, #888888);
    letter-spacing: 0.05em;
    margin-left: 6px;
    white-space: nowrap;
  }

  .icon-btn.small {
    padding: 4px;
    border: none;
    background: transparent;
  }

  .icon-btn.small:hover {
    background: rgba(212, 175, 55, 0.1);
  }

  .icon-btn.small svg {
    width: 12px;
    height: 12px;
  }

  .dot-btn {
    background: transparent;
    border: none;
    color: var(--color-gold, #D4AF37);
    font-size: 10px;
    cursor: pointer;
    padding: 4px;
    opacity: 0.6;
    transition: opacity 0.2s ease;
  }

  .dot-btn:hover {
    opacity: 1;
  }

  .dot-btn:disabled {
    cursor: not-allowed;
  }

  .dot-btn.loading {
    animation: pulse 1s ease infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 0.3; }
    50% { opacity: 1; }
  }

  @keyframes popoverIn {
    from {
      opacity: 0;
      transform: translateY(-12px) scale(0.95);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .corner-decor {
    position: absolute;
    width: 16px;
    height: 16px;
    pointer-events: none;
  }

  .corner-decor.top-left {
    top: 8px;
    left: 8px;
    border-top: 2px solid var(--color-gold, #D4AF37);
    border-left: 2px solid var(--color-gold, #D4AF37);
  }

  .corner-decor.top-right {
    top: 8px;
    right: 8px;
    border-top: 2px solid var(--color-gold, #D4AF37);
    border-right: 2px solid var(--color-gold, #D4AF37);
  }

  .corner-decor.bottom-left {
    bottom: 8px;
    left: 8px;
    border-bottom: 2px solid var(--color-gold, #D4AF37);
    border-left: 2px solid var(--color-gold, #D4AF37);
  }

  .corner-decor.bottom-right {
    bottom: 8px;
    right: 8px;
    border-bottom: 2px solid var(--color-gold, #D4AF37);
    border-right: 2px solid var(--color-gold, #D4AF37);
  }

  .header {
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 20px;
    gap: 12px;
    position: relative;
  }

  .header h1 {
    margin: 0;
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 14px;
    font-weight: 400;
    color: var(--color-gold, #D4AF37);
    letter-spacing: 0.3em;
  }

  .header-line {
    flex: 1;
    height: 1px;
    background: linear-gradient(90deg, transparent, rgba(212, 175, 55, 0.5));
  }

  .header-line.right {
    background: linear-gradient(90deg, rgba(212, 175, 55, 0.5), transparent);
  }

  .header-actions {
    position: absolute;
    right: 0;
    display: flex;
    gap: 4px;
  }

  .icon-btn {
    background: transparent;
    border: 1px solid rgba(212, 175, 55, 0.3);
    padding: 6px;
    cursor: pointer;
    color: var(--color-gold, #D4AF37);
    transition: all 0.3s ease;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .icon-btn:hover {
    background: rgba(212, 175, 55, 0.1);
    border-color: var(--color-gold, #D4AF37);
    box-shadow: 0 0 10px rgba(212, 175, 55, 0.3);
  }

  .icon-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  .icon-btn svg {
    width: 14px;
    height: 14px;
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
    margin: 0 auto 16px;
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
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 28px;
    font-weight: 400;
    letter-spacing: 0.05em;
  }

  .limit-label {
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 9px;
    color: var(--color-fg-muted, #888888);
    letter-spacing: 0.2em;
    margin-top: 2px;
  }

  .secondary-section {
    margin-top: auto;
  }

  .divider {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 16px;
  }

  .divider-line {
    flex: 1;
    height: 1px;
    background: rgba(212, 175, 55, 0.2);
  }

  .divider-diamond {
    width: 6px;
    height: 6px;
    background: var(--color-gold, #D4AF37);
    transform: rotate(45deg);
  }

  .bar-track {
    width: 100%;
    height: 4px;
    background: rgba(212, 175, 55, 0.15);
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    transition: width 0.5s ease;
  }

  .bar-labels {
    display: flex;
    justify-content: space-between;
    margin-top: 8px;
  }

  .bar-label {
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 10px;
    color: var(--color-fg-muted, #888888);
    letter-spacing: 0.15em;
  }

  .reset-time {
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 10px;
    color: var(--color-fg-muted, #888888);
    letter-spacing: 0.1em;
  }

  .loading-state,
  .error-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
    color: var(--color-fg-muted, #888888);
  }

  .loading-state span,
  .error-state span {
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 11px;
    letter-spacing: 0.2em;
  }

  .spinner-deco {
    width: 40px;
    height: 40px;
    border: 2px solid rgba(212, 175, 55, 0.2);
    border-top-color: var(--color-gold, #D4AF37);
    animation: spin 1s linear infinite;
  }

  .error-diamond {
    width: 40px;
    height: 40px;
    background: rgba(139, 69, 19, 0.2);
    border: 1px solid var(--color-deep-bronze, #8B4513);
    transform: rotate(45deg);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .error-diamond span {
    transform: rotate(-45deg);
    color: var(--color-deep-bronze, #8B4513);
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 20px;
  }

  .error-msg {
    color: var(--color-bronze, #CD7F32);
    text-align: center;
  }

  .btn-art-deco {
    background: transparent;
    border: 1px solid var(--color-gold, #D4AF37);
    color: var(--color-gold, #D4AF37);
    padding: 10px 24px;
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 11px;
    letter-spacing: 0.2em;
    cursor: pointer;
    transition: all 0.3s ease;
  }

  .btn-art-deco:hover {
    background: var(--color-gold, #D4AF37);
    color: var(--color-bg, #0A0A0A);
    box-shadow: 0 0 20px rgba(212, 175, 55, 0.4);
  }
</style>
