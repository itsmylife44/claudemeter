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
  <div class="progress-container">
    <div class="progress-bar" style="width: {(currentStep / 3) * 100}%"></div>
  </div>

  <div class="content">
    {#if currentStep === 1}
      <div class="step">
        <div class="icon">📊</div>
        <h1>Welcome to ClaudeMeter</h1>
        <p class="description">
          Monitor your Claude AI usage quotas directly from your menu bar.
        </p>
        <ul class="features">
          <li>
            <span class="feature-icon">📈</span>
            <span>Track 5-hour and 7-day limits</span>
          </li>
          <li>
            <span class="feature-icon">🎨</span>
            <span>Color-coded indicators</span>
          </li>
          <li>
            <span class="feature-icon">🔔</span>
            <span>Smart auto-refresh</span>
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
      <div class="step">
        <h1>Connect Account</h1>
        <p class="description">Enter your session key to access usage data.</p>

        <div class="instructions-card">
          <h3 class="instructions-title">How to get your Session Key</h3>
          <ol class="instructions-list">
            <li>Open <a href="https://claude.ai" target="_blank">claude.ai</a> and sign in</li>
            <li>Press <kbd>F12</kbd> or <kbd>Cmd+Option+I</kbd></li>
            <li>Go to <strong>Application</strong> → <strong>Cookies</strong></li>
            <li>Find <code>sessionKey</code> and copy it</li>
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
            {showKey ? '🙈' : '👁️'}
          </button>
        </div>

        {#if error}
          <div class="error-msg">{error}</div>
        {/if}

        <button 
          class="btn primary" 
          onclick={validateAndSave}
          disabled={validating || !sessionKey.trim()}
        >
          {#if validating}
            <div class="spinner"></div>
            Validating...
          {:else}
            Connect Account
          {/if}
        </button>

        <button class="back-btn" onclick={() => currentStep = 1}>Back</button>
      </div>
    {:else if currentStep === 3}
      <div class="step">
        <div class="success-icon">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3">
            <path stroke-linecap="round" stroke-linejoin="round" d="M5 13l4 4L19 7" />
          </svg>
        </div>
        
        <h1>You're All Set!</h1>
        <p class="description">Your account has been connected successfully.</p>

        {#if organizationName}
          <div class="org-card">
            <span class="label">Connected as</span>
            <span class="value">{organizationName}</span>
          </div>
        {/if}

        <button class="btn primary" onclick={finish}>Start Using App</button>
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
    background: #1e1e2e;
    display: flex;
    flex-direction: column;
    color: white;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    border-radius: 12px;
    overflow: hidden;
  }

  .progress-container {
    height: 3px;
    background: #3f3f5a;
    width: 100%;
  }

  .progress-bar {
    height: 100%;
    background: linear-gradient(90deg, #6366f1, #a855f7);
    transition: width 0.4s ease;
  }

  .content {
    padding: 20px;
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
    animation: fadeIn 0.3s ease;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(10px); }
    to { opacity: 1; transform: translateY(0); }
  }

  .icon {
    font-size: 40px;
    margin-bottom: 16px;
  }

  h1 {
    font-size: 18px;
    font-weight: 600;
    margin: 0 0 8px 0;
    text-align: center;
    color: white;
  }

  .description {
    font-size: 11px;
    color: #a1a1aa;
    text-align: center;
    margin: 0 0 20px 0;
    line-height: 1.4;
  }

  .features {
    list-style: none;
    padding: 0;
    margin: 0 0 20px 0;
    width: 100%;
  }

  .features li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    margin-bottom: 6px;
    background: #2a2a3e;
    border-radius: 8px;
    font-size: 12px;
    color: #e4e4e7;
  }

  .feature-icon {
    font-size: 14px;
  }

  .btn {
    padding: 12px 20px;
    border-radius: 10px;
    font-size: 13px;
    font-weight: 500;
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
  }

  .btn.primary:hover:not(:disabled) {
    filter: brightness(1.1);
  }

  .btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .btn-icon {
    width: 16px;
    height: 16px;
  }

  .instructions-card {
    background: rgba(99, 102, 241, 0.1);
    border: 1px solid rgba(99, 102, 241, 0.2);
    border-radius: 8px;
    padding: 12px;
    margin-bottom: 16px;
    width: 100%;
    box-sizing: border-box;
  }

  .instructions-title {
    font-size: 11px;
    font-weight: 500;
    color: white;
    margin: 0 0 8px 0;
  }

  .instructions-list {
    margin: 0;
    padding-left: 16px;
    font-size: 10px;
    color: #a1a1aa;
    line-height: 1.7;
  }

  .instructions-list li {
    margin-bottom: 2px;
  }

  .instructions-list a {
    color: #818cf8;
    text-decoration: none;
  }

  .instructions-list kbd {
    background: #2a2a3e;
    border: 1px solid #3f3f5a;
    border-radius: 3px;
    padding: 1px 4px;
    font-family: 'SF Mono', 'Menlo', monospace;
    font-size: 9px;
  }

  .instructions-list code {
    background: #2a2a3e;
    border-radius: 3px;
    padding: 1px 4px;
    font-family: 'SF Mono', 'Menlo', monospace;
    font-size: 9px;
    color: #a78bfa;
  }

  .instructions-list strong {
    color: #e4e4e7;
  }

  .input-group {
    display: flex;
    gap: 8px;
    width: 100%;
    margin-bottom: 12px;
  }

  .input {
    flex: 1;
    padding: 10px 12px;
    background: #2a2a3e;
    border: 1px solid #3f3f5a;
    border-radius: 8px;
    font-size: 11px;
    color: white;
    box-sizing: border-box;
  }

  .input::placeholder {
    color: #64748b;
  }

  .input:focus {
    outline: none;
    border-color: #6366f1;
  }

  .toggle-btn {
    background: #2a2a3e;
    border: 1px solid #3f3f5a;
    border-radius: 8px;
    padding: 0 12px;
    cursor: pointer;
    font-size: 14px;
  }

  .toggle-btn:hover {
    background: #3f3f5a;
  }

  .back-btn {
    background: none;
    border: none;
    color: #a1a1aa;
    font-size: 12px;
    cursor: pointer;
    padding: 8px;
    margin-top: 8px;
  }

  .back-btn:hover {
    color: white;
  }

  .success-icon {
    width: 50px;
    height: 50px;
    background: #10b981;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    color: white;
    margin-bottom: 16px;
  }

  .success-icon svg {
    width: 28px;
    height: 28px;
  }

  .org-card {
    background: rgba(16, 185, 129, 0.1);
    border: 1px solid rgba(16, 185, 129, 0.2);
    border-radius: 8px;
    padding: 12px;
    text-align: center;
    margin-bottom: 20px;
    width: 100%;
    box-sizing: border-box;
  }

  .org-card .label {
    display: block;
    font-size: 10px;
    color: #a1a1aa;
    margin-bottom: 4px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .org-card .value {
    font-size: 14px;
    font-weight: 600;
    color: #34d399;
  }

  .footer {
    padding: 16px;
    display: flex;
    justify-content: center;
  }

  .step-dots {
    display: flex;
    gap: 8px;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #3f3f5a;
    transition: all 0.3s;
  }

  .dot.active {
    background: #6366f1;
  }

  .error-msg {
    color: #ef4444;
    font-size: 11px;
    margin-bottom: 12px;
    text-align: center;
    background: rgba(239, 68, 68, 0.1);
    padding: 8px;
    border-radius: 6px;
    width: 100%;
    box-sizing: border-box;
  }

  .spinner {
    width: 14px;
    height: 14px;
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
