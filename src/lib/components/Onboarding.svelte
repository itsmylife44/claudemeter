<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { onMount, onDestroy } from 'svelte';

  interface Props {
    onComplete?: () => void;
  }

  let { onComplete }: Props = $props();

  type Step = 1 | 2 | 3;

  let currentStep = $state<Step>(1);
  let sessionKey = $state('');
  let validating = $state(false);
  let loggingIn = $state(false);
  let error = $state<string | null>(null);
  let organizationName = $state<string | null>(null);
  let unlistenLoginComplete: UnlistenFn | null = null;

  onMount(async () => {
    unlistenLoginComplete = await listen('login-complete', () => {
      loggingIn = false;
      organizationName = 'Your Account';
      currentStep = 3;
    });
  });

  onDestroy(() => {
    unlistenLoginComplete?.();
  });

  async function openLoginWindow() {
    loggingIn = true;
    error = null;
    try {
      await invoke('open_login_window');
    } catch (e) {
      error = `Failed to open login: ${e}`;
      loggingIn = false;
    }
  }

  async function openExternalLogin() {
    try {
      await invoke('open_external_login');
    } catch (e) {
      error = `Failed to open browser: ${e}`;
    }
  }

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
  <div class="ambient-glow top"></div>
  <div class="ambient-glow bottom"></div>

  <div class="progress-container">
    <div class="progress-bar" style="width: {(currentStep / 3) * 100}%"></div>
  </div>

  <div class="content">
    {#if currentStep === 1}
      <div class="step step-1">
        <div class="icon-container">
          <div class="icon">📊</div>
          <div class="icon-glow"></div>
        </div>
        <h1>Welcome to Usage4Claude</h1>
        <p class="description">
          Monitor your Claude AI usage quotas directly from your menu bar. 
          Stay informed about your limits across all tiers.
        </p>
        <ul class="features">
          <li>
            <span class="feature-icon">📈</span>
            <span>Track 5-hour and 7-day limits</span>
          </li>
          <li>
            <span class="feature-icon">🎨</span>
            <span>Smart color-coded indicators</span>
          </li>
          <li>
            <span class="feature-icon">🔔</span>
            <span>Intelligent auto-refresh</span>
          </li>
        </ul>
        <button class="btn primary" onclick={() => currentStep = 2}>
          Get Started
          <svg class="btn-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M13 7l5 5m0 0l-5 5m5-5H6" />
          </svg>
        </button>
      </div>
    {:else if currentStep === 2}
      <div class="step step-2">
        <h1>Connect Account</h1>
        <p class="description">
          Sign in to access your usage data.
        </p>

        <div class="login-card">
          <button 
            class="btn primary login-btn" 
            onclick={openLoginWindow}
            disabled={loggingIn}
          >
            {#if loggingIn}
              <div class="spinner-sm"></div>
              Waiting for login...
            {:else}
              Sign in with Claude
            {/if}
          </button>
          <p class="login-hint">Opens a secure login window</p>
          <button class="link-btn" onclick={openExternalLogin}>
            Having trouble? Open in Safari
          </button>
        </div>

        <div class="divider">
          <span>or enter manually</span>
        </div>

        <details class="manual-section">
          <summary>Enter session key manually</summary>
          <div class="manual-content">
            <div class="input-group">
              <input
                type="password"
                class="input"
                placeholder="sk-ant-sid01-..."
                bind:value={sessionKey}
              />
            </div>
            
            <div class="help-text">
              Found in browser cookies (claude.ai).
            </div>

            <button 
              class="btn secondary full-width" 
              onclick={validateAndSave}
              disabled={validating || !sessionKey.trim()}
            >
              {validating ? 'Validating...' : 'Save Key'}
            </button>
          </div>
        </details>

        {#if error}
          <div class="error-msg">{error}</div>
        {/if}

        <button class="back-btn" onclick={() => currentStep = 1}>
          Back
        </button>
      </div>
    {:else if currentStep === 3}
      <div class="step step-3">
        <div class="success-icon-container">
          <div class="success-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3">
              <path stroke-linecap="round" stroke-linejoin="round" d="M5 13l4 4L19 7" />
            </svg>
          </div>
          <div class="success-glow"></div>
        </div>
        
        <h1>You're All Set!</h1>
        <p class="description">
          Your account has been connected successfully.
        </p>

        {#if organizationName}
          <div class="org-card">
            <span class="label">Connected as</span>
            <span class="value">{organizationName}</span>
          </div>
        {/if}

        <button class="btn primary" onclick={finish}>
          Start Using App
        </button>
      </div>
    {/if}
  </div>

  <footer class="footer">
    <div class="step-dots">
      <div class="dot" class:active={currentStep >= 1}></div>
      <div class="dot" class:active={currentStep >= 2}></div>
      <div class="dot" class:active={currentStep >= 3}></div>
    </div>
  </footer>
</div>

<style>
  .onboarding {
    width: 100%;
    height: 100vh;
    background: rgba(8, 8, 12, 0.95);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    position: relative;
    color: white;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  }

  .ambient-glow {
    position: absolute;
    width: 200px;
    height: 200px;
    border-radius: 50%;
    filter: blur(80px);
    opacity: 0.15;
    pointer-events: none;
    z-index: 0;
  }

  .ambient-glow.top {
    top: -100px;
    left: -50px;
    background: #6366f1;
  }

  .ambient-glow.bottom {
    bottom: -100px;
    right: -50px;
    background: #a855f7;
  }

  .progress-container {
    height: 2px;
    background: rgba(255, 255, 255, 0.1);
    width: 100%;
    z-index: 1;
  }

  .progress-bar {
    height: 100%;
    background: linear-gradient(90deg, #6366f1, #a855f7);
    transition: width 0.5s cubic-bezier(0.4, 0, 0.2, 1);
    box-shadow: 0 0 10px rgba(168, 85, 247, 0.5);
  }

  .content {
    padding: 24px;
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    z-index: 1;
  }

  .step {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    animation: slideIn 0.4s cubic-bezier(0.16, 1, 0.3, 1);
  }

  @keyframes slideIn {
    from { opacity: 0; transform: translateY(20px) scale(0.95); }
    to { opacity: 1; transform: translateY(0) scale(1); }
  }

  .icon-container {
    position: relative;
    width: 80px;
    height: 80px;
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 24px;
    margin-top: 20px;
  }

  .icon {
    font-size: 48px;
    z-index: 1;
  }

  .icon-glow {
    position: absolute;
    inset: 0;
    background: radial-gradient(circle, rgba(99, 102, 241, 0.3) 0%, transparent 70%);
    filter: blur(10px);
  }

  h1 {
    font-size: 24px;
    font-weight: 700;
    margin: 0 0 12px 0;
    text-align: center;
    background: linear-gradient(135deg, #fff 0%, #a5b4fc 100%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
  }

  .description {
    font-size: 14px;
    color: rgba(255, 255, 255, 0.6);
    text-align: center;
    margin: 0 0 32px 0;
    line-height: 1.5;
    max-width: 260px;
  }

  .features {
    list-style: none;
    padding: 0;
    margin: 0 0 32px 0;
    width: 100%;
  }

  .features li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    margin-bottom: 8px;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.05);
    border-radius: 12px;
    font-size: 13px;
    color: rgba(255, 255, 255, 0.9);
  }

  .feature-icon {
    font-size: 16px;
  }

  .btn {
    padding: 12px 24px;
    border-radius: 12px;
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    width: 100%;
    border: none;
  }

  .btn.primary {
    background: linear-gradient(135deg, #6366f1 0%, #8b5cf6 100%);
    color: white;
    box-shadow: 0 4px 15px rgba(99, 102, 241, 0.3);
  }

  .btn.primary:hover:not(:disabled) {
    transform: translateY(-1px);
    box-shadow: 0 6px 20px rgba(99, 102, 241, 0.4);
  }

  .btn.secondary {
    background: rgba(255, 255, 255, 0.1);
    color: white;
  }

  .btn.secondary:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.15);
  }

  .btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
    transform: none;
  }

  .btn-icon {
    width: 18px;
    height: 18px;
  }

  .login-card {
    width: 100%;
    margin-bottom: 24px;
  }

  .login-hint {
    font-size: 11px;
    color: rgba(255, 255, 255, 0.4);
    text-align: center;
    margin-top: 8px;
  }

  .link-btn {
    background: none;
    border: none;
    color: rgba(255, 255, 255, 0.5);
    font-size: 12px;
    cursor: pointer;
    margin-top: 12px;
    text-decoration: underline;
    transition: color 0.2s;
  }

  .link-btn:hover {
    color: rgba(255, 255, 255, 0.8);
  }

  .divider {
    display: flex;
    align-items: center;
    margin: 0 0 24px 0;
    color: rgba(255, 255, 255, 0.3);
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    width: 100%;
  }

  .divider::before,
  .divider::after {
    content: '';
    flex: 1;
    height: 1px;
    background: rgba(255, 255, 255, 0.1);
  }

  .divider span {
    padding: 0 12px;
  }

  .manual-section {
    width: 100%;
    margin-bottom: 24px;
  }

  .manual-section summary {
    cursor: pointer;
    color: rgba(255, 255, 255, 0.6);
    font-size: 13px;
    padding: 8px;
    text-align: center;
    list-style: none;
    transition: color 0.2s;
  }

  .manual-section summary:hover {
    color: white;
  }

  .manual-section summary::-webkit-details-marker {
    display: none;
  }

  .manual-content {
    padding-top: 16px;
    animation: fadeIn 0.3s ease;
  }

  .input {
    width: 100%;
    padding: 12px;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 10px;
    font-size: 13px;
    color: white;
    box-sizing: border-box;
    transition: all 0.2s;
  }

  .input:focus {
    outline: none;
    border-color: #6366f1;
    background: rgba(255, 255, 255, 0.08);
    box-shadow: 0 0 0 2px rgba(99, 102, 241, 0.2);
  }

  .help-text {
    font-size: 11px;
    color: rgba(255, 255, 255, 0.4);
    margin: 8px 0 16px 0;
    text-align: center;
  }

  .back-btn {
    background: none;
    border: none;
    color: rgba(255, 255, 255, 0.5);
    font-size: 13px;
    cursor: pointer;
    padding: 8px;
    transition: color 0.2s;
  }

  .back-btn:hover {
    color: white;
  }

  .success-icon-container {
    position: relative;
    width: 80px;
    height: 80px;
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 24px;
    margin-top: 40px;
  }

  .success-icon {
    width: 60px;
    height: 60px;
    background: #10b981;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    color: white;
    z-index: 1;
    box-shadow: 0 4px 15px rgba(16, 185, 129, 0.4);
  }

  .success-icon svg {
    width: 32px;
    height: 32px;
  }

  .success-glow {
    position: absolute;
    inset: 0;
    background: radial-gradient(circle, rgba(16, 185, 129, 0.4) 0%, transparent 70%);
    filter: blur(10px);
  }

  .org-card {
    background: rgba(16, 185, 129, 0.1);
    border: 1px solid rgba(16, 185, 129, 0.2);
    border-radius: 12px;
    padding: 16px;
    text-align: center;
    margin-bottom: 32px;
    width: 100%;
    box-sizing: border-box;
  }

  .org-card .label {
    display: block;
    font-size: 11px;
    color: rgba(255, 255, 255, 0.6);
    margin-bottom: 4px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .org-card .value {
    font-size: 16px;
    font-weight: 600;
    color: #34d399;
  }

  .footer {
    padding: 20px;
    display: flex;
    justify-content: center;
    z-index: 1;
  }

  .step-dots {
    display: flex;
    gap: 8px;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.1);
    transition: all 0.3s;
  }

  .dot.active {
    background: #6366f1;
    box-shadow: 0 0 8px rgba(99, 102, 241, 0.5);
  }

  .error-msg {
    color: #ef4444;
    font-size: 13px;
    margin-bottom: 16px;
    text-align: center;
    background: rgba(239, 68, 68, 0.1);
    padding: 8px;
    border-radius: 8px;
    width: 100%;
    box-sizing: border-box;
  }

  .spinner-sm {
    width: 16px;
    height: 16px;
    border: 2px solid rgba(255, 255, 255, 0.3);
    border-top-color: white;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }
</style>
