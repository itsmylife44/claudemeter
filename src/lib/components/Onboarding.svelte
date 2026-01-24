<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';

  interface Props {
    onComplete?: () => void;
  }

  let { onComplete }: Props = $props();

  type Step = 1 | 2 | 3;

  let currentStep = $state<Step>(1);
  let sessionKey = $state('');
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
      await invoke('save_session_key', { key: sessionKey });
      organizationName = 'Your Account';
      currentStep = 3;
    } catch (e) {
      error = `Failed to save: ${e}`;
    } finally {
      validating = false;
    }
  }

  function finish() {
    onComplete?.();
  }
</script>

<div class="onboarding">
  <div class="progress">
    <div class="progress-bar" style="width: {(currentStep / 3) * 100}%"></div>
  </div>

  <div class="content">
    {#if currentStep === 1}
      <div class="step step-1">
        <div class="icon">📊</div>
        <h1>Welcome to Usage4Claude</h1>
        <p class="description">
          Monitor your Claude AI usage quotas directly from your menu bar. 
          Stay informed about your limits across all tiers.
        </p>
        <ul class="features">
          <li>📈 Track 5-hour and 7-day usage limits</li>
          <li>🎨 Color-coded indicators for quick status checks</li>
          <li>🔔 Smart refresh based on usage levels</li>
          <li>🔒 Secure credential storage</li>
        </ul>
        <button class="btn primary" onclick={() => currentStep = 2}>
          Get Started
        </button>
      </div>
    {:else if currentStep === 2}
      <div class="step step-2">
        <h1>Connect Your Account</h1>
        <p class="description">
          To access your usage data, you'll need your Claude session key from your browser.
        </p>

        <div class="instructions">
          <h3>How to find your session key:</h3>
          <ol>
            <li>Open <a href="https://claude.ai" target="_blank">claude.ai</a> and sign in</li>
            <li>Open Developer Tools (F12 or Cmd+Option+I)</li>
            <li>Go to Application → Cookies → claude.ai</li>
            <li>Find the <code>sessionKey</code> cookie and copy its value</li>
          </ol>
        </div>

        <div class="input-section">
          <label for="session-key">Session Key</label>
          <input
            id="session-key"
            type="password"
            class="input"
            placeholder="sk-ant-sid01-..."
            bind:value={sessionKey}
          />
          {#if error}
            <p class="error">{error}</p>
          {/if}
        </div>

        <div class="button-row">
          <button class="btn secondary" onclick={() => currentStep = 1}>
            Back
          </button>
          <button 
            class="btn primary" 
            onclick={validateAndSave}
            disabled={validating || !sessionKey.trim()}
          >
            {validating ? 'Validating...' : 'Continue'}
          </button>
        </div>

        <p class="note">
          ⚠️ Your session key is stored securely in your system's credential manager 
          (Keychain on macOS, Credential Manager on Windows).
        </p>
      </div>
    {:else if currentStep === 3}
      <div class="step step-3">
        <div class="icon success">✓</div>
        <h1>You're All Set!</h1>
        <p class="description">
          Your account has been connected successfully.
        </p>

        {#if organizationName}
          <div class="org-info">
            <span class="label">Connected as:</span>
            <span class="value">{organizationName}</span>
          </div>
        {/if}

        <p class="next-steps">
          Click the menu bar icon to view your current usage. 
          The app will automatically refresh based on your usage level.
        </p>

        <button class="btn primary" onclick={finish}>
          Start Using Usage4Claude
        </button>
      </div>
    {/if}
  </div>

  <footer class="footer">
    <span class="step-indicator">Step {currentStep} of 3</span>
  </footer>
</div>

<style>
  .onboarding {
    width: 480px;
    background: #ffffff;
    border-radius: 16px;
    box-shadow: 0 4px 24px rgba(0, 0, 0, 0.15);
    overflow: hidden;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  }

  .progress {
    height: 4px;
    background: #e5e7eb;
  }

  .progress-bar {
    height: 100%;
    background: #3b82f6;
    transition: width 0.3s ease;
  }

  .content {
    padding: 40px;
    min-height: 400px;
    display: flex;
    flex-direction: column;
  }

  .step {
    animation: fadeIn 0.3s ease;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(10px); }
    to { opacity: 1; transform: translateY(0); }
  }

  .icon {
    font-size: 64px;
    text-align: center;
    margin-bottom: 16px;
  }

  .icon.success {
    width: 80px;
    height: 80px;
    background: #22c55e;
    border-radius: 50%;
    color: white;
    display: flex;
    align-items: center;
    justify-content: center;
    margin: 0 auto 24px;
    font-size: 40px;
  }

  h1 {
    font-size: 28px;
    font-weight: 600;
    color: #1f2937;
    margin: 0 0 12px 0;
    text-align: center;
  }

  .description {
    font-size: 16px;
    color: #4b5563;
    text-align: center;
    margin: 0 0 24px 0;
    line-height: 1.5;
  }

  .features {
    list-style: none;
    padding: 0;
    margin: 0 0 32px 0;
  }

  .features li {
    padding: 12px 0;
    font-size: 15px;
    color: #374151;
    border-bottom: 1px solid #f3f4f6;
  }

  .features li:last-child {
    border-bottom: none;
  }

  .instructions {
    background: #f9fafb;
    border-radius: 8px;
    padding: 16px;
    margin-bottom: 24px;
  }

  .instructions h3 {
    font-size: 14px;
    font-weight: 600;
    margin: 0 0 12px 0;
    color: #374151;
  }

  .instructions ol {
    margin: 0;
    padding-left: 20px;
  }

  .instructions li {
    font-size: 14px;
    color: #4b5563;
    margin-bottom: 8px;
    line-height: 1.5;
  }

  .instructions code {
    background: #e5e7eb;
    padding: 2px 6px;
    border-radius: 4px;
    font-size: 13px;
  }

  .instructions a {
    color: #3b82f6;
  }

  .input-section {
    margin-bottom: 24px;
  }

  .input-section label {
    display: block;
    font-size: 14px;
    font-weight: 500;
    color: #374151;
    margin-bottom: 8px;
  }

  .input {
    width: 100%;
    padding: 12px;
    border: 1px solid #d1d5db;
    border-radius: 8px;
    font-size: 14px;
    color: #1f2937;
    box-sizing: border-box;
  }

  .input:focus {
    outline: none;
    border-color: #3b82f6;
    box-shadow: 0 0 0 3px rgba(59, 130, 246, 0.1);
  }

  .error {
    color: #dc2626;
    font-size: 13px;
    margin: 8px 0 0 0;
  }

  .button-row {
    display: flex;
    gap: 12px;
    justify-content: space-between;
  }

  .btn {
    padding: 12px 24px;
    border-radius: 8px;
    font-size: 15px;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s;
    flex: 1;
  }

  .btn.primary {
    background: #3b82f6;
    color: white;
    border: none;
  }

  .btn.primary:hover:not(:disabled) {
    background: #2563eb;
  }

  .btn.secondary {
    background: #ffffff;
    color: #374151;
    border: 1px solid #d1d5db;
  }

  .btn.secondary:hover:not(:disabled) {
    background: #f3f4f6;
  }

  .btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .note {
    font-size: 12px;
    color: #6b7280;
    text-align: center;
    margin: 24px 0 0 0;
    line-height: 1.5;
  }

  .org-info {
    background: #f0fdf4;
    border: 1px solid #bbf7d0;
    border-radius: 8px;
    padding: 16px;
    text-align: center;
    margin-bottom: 24px;
  }

  .org-info .label {
    display: block;
    font-size: 12px;
    color: #6b7280;
    margin-bottom: 4px;
  }

  .org-info .value {
    font-size: 18px;
    font-weight: 600;
    color: #166534;
  }

  .next-steps {
    font-size: 14px;
    color: #4b5563;
    text-align: center;
    margin-bottom: 32px;
    line-height: 1.5;
  }

  .footer {
    padding: 16px;
    border-top: 1px solid #e5e7eb;
    text-align: center;
  }

  .step-indicator {
    font-size: 13px;
    color: #9ca3af;
  }

  @media (prefers-color-scheme: dark) {
    .onboarding {
      background: #1f2937;
    }

    .progress {
      background: #374151;
    }

    h1, .features li, .instructions h3 {
      color: #f3f4f6;
    }

    .description, .instructions li, .next-steps {
      color: #9ca3af;
    }

    .features li {
      border-bottom-color: #374151;
    }

    .instructions {
      background: #374151;
    }

    .instructions code {
      background: #4b5563;
      color: #f3f4f6;
    }

    .input {
      background: #374151;
      border-color: #4b5563;
      color: #f3f4f6;
    }

    .btn.secondary {
      background: #374151;
      border-color: #4b5563;
      color: #f3f4f6;
    }

    .btn.secondary:hover:not(:disabled) {
      background: #4b5563;
    }

    .org-info {
      background: #064e3b;
      border-color: #10b981;
    }

    .org-info .label {
      color: #9ca3af;
    }

    .org-info .value {
      color: #34d399;
    }

    .footer {
      border-top-color: #374151;
    }

    .input-section label {
      color: #d1d5db;
    }
  }
</style>
