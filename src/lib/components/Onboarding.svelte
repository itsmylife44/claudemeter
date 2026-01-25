<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';

  interface Props {
    onComplete?: () => void;
  }

  let { onComplete }: Props = $props();

  type Step = 1 | 2 | 3;

  let currentStep = $state<Step>(1);
  let sessionKey = $state('');
  let showKey = $state(false);
  let validating = $state(false);
  let error = $state<string | null>(null);
  let organizationName = $state<string | null>(null);

  const romanNumerals: Record<Step, string> = { 1: 'I', 2: 'II', 3: 'III' };

  async function validateAndSave() {
    if (!sessionKey.trim()) {
      error = 'Please enter your session key';
      return;
    }

    if (!sessionKey.startsWith('sk-ant-sid')) {
      error = 'Session key should start with "sk-ant-sid"';
      return;
    }

    validating = true;
    error = null;

    try {
      const orgName = await invoke<string>('validate_session_key', { key: sessionKey });
      await invoke('save_session_key', { key: sessionKey });
      organizationName = orgName;
      currentStep = 3;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      validating = false;
    }
  }

  function finish() {
    onComplete?.();
  }
</script>

<div class="onboarding">
  <div class="drag-region" data-tauri-drag-region></div>
  <div class="corner-decor top-left"></div>
  <div class="corner-decor top-right"></div>
  <div class="corner-decor bottom-left"></div>
  <div class="corner-decor bottom-right"></div>

  <div class="progress-container">
    <div class="progress-bar" style="width: {(currentStep / 3) * 100}%"></div>
  </div>

  <div class="content">
    {#if currentStep === 1}
      <div class="step">
        <div class="sunburst"></div>
        <div class="diamond-icon">
          <span>◈</span>
        </div>
        <h1>CLAUDEMETER</h1>
        <div class="subtitle-line">
          <div class="line"></div>
          <span>WELCOME</span>
          <div class="line"></div>
        </div>
        <p class="description">
          Monitor your Claude AI usage quotas directly from your menu bar.
        </p>
        <ul class="features">
          <li>
            <span class="feature-numeral">I</span>
            <span>Track V-hour and VII-day limits</span>
          </li>
          <li>
            <span class="feature-numeral">II</span>
            <span>Color-coded indicators</span>
          </li>
          <li>
            <span class="feature-numeral">III</span>
            <span>Smart auto-refresh</span>
          </li>
        </ul>
        <button class="btn-primary" onclick={() => currentStep = 2}>
          BEGIN SETUP
          <span class="btn-arrow">→</span>
        </button>
      </div>
    {:else if currentStep === 2}
      <div class="step">
        <h1>CONNECT ACCOUNT</h1>
        <div class="subtitle-line">
          <div class="line"></div>
          <span>STEP {romanNumerals[currentStep]}</span>
          <div class="line"></div>
        </div>
        <p class="description">Enter your session key to access usage data.</p>

        <div class="instructions-card">
          <div class="card-header">
            <span class="card-numeral">◇</span>
            <span>SESSION KEY INSTRUCTIONS</span>
          </div>
          <ol class="instructions-list">
            <li><span class="step-num">I.</span> Open <a href="https://claude.ai" target="_blank">claude.ai</a> and sign in</li>
            <li><span class="step-num">II.</span> Press <kbd>F12</kbd> or <kbd>⌘⌥I</kbd></li>
            <li><span class="step-num">III.</span> Go to <strong>Application</strong> → <strong>Cookies</strong></li>
            <li><span class="step-num">IV.</span> Find <code>sessionKey</code> and copy it</li>
          </ol>
        </div>

        <div class="input-group">
          <input
            type={showKey ? 'text' : 'password'}
            class="input"
            placeholder="sk-ant-sid01-..."
            bind:value={sessionKey}
          />
          <button class="toggle-btn" onclick={() => showKey = !showKey} type="button">
            {showKey ? '◉' : '○'}
          </button>
        </div>

        {#if error}
          <div class="error-msg">
            <span class="error-icon">⚠</span>
            {error}
          </div>
        {/if}

        <button 
          class="btn-primary" 
          onclick={validateAndSave}
          disabled={validating || !sessionKey.trim()}
        >
          {#if validating}
            <div class="spinner"></div>
            VALIDATING
          {:else}
            CONNECT
          {/if}
        </button>

        <button class="back-btn" onclick={() => currentStep = 1}>← BACK</button>
      </div>
    {:else if currentStep === 3}
      <div class="step">
        <div class="sunburst success"></div>
        <div class="success-diamond">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="square" stroke-linejoin="miter" d="M5 13l4 4L19 7" />
          </svg>
        </div>
        
        <h1>CONNECTED</h1>
        <div class="subtitle-line">
          <div class="line"></div>
          <span>SUCCESS</span>
          <div class="line"></div>
        </div>
        <p class="description">Your account has been connected successfully.</p>

        {#if organizationName}
          <div class="org-card">
            <span class="org-label">ORGANIZATION</span>
            <span class="org-value">{organizationName}</span>
          </div>
        {/if}

        <button class="btn-primary" onclick={finish}>LAUNCH APPLICATION</button>
      </div>
    {/if}
  </div>

  <footer class="footer">
    <div class="step-indicators">
      {#each [1, 2, 3] as step}
        <div class="step-diamond" class:active={currentStep >= step}>
          <span>{romanNumerals[step as Step]}</span>
        </div>
        {#if step < 3}
          <div class="step-line" class:active={currentStep > step}></div>
        {/if}
      {/each}
    </div>
  </footer>
</div>

<style>
  .onboarding {
    width: 100%;
    height: 100vh;
    background: var(--color-bg, #0A0A0A);
    display: flex;
    flex-direction: column;
    color: var(--color-fg, #F2F0E4);
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    position: relative;
    overflow: hidden;
  }

  .drag-region {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 30px;
    cursor: grab;
    z-index: 100;
  }

  .drag-region:active {
    cursor: grabbing;
  }

  .corner-decor {
    position: absolute;
    width: 24px;
    height: 24px;
    pointer-events: none;
    z-index: 10;
  }

  .corner-decor.top-left {
    top: 12px;
    left: 12px;
    border-top: 2px solid var(--color-gold, #D4AF37);
    border-left: 2px solid var(--color-gold, #D4AF37);
  }

  .corner-decor.top-right {
    top: 12px;
    right: 12px;
    border-top: 2px solid var(--color-gold, #D4AF37);
    border-right: 2px solid var(--color-gold, #D4AF37);
  }

  .corner-decor.bottom-left {
    bottom: 12px;
    left: 12px;
    border-bottom: 2px solid var(--color-gold, #D4AF37);
    border-left: 2px solid var(--color-gold, #D4AF37);
  }

  .corner-decor.bottom-right {
    bottom: 12px;
    right: 12px;
    border-bottom: 2px solid var(--color-gold, #D4AF37);
    border-right: 2px solid var(--color-gold, #D4AF37);
  }

  .progress-container {
    height: 3px;
    background: rgba(212, 175, 55, 0.2);
    width: 100%;
  }

  .progress-bar {
    height: 100%;
    background: linear-gradient(90deg, var(--color-gold, #D4AF37), var(--color-gold-light, #F2E8C4));
    transition: width 0.5s ease;
    box-shadow: 0 0 10px rgba(212, 175, 55, 0.5);
  }

  .content {
    padding: 24px;
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  .step {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    animation: fadeIn 0.5s ease;
    position: relative;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(20px); }
    to { opacity: 1; transform: translateY(0); }
  }

  .sunburst {
    position: absolute;
    top: 0;
    width: 200px;
    height: 200px;
    background: radial-gradient(circle, rgba(212, 175, 55, 0.15) 0%, transparent 70%);
    pointer-events: none;
  }

  .sunburst.success {
    background: radial-gradient(circle, rgba(212, 175, 55, 0.2) 0%, transparent 70%);
  }

  .diamond-icon {
    width: 50px;
    height: 50px;
    background: transparent;
    border: 2px solid var(--color-gold, #D4AF37);
    transform: rotate(45deg);
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 20px;
    box-shadow: 0 0 20px rgba(212, 175, 55, 0.3);
  }

  .diamond-icon span {
    transform: rotate(-45deg);
    color: var(--color-gold, #D4AF37);
    font-size: 20px;
  }

  .success-diamond {
    width: 50px;
    height: 50px;
    background: var(--color-gold, #D4AF37);
    transform: rotate(45deg);
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 20px;
    box-shadow: 0 0 30px rgba(212, 175, 55, 0.5);
  }

  .success-diamond svg {
    transform: rotate(-45deg);
    width: 24px;
    height: 24px;
    color: var(--color-bg, #0A0A0A);
  }

  h1 {
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 22px;
    font-weight: 400;
    margin: 0 0 8px 0;
    text-align: center;
    color: var(--color-gold, #D4AF37);
    letter-spacing: 0.2em;
  }

  .subtitle-line {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 16px;
  }

  .subtitle-line .line {
    width: 30px;
    height: 1px;
    background: var(--color-gold, #D4AF37);
    opacity: 0.5;
  }

  .subtitle-line span {
    font-size: 10px;
    color: var(--color-fg-muted, #888888);
    letter-spacing: 0.3em;
  }

  .description {
    font-size: 12px;
    color: var(--color-fg-muted, #888888);
    text-align: center;
    margin: 0 0 20px 0;
    line-height: 1.6;
    letter-spacing: 0.05em;
  }

  .features {
    list-style: none;
    padding: 0;
    margin: 0 0 24px 0;
    width: 100%;
  }

  .features li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    margin-bottom: 8px;
    background: var(--color-bg-card, #141414);
    border: 1px solid rgba(212, 175, 55, 0.2);
    font-size: 12px;
    color: var(--color-fg, #F2F0E4);
    letter-spacing: 0.05em;
  }

  .feature-numeral {
    font-family: var(--font-display, 'Marcellus', serif);
    color: var(--color-gold, #D4AF37);
    font-size: 14px;
    width: 20px;
  }

  .btn-primary {
    width: 100%;
    padding: 14px 24px;
    background: transparent;
    border: 2px solid var(--color-gold, #D4AF37);
    color: var(--color-gold, #D4AF37);
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 12px;
    font-weight: 500;
    letter-spacing: 0.2em;
    cursor: pointer;
    transition: all 0.3s ease;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
  }

  .btn-primary:hover:not(:disabled) {
    background: var(--color-gold, #D4AF37);
    color: var(--color-bg, #0A0A0A);
    box-shadow: 0 0 30px rgba(212, 175, 55, 0.4);
  }

  .btn-primary:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .btn-arrow {
    font-size: 16px;
  }

  .instructions-card {
    background: var(--color-bg-card, #141414);
    border: 1px solid rgba(212, 175, 55, 0.3);
    padding: 16px;
    margin-bottom: 20px;
    width: 100%;
    box-sizing: border-box;
  }

  .card-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
    font-size: 10px;
    letter-spacing: 0.15em;
    color: var(--color-gold, #D4AF37);
  }

  .card-numeral {
    font-size: 12px;
  }

  .instructions-list {
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 11px;
    color: var(--color-fg-muted, #888888);
    line-height: 1.8;
  }

  .instructions-list li {
    display: flex;
    gap: 8px;
    margin-bottom: 4px;
  }

  .step-num {
    font-family: var(--font-display, 'Marcellus', serif);
    color: var(--color-gold, #D4AF37);
    min-width: 24px;
  }

  .instructions-list a {
    color: var(--color-gold, #D4AF37);
    text-decoration: none;
  }

  .instructions-list a:hover {
    text-decoration: underline;
  }

  .instructions-list kbd {
    background: rgba(212, 175, 55, 0.1);
    border: 1px solid rgba(212, 175, 55, 0.3);
    padding: 1px 4px;
    font-family: monospace;
    font-size: 10px;
    color: var(--color-fg, #F2F0E4);
  }

  .instructions-list code {
    background: rgba(212, 175, 55, 0.1);
    padding: 1px 4px;
    font-family: monospace;
    font-size: 10px;
    color: var(--color-gold, #D4AF37);
  }

  .instructions-list strong {
    color: var(--color-fg, #F2F0E4);
  }

  .input-group {
    display: flex;
    gap: 8px;
    width: 100%;
    margin-bottom: 16px;
  }

  .input {
    flex: 1;
    padding: 12px;
    background: transparent;
    border: none;
    border-bottom: 2px solid var(--color-gold, #D4AF37);
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 12px;
    color: var(--color-fg, #F2F0E4);
    letter-spacing: 0.05em;
  }

  .input::placeholder {
    color: var(--color-fg-muted, #888888);
  }

  .input:focus {
    outline: none;
    border-color: var(--color-gold-light, #F2E8C4);
    box-shadow: 0 4px 10px rgba(212, 175, 55, 0.2);
  }

  .toggle-btn {
    background: transparent;
    border: 1px solid rgba(212, 175, 55, 0.3);
    padding: 0 14px;
    cursor: pointer;
    font-size: 16px;
    color: var(--color-gold, #D4AF37);
    transition: all 0.2s ease;
  }

  .toggle-btn:hover {
    background: rgba(212, 175, 55, 0.1);
    border-color: var(--color-gold, #D4AF37);
  }

  .back-btn {
    background: none;
    border: none;
    color: var(--color-fg-muted, #888888);
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 11px;
    letter-spacing: 0.1em;
    cursor: pointer;
    padding: 12px;
    margin-top: 8px;
    transition: color 0.2s ease;
  }

  .back-btn:hover {
    color: var(--color-gold, #D4AF37);
  }

  .org-card {
    background: var(--color-bg-card, #141414);
    border: 1px solid rgba(212, 175, 55, 0.3);
    padding: 16px;
    text-align: center;
    margin-bottom: 24px;
    width: 100%;
    box-sizing: border-box;
  }

  .org-label {
    display: block;
    font-size: 9px;
    color: var(--color-fg-muted, #888888);
    margin-bottom: 4px;
    letter-spacing: 0.2em;
  }

  .org-value {
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 16px;
    color: var(--color-gold, #D4AF37);
    letter-spacing: 0.1em;
  }

  .footer {
    padding: 20px;
    display: flex;
    justify-content: center;
  }

  .step-indicators {
    display: flex;
    align-items: center;
    gap: 0;
  }

  .step-diamond {
    width: 24px;
    height: 24px;
    background: transparent;
    border: 1px solid rgba(212, 175, 55, 0.3);
    transform: rotate(45deg);
    display: flex;
    align-items: center;
    justify-content: center;
    transition: all 0.3s ease;
  }

  .step-diamond span {
    transform: rotate(-45deg);
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 10px;
    color: var(--color-fg-muted, #888888);
  }

  .step-diamond.active {
    border-color: var(--color-gold, #D4AF37);
    background: var(--color-gold, #D4AF37);
    box-shadow: 0 0 10px rgba(212, 175, 55, 0.4);
  }

  .step-diamond.active span {
    color: var(--color-bg, #0A0A0A);
  }

  .step-line {
    width: 20px;
    height: 1px;
    background: rgba(212, 175, 55, 0.3);
    transition: background 0.3s ease;
  }

  .step-line.active {
    background: var(--color-gold, #D4AF37);
  }

  .error-msg {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--color-bronze, #CD7F32);
    font-size: 11px;
    letter-spacing: 0.05em;
    margin-bottom: 16px;
    padding: 10px;
    background: rgba(205, 127, 50, 0.1);
    border: 1px solid rgba(205, 127, 50, 0.3);
    width: 100%;
    box-sizing: border-box;
  }

  .error-icon {
    font-size: 14px;
  }

  .spinner {
    width: 14px;
    height: 14px;
    border: 2px solid rgba(212, 175, 55, 0.3);
    border-top-color: var(--color-gold, #D4AF37);
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }
</style>
