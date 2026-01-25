<script lang="ts">
  import { Popover, Settings, Onboarding } from '$lib/components';
  import type { UsageState } from '$lib/types';
  import { listen } from '@tauri-apps/api/event';
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount, onDestroy } from 'svelte';

  type View = 'loading' | 'onboarding' | 'popover' | 'settings';

  const isOnboardingWindow = typeof window !== 'undefined' && 
    window.location.search.includes('view=onboarding');
  const isSettingsWindow = typeof window !== 'undefined' && 
    window.location.search.includes('view=settings');

  let currentView = $state<View>(isOnboardingWindow ? 'onboarding' : isSettingsWindow ? 'settings' : 'loading');
  let usageState = $state<UsageState | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let refreshInterval: ReturnType<typeof setInterval> | null = null;
  let persistentPopover = $state(false);
  let compactView = $state(false);

  function getRefreshIntervalMs(maxPercentage: number): number {
    if (maxPercentage >= 80) return 60_000;
    if (maxPercentage >= 50) return 300_000;
    return 600_000;
  }

  function scheduleNextRefresh() {
    if (refreshInterval) {
      clearInterval(refreshInterval);
      refreshInterval = null;
    }

    const maxPercentage = usageState?.most_urgent?.percentage ?? 0;
    const intervalMs = getRefreshIntervalMs(maxPercentage);

    refreshInterval = setInterval(() => {
      fetchUsageData();
    }, intervalMs);
  }

  async function fetchUsageData() {
    loading = true;
    error = null;

    try {
      const data = await invoke<UsageState>('fetch_usage');
      usageState = data;
      
      const maxPercentage = data.most_urgent?.percentage ?? 0;
      await invoke('update_tray_icon', { percentage: maxPercentage });
      
      scheduleNextRefresh();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      loading = false;
    }
  }

  async function loadSettings() {
    try {
      const settings = await invoke<{ persistent_popover: boolean; compact_view: boolean }>('get_settings');
      persistentPopover = settings.persistent_popover;
      compactView = settings.compact_view;
    } catch {
      persistentPopover = false;
      compactView = false;
    }
  }

  onMount(() => {
    if (isOnboardingWindow || isSettingsWindow) {
      loading = false;
      return;
    }

    const unlistenRefresh = listen('refresh', () => {
      fetchUsageData();
    });

    const unlistenNavigate = listen<string>('navigate', (event) => {
      if (event.payload === '/settings') {
        currentView = 'settings';
      }
    });

    const unlistenLoginComplete = listen('login-complete', async () => {
      await invoke('close_onboarding_window');
      currentView = 'popover';
      fetchUsageData();
    });

    const unlistenOnboardingComplete = listen('onboarding-complete', async () => {
      await invoke('close_onboarding_window');
      currentView = 'popover';
      fetchUsageData();
    });

    const unlistenSettingsChanged = listen('settings-changed', async () => {
      await loadSettings();
    });

    const currentWindow = getCurrentWindow();
    const unlistenFocusLost = currentWindow.onFocusChanged(async ({ payload: focused }) => {
      if (!focused && !persistentPopover && currentView === 'popover') {
        await invoke('hide_popover');
      }
    });

    (async () => {
      await loadSettings();
      
      try {
        const sessionKey = await invoke<string | null>('get_stored_session_key');
        if (sessionKey) {
          currentView = 'popover';
          fetchUsageData();
        } else {
          await invoke('open_onboarding_window');
          loading = false;
        }
      } catch {
        await invoke('open_onboarding_window');
        loading = false;
      }
    })();

    return () => {
      unlistenRefresh.then(fn => fn());
      unlistenNavigate.then(fn => fn());
      unlistenLoginComplete.then(fn => fn());
      unlistenOnboardingComplete.then(fn => fn());
      unlistenSettingsChanged.then(fn => fn());
      unlistenFocusLost.then(fn => fn());
    };
  });

  onDestroy(() => {
    if (refreshInterval) {
      clearInterval(refreshInterval);
    }
  });

  function handleRefresh() {
    fetchUsageData();
  }

  async function handleSettings() {
    await invoke('open_settings_window');
  }

  async function handleCloseSettings() {
    await invoke('close_settings_window');
  }

  async function handleOnboardingComplete() {
    if (isOnboardingWindow) {
      await invoke('complete_onboarding');
    } else {
      currentView = 'popover';
      fetchUsageData();
    }
  }
</script>

<main class="app">
  {#if currentView === 'loading'}
    <div class="loading-screen">
      <div class="spinner"></div>
    </div>
  {:else if currentView === 'onboarding' || isOnboardingWindow}
    <Onboarding onComplete={handleOnboardingComplete} />
  {:else if currentView === 'settings' || isSettingsWindow}
    <Settings onClose={handleCloseSettings} />
  {:else}
    <Popover 
      {usageState} 
      {loading} 
      {error}
      compact={compactView}
      onRefresh={handleRefresh}
      onSettings={handleSettings}
    />
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    background: transparent;
  }

  .app {
    display: flex;
    justify-content: center;
    align-items: flex-start;
    min-height: 100vh;
    padding: 0;
  }

  .loading-screen {
    display: flex;
    justify-content: center;
    align-items: center;
    min-height: 100vh;
  }

  .spinner {
    width: 40px;
    height: 40px;
    border: 3px solid #e5e7eb;
    border-top-color: #3b82f6;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }
</style>
