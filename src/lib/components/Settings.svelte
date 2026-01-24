<script lang="ts">
  import type { AppSettings, SettingsTab } from '$lib/types';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';

  interface Props {
    onClose?: () => void;
  }

  let { onClose }: Props = $props();

  let activeTab = $state<SettingsTab>('general');
  let settings = $state<AppSettings>({
    start_on_login: false,
    refresh_interval_seconds: 300,
    show_notifications: true,
  });
  let sessionKey = $state('');
  let showKey = $state(false);
  let appVersion = $state('0.0.0');
  let saving = $state(false);
  let message = $state<{ type: 'success' | 'error'; text: string } | null>(null);

  const refreshIntervalOptions = [
    { value: 60, label: '1 minute' },
    { value: 300, label: '5 minutes' },
    { value: 600, label: '10 minutes' },
    { value: 900, label: '15 minutes' },
    { value: 1800, label: '30 minutes' },
  ];

  onMount(async () => {
    try {
      settings = await invoke('get_settings');
      appVersion = await invoke('get_app_version');
      const storedKey = await invoke<string | null>('get_stored_session_key');
      if (storedKey) {
        sessionKey = storedKey;
      }
    } catch (e) {
      console.error('Failed to load settings:', e);
    }
  });

  async function saveSettings() {
    saving = true;
    message = null;
    try {
      await invoke('save_settings', { settings });
      message = { type: 'success', text: 'Settings saved' };
      setTimeout(() => message = null, 2000);
    } catch (e) {
      message = { type: 'error', text: `Failed to save: ${e}` };
    } finally {
      saving = false;
    }
  }

  async function saveSessionKey() {
    if (!sessionKey.trim()) return;
    saving = true;
    message = null;
    try {
      await invoke('save_session_key', { key: sessionKey });
      message = { type: 'success', text: 'Session key saved' };
      setTimeout(() => message = null, 2000);
    } catch (e) {
      message = { type: 'error', text: `Failed to save: ${e}` };
    } finally {
      saving = false;
    }
  }

  async function clearSessionKey() {
    saving = true;
    message = null;
    try {
      await invoke('clear_session_key');
      sessionKey = '';
      message = { type: 'success', text: 'Session key cleared' };
      setTimeout(() => message = null, 2000);
    } catch (e) {
      message = { type: 'error', text: `Failed to clear: ${e}` };
    } finally {
      saving = false;
    }
  }

  function maskKey(key: string): string {
    if (key.length <= 12) return '•'.repeat(key.length);
    return key.slice(0, 8) + '•'.repeat(Math.min(key.length - 12, 20)) + key.slice(-4);
  }
</script>

<div class="settings">
  <header class="header">
    <h1 class="title">Settings</h1>
    {#if onClose}
      <button class="close-btn" onclick={onClose}>×</button>
    {/if}
  </header>

  <nav class="tabs">
    <button 
      class="tab" 
      class:active={activeTab === 'general'}
      onclick={() => activeTab = 'general'}
    >
      General
    </button>
    <button 
      class="tab" 
      class:active={activeTab === 'authentication'}
      onclick={() => activeTab = 'authentication'}
    >
      Authentication
    </button>
    <button 
      class="tab" 
      class:active={activeTab === 'about'}
      onclick={() => activeTab = 'about'}
    >
      About
    </button>
  </nav>

  <div class="content">
    {#if activeTab === 'general'}
      <div class="tab-content">
        <div class="setting-row">
          <label class="setting-label">
            <input 
              type="checkbox" 
              bind:checked={settings.start_on_login}
              onchange={saveSettings}
            />
            <span>Start on login</span>
          </label>
          <p class="setting-description">Automatically launch when you log in</p>
        </div>

        <div class="setting-row">
          <label class="setting-label">Refresh interval</label>
          <select 
            class="select"
            bind:value={settings.refresh_interval_seconds}
            onchange={saveSettings}
          >
            {#each refreshIntervalOptions as option}
              <option value={option.value}>{option.label}</option>
            {/each}
          </select>
          <p class="setting-description">How often to check usage (adjusts automatically based on usage level)</p>
        </div>

        <div class="setting-row">
          <label class="setting-label">
            <input 
              type="checkbox" 
              bind:checked={settings.show_notifications}
              onchange={saveSettings}
            />
            <span>Show notifications</span>
          </label>
          <p class="setting-description">Get notified when approaching usage limits</p>
        </div>
      </div>
    {:else if activeTab === 'authentication'}
      <div class="tab-content">
        <div class="setting-row">
          <label class="setting-label">Session Key</label>
          <div class="key-input-group">
            <input 
              type={showKey ? 'text' : 'password'}
              class="input"
              placeholder="sk-ant-sid01-..."
              bind:value={sessionKey}
            />
            <button class="icon-btn" onclick={() => showKey = !showKey} title={showKey ? 'Hide' : 'Show'}>
              {showKey ? '🙈' : '👁️'}
            </button>
          </div>
          <p class="setting-description">
            Your Claude session key from browser cookies. 
            <a href="https://github.com/f-is-h/Usage4Claude#getting-your-session-key" target="_blank">How to find it</a>
          </p>
        </div>

        <div class="button-row">
          <button class="btn primary" onclick={saveSessionKey} disabled={saving || !sessionKey.trim()}>
            {saving ? 'Saving...' : 'Save Key'}
          </button>
          <button class="btn secondary" onclick={clearSessionKey} disabled={saving || !sessionKey}>
            Clear Key
          </button>
        </div>

        {#if sessionKey}
          <div class="key-preview">
            <span class="label">Stored key:</span>
            <code class="masked-key">{maskKey(sessionKey)}</code>
          </div>
        {/if}
      </div>
    {:else if activeTab === 'about'}
      <div class="tab-content">
        <div class="about-header">
          <h2 class="app-name">Usage4Claude</h2>
          <span class="version">v{appVersion}</span>
        </div>

        <p class="about-description">
          Monitor your Claude AI usage quotas from your menu bar.
        </p>

        <div class="links">
          <a href="https://github.com/f-is-h/Usage4Claude" target="_blank" class="link">
            <svg class="link-icon" viewBox="0 0 24 24" fill="currentColor">
              <path d="M12 0c-6.626 0-12 5.373-12 12 0 5.302 3.438 9.8 8.207 11.387.599.111.793-.261.793-.577v-2.234c-3.338.726-4.033-1.416-4.033-1.416-.546-1.387-1.333-1.756-1.333-1.756-1.089-.745.083-.729.083-.729 1.205.084 1.839 1.237 1.839 1.237 1.07 1.834 2.807 1.304 3.492.997.107-.775.418-1.305.762-1.604-2.665-.305-5.467-1.334-5.467-5.931 0-1.311.469-2.381 1.236-3.221-.124-.303-.535-1.524.117-3.176 0 0 1.008-.322 3.301 1.23.957-.266 1.983-.399 3.003-.404 1.02.005 2.047.138 3.006.404 2.291-1.552 3.297-1.23 3.297-1.23.653 1.653.242 2.874.118 3.176.77.84 1.235 1.911 1.235 3.221 0 4.609-2.807 5.624-5.479 5.921.43.372.823 1.102.823 2.222v3.293c0 .319.192.694.801.576 4.765-1.589 8.199-6.086 8.199-11.386 0-6.627-5.373-12-12-12z"/>
            </svg>
            GitHub Repository
          </a>
          <a href="https://github.com/f-is-h/Usage4Claude/issues" target="_blank" class="link">
            Report an Issue
          </a>
        </div>

        <div class="credits">
          <p>Made with ❤️ for the Claude community</p>
          <p class="disclaimer">
            ⚠️ This app uses an unofficial API and may break if Anthropic changes their internal endpoints.
          </p>
        </div>
      </div>
    {/if}
  </div>

  {#if message}
    <div class="message" class:success={message.type === 'success'} class:error={message.type === 'error'}>
      {message.text}
    </div>
  {/if}
</div>

<style>
  .settings {
    width: 400px;
    background: #ffffff;
    border-radius: 12px;
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
    overflow: hidden;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 16px 20px;
    border-bottom: 1px solid #e5e7eb;
  }

  .title {
    font-size: 18px;
    font-weight: 600;
    margin: 0;
    color: #1f2937;
  }

  .close-btn {
    background: none;
    border: none;
    font-size: 24px;
    color: #6b7280;
    cursor: pointer;
    padding: 0;
    line-height: 1;
  }

  .close-btn:hover {
    color: #1f2937;
  }

  .tabs {
    display: flex;
    border-bottom: 1px solid #e5e7eb;
    padding: 0 20px;
  }

  .tab {
    background: none;
    border: none;
    padding: 12px 16px;
    font-size: 14px;
    color: #6b7280;
    cursor: pointer;
    border-bottom: 2px solid transparent;
    margin-bottom: -1px;
    transition: color 0.2s, border-color 0.2s;
  }

  .tab:hover {
    color: #1f2937;
  }

  .tab.active {
    color: #3b82f6;
    border-bottom-color: #3b82f6;
  }

  .content {
    padding: 20px;
    min-height: 300px;
  }

  .tab-content {
    animation: fadeIn 0.2s ease;
  }

  @keyframes fadeIn {
    from { opacity: 0; }
    to { opacity: 1; }
  }

  .setting-row {
    margin-bottom: 20px;
  }

  .setting-label {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    font-weight: 500;
    color: #1f2937;
    margin-bottom: 4px;
  }

  .setting-label input[type="checkbox"] {
    width: 16px;
    height: 16px;
    cursor: pointer;
  }

  .setting-description {
    font-size: 12px;
    color: #6b7280;
    margin: 4px 0 0 0;
  }

  .setting-description a {
    color: #3b82f6;
  }

  .select {
    width: 100%;
    padding: 8px 12px;
    border: 1px solid #d1d5db;
    border-radius: 6px;
    font-size: 14px;
    color: #1f2937;
    background: #ffffff;
    cursor: pointer;
    margin-top: 4px;
  }

  .input {
    flex: 1;
    padding: 8px 12px;
    border: 1px solid #d1d5db;
    border-radius: 6px;
    font-size: 14px;
    color: #1f2937;
  }

  .key-input-group {
    display: flex;
    gap: 8px;
    margin-top: 4px;
  }

  .icon-btn {
    background: #f3f4f6;
    border: 1px solid #d1d5db;
    border-radius: 6px;
    padding: 8px 12px;
    cursor: pointer;
    font-size: 14px;
  }

  .icon-btn:hover {
    background: #e5e7eb;
  }

  .button-row {
    display: flex;
    gap: 12px;
    margin-top: 16px;
  }

  .btn {
    padding: 10px 20px;
    border-radius: 6px;
    font-size: 14px;
    font-weight: 500;
    cursor: pointer;
    transition: background-color 0.2s;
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

  .key-preview {
    margin-top: 16px;
    padding: 12px;
    background: #f3f4f6;
    border-radius: 6px;
  }

  .key-preview .label {
    font-size: 12px;
    color: #6b7280;
    display: block;
    margin-bottom: 4px;
  }

  .masked-key {
    font-family: monospace;
    font-size: 13px;
    color: #1f2937;
    word-break: break-all;
  }

  .about-header {
    text-align: center;
    margin-bottom: 16px;
  }

  .app-name {
    font-size: 24px;
    font-weight: 600;
    margin: 0 0 4px 0;
    color: #1f2937;
  }

  .version {
    font-size: 14px;
    color: #6b7280;
  }

  .about-description {
    text-align: center;
    color: #4b5563;
    margin-bottom: 20px;
  }

  .links {
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin-bottom: 20px;
  }

  .link {
    display: flex;
    align-items: center;
    gap: 8px;
    color: #3b82f6;
    text-decoration: none;
    font-size: 14px;
  }

  .link:hover {
    text-decoration: underline;
  }

  .link-icon {
    width: 20px;
    height: 20px;
  }

  .credits {
    text-align: center;
    padding-top: 16px;
    border-top: 1px solid #e5e7eb;
  }

  .credits p {
    margin: 0 0 8px 0;
    font-size: 14px;
    color: #6b7280;
  }

  .disclaimer {
    font-size: 12px !important;
    color: #9ca3af !important;
    line-height: 1.4;
  }

  .message {
    padding: 12px 20px;
    font-size: 14px;
    text-align: center;
  }

  .message.success {
    background: #d1fae5;
    color: #065f46;
  }

  .message.error {
    background: #fee2e2;
    color: #991b1b;
  }

  @media (prefers-color-scheme: dark) {
    .settings {
      background: #1f2937;
    }

    .header {
      border-bottom-color: #374151;
    }

    .title, .setting-label, .app-name {
      color: #f3f4f6;
    }

    .close-btn {
      color: #9ca3af;
    }

    .close-btn:hover {
      color: #f3f4f6;
    }

    .tabs {
      border-bottom-color: #374151;
    }

    .tab {
      color: #9ca3af;
    }

    .tab:hover {
      color: #f3f4f6;
    }

    .select, .input {
      background: #374151;
      border-color: #4b5563;
      color: #f3f4f6;
    }

    .icon-btn {
      background: #374151;
      border-color: #4b5563;
      color: #f3f4f6;
    }

    .icon-btn:hover {
      background: #4b5563;
    }

    .btn.secondary {
      background: #374151;
      border-color: #4b5563;
      color: #f3f4f6;
    }

    .btn.secondary:hover:not(:disabled) {
      background: #4b5563;
    }

    .key-preview {
      background: #374151;
    }

    .masked-key {
      color: #f3f4f6;
    }

    .credits {
      border-top-color: #374151;
    }
  }
</style>
