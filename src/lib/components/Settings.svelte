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
    persistent_popover: false,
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
      const loadedSettings = await invoke<AppSettings>('get_settings');
      // Ensure numeric types are correct (select values may have been saved as strings)
      settings = {
        ...loadedSettings,
        refresh_interval_seconds: Number(loadedSettings.refresh_interval_seconds),
      };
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
      // Ensure numeric values are properly typed before saving
      const settingsToSave: AppSettings = {
        ...settings,
        refresh_interval_seconds: Number(settings.refresh_interval_seconds),
      };
      await invoke('save_settings', { settings: settingsToSave });
      message = { type: 'success', text: 'Settings saved' };
      setTimeout(() => { message = null; }, 2000);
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
      setTimeout(() => { message = null; }, 2000);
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
      setTimeout(() => { message = null; }, 2000);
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
  <div class="ambient-glow top"></div>
  <div class="ambient-glow bottom"></div>

  <header class="header">
    <h1 class="title">Settings</h1>
    {#if onClose}
      <button class="close-btn" onclick={onClose} title="Close">
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12" />
        </svg>
      </button>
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
      Account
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
        <div class="setting-group">
          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">Start on login</span>
              <p class="setting-description">Automatically launch when you log in</p>
            </div>
            <label class="switch">
              <input 
                type="checkbox" 
                bind:checked={settings.start_on_login}
                onchange={saveSettings}
              />
              <span class="slider"></span>
            </label>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">Show notifications</span>
              <p class="setting-description">Get notified when approaching limits</p>
            </div>
            <label class="switch">
              <input 
                type="checkbox" 
                bind:checked={settings.show_notifications}
                onchange={saveSettings}
              />
              <span class="slider"></span>
            </label>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">Keep popover open</span>
              <p class="setting-description">Don't hide when clicking elsewhere</p>
            </div>
            <label class="switch">
              <input 
                type="checkbox" 
                bind:checked={settings.persistent_popover}
                onchange={saveSettings}
              />
              <span class="slider"></span>
            </label>
          </div>

          <div class="setting-col">
            <label class="setting-label" for="refresh-interval">Refresh interval</label>
            <div class="select-wrapper">
              <select 
                id="refresh-interval"
                class="select"
                bind:value={settings.refresh_interval_seconds}
                onchange={(e) => {
                  settings.refresh_interval_seconds = Number((e.target as HTMLSelectElement).value);
                  saveSettings();
                }}
              >
                {#each refreshIntervalOptions as option}
                  <option value={option.value}>{option.label}</option>
                {/each}
              </select>
              <svg class="select-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M19 9l-7 7-7-7" />
              </svg>
            </div>
            <p class="setting-description">Adjusts automatically based on usage</p>
          </div>
        </div>
      </div>
    {:else if activeTab === 'authentication'}
      <div class="tab-content">
        <div class="instructions-card">
          <h3 class="instructions-title">How to get your Session Key</h3>
          <ol class="instructions-list">
            <li>Open <a href="https://claude.ai" target="_blank">claude.ai</a> and sign in</li>
            <li>Press <kbd>F12</kbd> or <kbd>Cmd+Option+I</kbd> to open DevTools</li>
            <li>Go to <strong>Application</strong> → <strong>Cookies</strong> → <strong>claude.ai</strong></li>
            <li>Find <code>sessionKey</code> and copy its value</li>
          </ol>
        </div>

        <div class="setting-col">
          <label class="setting-label" for="session-key">Session Key</label>
          <div class="key-input-group">
            <input 
              id="session-key"
              type={showKey ? 'text' : 'password'}
              class="input"
              placeholder="sk-ant-sid01-..."
              bind:value={sessionKey}
            />
            <button class="icon-btn" onclick={() => showKey = !showKey} title={showKey ? 'Hide' : 'Show'}>
              {showKey ? '🙈' : '👁️'}
            </button>
          </div>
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
            <span class="label">Stored key</span>
            <code class="masked-key">{maskKey(sessionKey)}</code>
          </div>
        {/if}
      </div>
    {:else if activeTab === 'about'}
      <div class="tab-content centered">
        <div class="about-header">
          <div class="logo-placeholder">U4C</div>
          <h2 class="app-name">ClaudeMeter</h2>
          <span class="version">v{appVersion}</span>
        </div>

        <p class="about-description">
          Monitor your Claude AI usage quotas directly from your menu bar.
        </p>

        <div class="links">
          <a href="https://github.com/itsmylife44/claudemeter" target="_blank" class="link-btn">
            <svg class="link-icon" viewBox="0 0 24 24" fill="currentColor">
              <path d="M12 0c-6.626 0-12 5.373-12 12 0 5.302 3.438 9.8 8.207 11.387.599.111.793-.261.793-.577v-2.234c-3.338.726-4.033-1.416-4.033-1.416-.546-1.387-1.333-1.756-1.333-1.756-1.089-.745.083-.729.083-.729 1.205.084 1.839 1.237 1.839 1.237 1.07 1.834 2.807 1.304 3.492.997.107-.775.418-1.305.762-1.604-2.665-.305-5.467-1.334-5.467-5.931 0-1.311.469-2.381 1.236-3.221-.124-.303-.535-1.524.117-3.176 0 0 1.008-.322 3.301 1.23.957-.266 1.983-.399 3.003-.404 1.02.005 2.047.138 3.006.404 2.291-1.552 3.297-1.23 3.297-1.23.653 1.653.242 2.874.118 3.176.77.84 1.235 1.911 1.235 3.221 0 4.609-2.807 5.624-5.479 5.921.43.372.823 1.102.823 2.222v3.293c0 .319.192.694.801.576 4.765-1.589 8.199-6.086 8.199-11.386 0-6.627-5.373-12-12-12z"/>
            </svg>
            GitHub Repository
          </a>
          <a href="https://github.com/itsmylife44/claudemeter/issues" target="_blank" class="link-btn secondary">
            Report an Issue
          </a>
        </div>

        <div class="credits">
          <p>Made with ❤️ for the community</p>
        </div>
      </div>
    {/if}
  </div>

  {#if message}
    <div class="toast" class:success={message.type === 'success'} class:error={message.type === 'error'}>
      {message.text}
    </div>
  {/if}
</div>

<style>
  .settings {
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
    border-radius: 12px;
    border: 1px solid rgba(255, 255, 255, 0.1);
    box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.5);
    animation: settingsSlideIn 0.2s ease-out;
  }

  @keyframes settingsSlideIn {
    from {
      opacity: 0;
      transform: translateY(-8px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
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

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 16px 20px;
    flex-shrink: 0;
    z-index: 1;
  }

  .title {
    font-size: 18px;
    font-weight: 600;
    margin: 0;
    color: white;
  }

  .close-btn {
    background: rgba(255, 255, 255, 0.1);
    border: none;
    color: rgba(255, 255, 255, 0.7);
    cursor: pointer;
    padding: 6px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: all 0.2s;
  }

  .close-btn:hover {
    background: rgba(255, 255, 255, 0.2);
    color: white;
  }

  .tabs {
    display: flex;
    padding: 0 20px;
    gap: 20px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
    flex-shrink: 0;
    z-index: 1;
  }

  .tab {
    background: none;
    border: none;
    padding: 12px 0;
    font-size: 13px;
    color: rgba(255, 255, 255, 0.5);
    cursor: pointer;
    position: relative;
    transition: color 0.2s;
    font-weight: 500;
  }

  .tab:hover {
    color: rgba(255, 255, 255, 0.8);
  }

  .tab.active {
    color: #6366f1;
  }

  .tab.active::after {
    content: '';
    position: absolute;
    bottom: -1px;
    left: 0;
    width: 100%;
    height: 2px;
    background: #6366f1;
    box-shadow: 0 0 10px rgba(99, 102, 241, 0.5);
  }

  .content {
    padding: 20px;
    flex: 1;
    overflow-y: auto;
    z-index: 1;
  }

  .tab-content {
    animation: fadeIn 0.3s ease;
  }

  .tab-content.centered {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(5px); }
    to { opacity: 1; transform: translateY(0); }
  }

  .setting-group {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .setting-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .setting-col {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .setting-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .setting-label {
    font-size: 14px;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.9);
  }

  .setting-description {
    font-size: 12px;
    color: rgba(255, 255, 255, 0.5);
    margin: 0;
  }

  .setting-description a {
    color: #6366f1;
    text-decoration: none;
  }

  .setting-description a:hover {
    text-decoration: underline;
  }

  /* Custom Switch */
  .switch {
    position: relative;
    display: inline-block;
    width: 44px;
    height: 24px;
  }

  .switch input {
    opacity: 0;
    width: 0;
    height: 0;
  }

  .slider {
    position: absolute;
    cursor: pointer;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background-color: rgba(255, 255, 255, 0.1);
    transition: .4s;
    border-radius: 24px;
    border: 1px solid rgba(255, 255, 255, 0.1);
  }

  .slider:before {
    position: absolute;
    content: "";
    height: 18px;
    width: 18px;
    left: 2px;
    bottom: 2px;
    background-color: white;
    transition: .4s;
    border-radius: 50%;
  }

  input:checked + .slider {
    background-color: #6366f1;
    border-color: #6366f1;
  }

  input:checked + .slider:before {
    transform: translateX(20px);
  }

  /* Custom Select */
  .select-wrapper {
    position: relative;
  }

  .select {
    width: 100%;
    padding: 10px 12px;
    padding-right: 32px;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 8px;
    font-size: 13px;
    color: white;
    appearance: none;
    cursor: pointer;
    transition: all 0.2s;
  }

  .select:hover {
    background: rgba(255, 255, 255, 0.08);
    border-color: rgba(255, 255, 255, 0.2);
  }

  .select:focus {
    outline: none;
    border-color: #6366f1;
    box-shadow: 0 0 0 2px rgba(99, 102, 241, 0.2);
  }

  .select-icon {
    position: absolute;
    right: 10px;
    top: 50%;
    transform: translateY(-50%);
    width: 16px;
    height: 16px;
    color: rgba(255, 255, 255, 0.5);
    pointer-events: none;
  }

  /* Inputs */
  .input {
    width: 100%;
    padding: 10px 12px;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 8px;
    font-size: 13px;
    color: white;
    transition: all 0.2s;
    box-sizing: border-box;
  }

  .input:focus {
    outline: none;
    border-color: #6366f1;
    box-shadow: 0 0 0 2px rgba(99, 102, 241, 0.2);
    background: rgba(255, 255, 255, 0.08);
  }

  .key-input-group {
    display: flex;
    gap: 8px;
  }

  .icon-btn {
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 8px;
    padding: 0 12px;
    cursor: pointer;
    font-size: 14px;
    transition: all 0.2s;
  }

  .icon-btn:hover {
    background: rgba(255, 255, 255, 0.1);
  }

  /* Buttons */
  .button-row {
    display: flex;
    gap: 12px;
    margin-top: 24px;
  }

  .btn {
    padding: 10px 16px;
    border-radius: 8px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .btn.primary {
    background: #6366f1;
    color: white;
    border: none;
    flex: 1;
  }

  .btn.primary:hover:not(:disabled) {
    background: #4f46e5;
    box-shadow: 0 0 15px rgba(99, 102, 241, 0.4);
  }

  .btn.secondary {
    background: rgba(255, 255, 255, 0.05);
    color: white;
    border: 1px solid rgba(255, 255, 255, 0.1);
  }

  .btn.secondary:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.1);
  }

  .btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .instructions-card {
    background: rgba(99, 102, 241, 0.1);
    border: 1px solid rgba(99, 102, 241, 0.2);
    border-radius: 10px;
    padding: 16px;
    margin-bottom: 20px;
  }

  .instructions-title {
    font-size: 13px;
    font-weight: 600;
    color: rgba(255, 255, 255, 0.9);
    margin: 0 0 12px 0;
  }

  .instructions-list {
    margin: 0;
    padding-left: 20px;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.7);
    line-height: 1.8;
  }

  .instructions-list li {
    margin-bottom: 4px;
  }

  .instructions-list a {
    color: #6366f1;
    text-decoration: none;
  }

  .instructions-list a:hover {
    text-decoration: underline;
  }

  .instructions-list kbd {
    background: rgba(255, 255, 255, 0.1);
    border: 1px solid rgba(255, 255, 255, 0.2);
    border-radius: 4px;
    padding: 2px 6px;
    font-family: 'SF Mono', 'Menlo', monospace;
    font-size: 11px;
  }

  .instructions-list code {
    background: rgba(255, 255, 255, 0.1);
    border-radius: 4px;
    padding: 2px 6px;
    font-family: 'SF Mono', 'Menlo', monospace;
    font-size: 11px;
    color: #a78bfa;
  }

  .instructions-list strong {
    color: rgba(255, 255, 255, 0.9);
  }

  .key-preview {
    margin-top: 24px;
    padding: 12px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.05);
  }

  .key-preview .label {
    font-size: 11px;
    color: rgba(255, 255, 255, 0.4);
    display: block;
    margin-bottom: 4px;
  }

  .masked-key {
    font-family: 'SF Mono', 'Menlo', monospace;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.8);
    word-break: break-all;
  }

  /* About Tab */
  .logo-placeholder {
    width: 64px;
    height: 64px;
    background: linear-gradient(135deg, #6366f1 0%, #a855f7 100%);
    border-radius: 16px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 20px;
    font-weight: 700;
    color: white;
    margin: 0 auto 16px;
    box-shadow: 0 0 20px rgba(99, 102, 241, 0.3);
  }

  .app-name {
    font-size: 20px;
    font-weight: 600;
    margin: 0 0 4px 0;
    color: white;
  }

  .version {
    font-size: 12px;
    color: rgba(255, 255, 255, 0.5);
    background: rgba(255, 255, 255, 0.1);
    padding: 2px 8px;
    border-radius: 12px;
  }

  .about-description {
    color: rgba(255, 255, 255, 0.6);
    font-size: 13px;
    line-height: 1.5;
    margin: 24px 0;
    max-width: 240px;
  }

  .links {
    display: flex;
    flex-direction: column;
    gap: 12px;
    width: 100%;
  }

  .link-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 10px;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 8px;
    color: white;
    text-decoration: none;
    font-size: 13px;
    font-weight: 500;
    transition: all 0.2s;
  }

  .link-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    transform: translateY(-1px);
  }

  .link-btn.secondary {
    background: transparent;
    border-color: transparent;
    color: rgba(255, 255, 255, 0.6);
  }

  .link-btn.secondary:hover {
    background: rgba(255, 255, 255, 0.05);
    color: white;
  }

  .link-icon {
    width: 18px;
    height: 18px;
  }

  .credits {
    margin-top: auto;
    padding-top: 24px;
    font-size: 11px;
    color: rgba(255, 255, 255, 0.3);
  }

  /* Toast */
  .toast {
    position: absolute;
    bottom: 20px;
    left: 50%;
    transform: translateX(-50%);
    padding: 10px 20px;
    border-radius: 20px;
    font-size: 13px;
    font-weight: 500;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.2);
    animation: slideUp 0.3s cubic-bezier(0.175, 0.885, 0.32, 1.275);
    z-index: 10;
  }

  @keyframes slideUp {
    from { transform: translate(-50%, 20px); opacity: 0; }
    to { transform: translate(-50%, 0); opacity: 1; }
  }

  .toast.success {
    background: #10b981;
    color: white;
  }

  .toast.error {
    background: #ef4444;
    color: white;
  }

  .spinner-sm {
    width: 16px;
    height: 16px;
    border: 2px solid rgba(255, 255, 255, 0.3);
    border-top-color: white;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }
</style>
