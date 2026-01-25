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
    compact_view: false,
  });
  let sessionKey = $state('');
  let showKey = $state(false);
  let appVersion = $state('0.0.0');
  let saving = $state(false);
  let message = $state<{ type: 'success' | 'error'; text: string } | null>(null);
  let ready = $state(false);

  const refreshIntervalOptions = [
    { value: 60, label: 'I MINUTE' },
    { value: 300, label: 'V MINUTES' },
    { value: 600, label: 'X MINUTES' },
    { value: 900, label: 'XV MINUTES' },
    { value: 1800, label: 'XXX MINUTES' },
  ];

  const tabLabels: Record<SettingsTab, string> = {
    general: 'GENERAL',
    authentication: 'ACCOUNT',
    about: 'ABOUT'
  };

  onMount(async () => {
    try {
      const loadedSettings = await invoke<AppSettings>('get_settings');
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
    requestAnimationFrame(() => {
      ready = true;
    });
  });

  async function saveSettings() {
    saving = true;
    message = null;
    try {
      const settingsToSave: AppSettings = {
        ...settings,
        refresh_interval_seconds: Number(settings.refresh_interval_seconds),
      };
      await invoke('save_settings', { settings: settingsToSave });
      message = { type: 'success', text: 'SETTINGS SAVED' };
      setTimeout(() => { message = null; }, 2000);
    } catch (e) {
      message = { type: 'error', text: `FAILED: ${e}` };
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
      message = { type: 'success', text: 'KEY SAVED' };
      setTimeout(() => { message = null; }, 2000);
    } catch (e) {
      message = { type: 'error', text: `FAILED: ${e}` };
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
      message = { type: 'success', text: 'KEY CLEARED' };
      setTimeout(() => { message = null; }, 2000);
    } catch (e) {
      message = { type: 'error', text: `FAILED: ${e}` };
    } finally {
      saving = false;
    }
  }

  function maskKey(key: string): string {
    if (key.length <= 12) return '•'.repeat(key.length);
    return key.slice(0, 8) + '•'.repeat(Math.min(key.length - 12, 20)) + key.slice(-4);
  }
</script>

<div class="settings" class:ready>
  <div class="corner-decor top-left"></div>
  <div class="corner-decor top-right"></div>
  <div class="corner-decor bottom-left"></div>
  <div class="corner-decor bottom-right"></div>

  <header class="header" data-tauri-drag-region>
    <div class="header-line"></div>
    <h1 class="title">SETTINGS</h1>
    <div class="header-line"></div>
    {#if onClose}
      <button class="close-btn" onclick={onClose} title="Close">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path stroke-linecap="square" stroke-linejoin="miter" d="M6 18L18 6M6 6l12 12" />
        </svg>
      </button>
    {/if}
  </header>

  <nav class="tabs">
    {#each (['general', 'authentication', 'about'] as const) as tab}
      <button 
        class="tab" 
        class:active={activeTab === tab}
        onclick={() => activeTab = tab}
      >
        {tabLabels[tab]}
      </button>
    {/each}
  </nav>

  <div class="content">
    {#if activeTab === 'general'}
      <div class="tab-content">
        <div class="setting-group">
          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">START ON LOGIN</span>
              <p class="setting-description">Automatically launch when you log in</p>
            </div>
            <label class="toggle">
              <input 
                type="checkbox" 
                bind:checked={settings.start_on_login}
                onchange={saveSettings}
              />
              <span class="toggle-track">
                <span class="toggle-thumb"></span>
              </span>
            </label>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">SHOW NOTIFICATIONS</span>
              <p class="setting-description">Get notified when approaching limits</p>
            </div>
            <label class="toggle">
              <input 
                type="checkbox" 
                bind:checked={settings.show_notifications}
                onchange={saveSettings}
              />
              <span class="toggle-track">
                <span class="toggle-thumb"></span>
              </span>
            </label>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">KEEP POPOVER OPEN</span>
              <p class="setting-description">Don't hide when clicking elsewhere</p>
            </div>
            <label class="toggle">
              <input 
                type="checkbox" 
                bind:checked={settings.persistent_popover}
                onchange={saveSettings}
              />
              <span class="toggle-track">
                <span class="toggle-thumb"></span>
              </span>
            </label>
          </div>

          <div class="setting-row">
            <div class="setting-info">
              <span class="setting-label">COMPACT VIEW</span>
              <p class="setting-description">Show minimal usage display</p>
            </div>
            <label class="toggle">
              <input 
                type="checkbox" 
                bind:checked={settings.compact_view}
                onchange={saveSettings}
              />
              <span class="toggle-track">
                <span class="toggle-thumb"></span>
              </span>
            </label>
          </div>

          <div class="setting-col">
            <label class="setting-label" for="refresh-interval">REFRESH INTERVAL</label>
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
              <span class="select-arrow">▼</span>
            </div>
            <p class="setting-description">Adjusts automatically based on usage</p>
          </div>
        </div>
      </div>
    {:else if activeTab === 'authentication'}
      <div class="tab-content">
        <div class="instructions-card">
          <div class="card-header">
            <span class="card-diamond">◇</span>
            <span>SESSION KEY INSTRUCTIONS</span>
          </div>
          <ol class="instructions-list">
            <li><span class="step-num">I.</span> Open <a href="https://claude.ai" target="_blank">claude.ai</a> and sign in</li>
            <li><span class="step-num">II.</span> Press <kbd>F12</kbd> or <kbd>⌘⌥I</kbd> to open DevTools</li>
            <li><span class="step-num">III.</span> Go to <strong>Application</strong> → <strong>Cookies</strong></li>
            <li><span class="step-num">IV.</span> Find <code>sessionKey</code> and copy its value</li>
          </ol>
        </div>

        <div class="setting-col">
          <label class="setting-label" for="session-key">SESSION KEY</label>
          <div class="key-input-group">
            <input 
              id="session-key"
              type={showKey ? 'text' : 'password'}
              class="input"
              placeholder="sk-ant-sid01-..."
              bind:value={sessionKey}
            />
            <button class="toggle-visibility" onclick={() => showKey = !showKey} title={showKey ? 'Hide' : 'Show'}>
              {showKey ? '◉' : '○'}
            </button>
          </div>
        </div>

        <div class="button-row">
          <button class="btn primary" onclick={saveSessionKey} disabled={saving || !sessionKey.trim()}>
            {saving ? 'SAVING...' : 'SAVE KEY'}
          </button>
          <button class="btn secondary" onclick={clearSessionKey} disabled={saving || !sessionKey}>
            CLEAR
          </button>
        </div>

        {#if sessionKey}
          <div class="key-preview">
            <span class="preview-label">STORED KEY</span>
            <code class="masked-key">{maskKey(sessionKey)}</code>
          </div>
        {/if}
      </div>
    {:else if activeTab === 'about'}
      <div class="tab-content centered">
        <div class="about-header">
          <div class="logo-diamond">
            <span>CM</span>
          </div>
          <h2 class="app-name">CLAUDEMETER</h2>
          <span class="version">VERSION {appVersion}</span>
        </div>

        <p class="about-description">
          Monitor your Claude AI usage quotas directly from your menu bar.
        </p>

        <div class="links">
          <a href="https://github.com/itsmylife44/claudemeter" target="_blank" class="link-btn">
            <span class="link-diamond">◇</span>
            GITHUB REPOSITORY
          </a>
          <a href="https://github.com/itsmylife44/claudemeter/issues" target="_blank" class="link-btn secondary">
            REPORT AN ISSUE
          </a>
        </div>

        <div class="credits">
          <div class="credits-line"></div>
          <p>CRAFTED WITH PRECISION</p>
          <div class="credits-line"></div>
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
    background: var(--color-bg, #0A0A0A);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    position: relative;
    color: var(--color-fg, #F2F0E4);
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    border: 1px solid rgba(212, 175, 55, 0.3);
    opacity: 0;
    transform: translateY(-20px) scale(0.96);
  }

  .settings.ready {
    opacity: 1;
    transform: translateY(0) scale(1);
    transition: opacity 0.35s cubic-bezier(0.16, 1, 0.3, 1), 
                transform 0.35s cubic-bezier(0.16, 1, 0.3, 1);
  }

  .corner-decor {
    position: absolute;
    width: 20px;
    height: 20px;
    pointer-events: none;
    z-index: 10;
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
    padding: 20px;
    flex-shrink: 0;
    gap: 16px;
    position: relative;
    cursor: grab;
  }

  .header:active {
    cursor: grabbing;
  }

  .header-line {
    flex: 1;
    height: 1px;
    background: linear-gradient(90deg, transparent, rgba(212, 175, 55, 0.5), transparent);
  }

  .title {
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 16px;
    font-weight: 400;
    margin: 0;
    color: var(--color-gold, #D4AF37);
    letter-spacing: 0.3em;
  }

  .close-btn {
    position: absolute;
    right: 16px;
    background: transparent;
    border: 1px solid rgba(212, 175, 55, 0.3);
    color: var(--color-gold, #D4AF37);
    cursor: pointer;
    padding: 6px;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: all 0.3s ease;
  }

  .close-btn:hover {
    background: rgba(212, 175, 55, 0.1);
    border-color: var(--color-gold, #D4AF37);
  }

  .tabs {
    display: flex;
    padding: 0 20px;
    gap: 0;
    border-bottom: 1px solid rgba(212, 175, 55, 0.2);
    flex-shrink: 0;
  }

  .tab {
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    padding: 12px 16px;
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 11px;
    color: var(--color-fg-muted, #888888);
    cursor: pointer;
    letter-spacing: 0.15em;
    transition: all 0.3s ease;
  }

  .tab:hover {
    color: var(--color-fg, #F2F0E4);
  }

  .tab.active {
    color: var(--color-gold, #D4AF37);
    border-bottom-color: var(--color-gold, #D4AF37);
  }

  .content {
    padding: 20px;
    flex: 1;
    overflow-y: auto;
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
    from { opacity: 0; transform: translateY(10px); }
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
    padding: 12px 0;
    border-bottom: 1px solid rgba(212, 175, 55, 0.1);
  }

  .setting-col {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 12px;
  }

  .setting-info {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .setting-label {
    font-size: 11px;
    font-weight: 500;
    color: var(--color-fg, #F2F0E4);
    letter-spacing: 0.1em;
  }

  .setting-description {
    font-size: 10px;
    color: var(--color-fg-muted, #888888);
    margin: 0;
    letter-spacing: 0.05em;
  }

  .toggle {
    position: relative;
    display: inline-block;
    cursor: pointer;
  }

  .toggle input {
    opacity: 0;
    width: 0;
    height: 0;
    position: absolute;
  }

  .toggle-track {
    display: block;
    width: 40px;
    height: 20px;
    background: rgba(212, 175, 55, 0.1);
    border: 1px solid rgba(212, 175, 55, 0.3);
    transition: all 0.3s ease;
    position: relative;
  }

  .toggle-thumb {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
    background: var(--color-fg-muted, #888888);
    transition: all 0.3s ease;
  }

  .toggle input:checked + .toggle-track {
    background: var(--color-gold, #D4AF37);
    border-color: var(--color-gold, #D4AF37);
  }

  .toggle input:checked + .toggle-track .toggle-thumb {
    transform: translateX(20px);
    background: var(--color-bg, #0A0A0A);
  }

  .select-wrapper {
    position: relative;
  }

  .select {
    width: 100%;
    padding: 12px;
    padding-right: 36px;
    background: transparent;
    border: none;
    border-bottom: 2px solid var(--color-gold, #D4AF37);
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 11px;
    color: var(--color-fg, #F2F0E4);
    letter-spacing: 0.1em;
    appearance: none;
    cursor: pointer;
    transition: all 0.3s ease;
  }

  .select:focus {
    outline: none;
    border-color: var(--color-gold-light, #F2E8C4);
    box-shadow: 0 4px 10px rgba(212, 175, 55, 0.2);
  }

  .select option {
    background: var(--color-bg-card, #141414);
    color: var(--color-fg, #F2F0E4);
  }

  .select-arrow {
    position: absolute;
    right: 12px;
    top: 50%;
    transform: translateY(-50%);
    font-size: 8px;
    color: var(--color-gold, #D4AF37);
    pointer-events: none;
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
    transition: all 0.3s ease;
  }

  .input::placeholder {
    color: var(--color-fg-muted, #888888);
  }

  .input:focus {
    outline: none;
    border-color: var(--color-gold-light, #F2E8C4);
    box-shadow: 0 4px 10px rgba(212, 175, 55, 0.2);
  }

  .key-input-group {
    display: flex;
    gap: 8px;
  }

  .toggle-visibility {
    background: transparent;
    border: 1px solid rgba(212, 175, 55, 0.3);
    padding: 0 14px;
    cursor: pointer;
    font-size: 14px;
    color: var(--color-gold, #D4AF37);
    transition: all 0.2s ease;
  }

  .toggle-visibility:hover {
    background: rgba(212, 175, 55, 0.1);
    border-color: var(--color-gold, #D4AF37);
  }

  .button-row {
    display: flex;
    gap: 12px;
    margin-top: 24px;
  }

  .btn {
    padding: 12px 20px;
    font-family: var(--font-body, 'Josefin Sans', sans-serif);
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0.15em;
    cursor: pointer;
    transition: all 0.3s ease;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .btn.primary {
    background: transparent;
    color: var(--color-gold, #D4AF37);
    border: 2px solid var(--color-gold, #D4AF37);
    flex: 1;
  }

  .btn.primary:hover:not(:disabled) {
    background: var(--color-gold, #D4AF37);
    color: var(--color-bg, #0A0A0A);
    box-shadow: 0 0 20px rgba(212, 175, 55, 0.4);
  }

  .btn.secondary {
    background: transparent;
    color: var(--color-fg-muted, #888888);
    border: 1px solid rgba(212, 175, 55, 0.2);
  }

  .btn.secondary:hover:not(:disabled) {
    color: var(--color-gold, #D4AF37);
    border-color: var(--color-gold, #D4AF37);
  }

  .btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .instructions-card {
    background: var(--color-bg-card, #141414);
    border: 1px solid rgba(212, 175, 55, 0.3);
    padding: 16px;
    margin-bottom: 20px;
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

  .card-diamond {
    font-size: 12px;
  }

  .instructions-list {
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 10px;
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
    font-size: 9px;
    color: var(--color-fg, #F2F0E4);
  }

  .instructions-list code {
    background: rgba(212, 175, 55, 0.1);
    padding: 1px 4px;
    font-family: monospace;
    font-size: 9px;
    color: var(--color-gold, #D4AF37);
  }

  .instructions-list strong {
    color: var(--color-fg, #F2F0E4);
  }

  .key-preview {
    margin-top: 20px;
    padding: 12px;
    background: var(--color-bg-card, #141414);
    border: 1px solid rgba(212, 175, 55, 0.2);
  }

  .preview-label {
    font-size: 9px;
    color: var(--color-fg-muted, #888888);
    display: block;
    margin-bottom: 4px;
    letter-spacing: 0.15em;
  }

  .masked-key {
    font-family: monospace;
    font-size: 11px;
    color: var(--color-fg, #F2F0E4);
    word-break: break-all;
  }

  .about-header {
    display: flex;
    flex-direction: column;
    align-items: center;
    margin-bottom: 20px;
  }

  .logo-diamond {
    width: 50px;
    height: 50px;
    background: var(--color-gold, #D4AF37);
    transform: rotate(45deg);
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 16px;
    box-shadow: 0 0 20px rgba(212, 175, 55, 0.4);
  }

  .logo-diamond span {
    transform: rotate(-45deg);
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 14px;
    color: var(--color-bg, #0A0A0A);
    letter-spacing: 0.1em;
  }

  .app-name {
    font-family: var(--font-display, 'Marcellus', serif);
    font-size: 18px;
    font-weight: 400;
    margin: 0 0 8px 0;
    color: var(--color-gold, #D4AF37);
    letter-spacing: 0.2em;
  }

  .version {
    font-size: 9px;
    color: var(--color-fg-muted, #888888);
    letter-spacing: 0.2em;
  }

  .about-description {
    color: var(--color-fg-muted, #888888);
    font-size: 11px;
    line-height: 1.6;
    margin: 0 0 24px 0;
    max-width: 220px;
    letter-spacing: 0.05em;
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
    gap: 10px;
    padding: 12px;
    background: transparent;
    border: 1px solid rgba(212, 175, 55, 0.3);
    color: var(--color-fg, #F2F0E4);
    text-decoration: none;
    font-size: 10px;
    letter-spacing: 0.15em;
    transition: all 0.3s ease;
  }

  .link-btn:hover {
    border-color: var(--color-gold, #D4AF37);
    color: var(--color-gold, #D4AF37);
    box-shadow: 0 0 15px rgba(212, 175, 55, 0.2);
  }

  .link-btn.secondary {
    border-color: rgba(212, 175, 55, 0.15);
    color: var(--color-fg-muted, #888888);
  }

  .link-btn.secondary:hover {
    border-color: rgba(212, 175, 55, 0.3);
    color: var(--color-fg, #F2F0E4);
  }

  .link-diamond {
    font-size: 10px;
    color: var(--color-gold, #D4AF37);
  }

  .credits {
    margin-top: auto;
    padding-top: 24px;
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .credits-line {
    width: 20px;
    height: 1px;
    background: rgba(212, 175, 55, 0.3);
  }

  .credits p {
    font-size: 8px;
    color: var(--color-fg-muted, #888888);
    letter-spacing: 0.2em;
    margin: 0;
  }

  .toast {
    position: absolute;
    bottom: 20px;
    left: 50%;
    transform: translateX(-50%);
    padding: 10px 24px;
    font-size: 10px;
    letter-spacing: 0.15em;
    animation: slideUp 0.3s ease;
    z-index: 10;
  }

  @keyframes slideUp {
    from { transform: translate(-50%, 20px); opacity: 0; }
    to { transform: translate(-50%, 0); opacity: 1; }
  }

  .toast.success {
    background: var(--color-gold, #D4AF37);
    color: var(--color-bg, #0A0A0A);
  }

  .toast.error {
    background: var(--color-bronze, #CD7F32);
    color: var(--color-bg, #0A0A0A);
  }
</style>
