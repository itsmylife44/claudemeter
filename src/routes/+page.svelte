<script lang="ts">
  import { Popover, Settings, Onboarding } from '$lib/components';
  import type { UsageState } from '$lib/types';
  import { listen } from '@tauri-apps/api/event';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';

  type View = 'loading' | 'onboarding' | 'popover' | 'settings';

  let currentView = $state<View>('loading');
  let usageState = $state<UsageState | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);

  onMount(async () => {
    const unlistenRefresh = listen('refresh', () => {
      handleRefresh();
    });

    const unlistenNavigate = listen<string>('navigate', (event) => {
      if (event.payload === '/settings') {
        currentView = 'settings';
      }
    });

    try {
      const sessionKey = await invoke<string | null>('get_stored_session_key');
      if (sessionKey) {
        currentView = 'popover';
        loadMockData();
      } else {
        currentView = 'onboarding';
      }
    } catch {
      currentView = 'onboarding';
    }

    return () => {
      unlistenRefresh.then(fn => fn());
      unlistenNavigate.then(fn => fn());
    };
  });

  function loadMockData() {
    loading = true;
    error = null;

    setTimeout(() => {
      usageState = {
        organization_name: 'Personal',
        limits: [
          { limit_type: 'FiveHour', percentage: 45, reset_time: '2h 30m', is_active: true },
          { limit_type: 'SevenDay', percentage: 72, reset_time: '3 days', is_active: true },
          { limit_type: 'Opus', percentage: 30, reset_time: '5 days', is_active: true },
          { limit_type: 'Sonnet', percentage: 85, reset_time: '2 days', is_active: true },
        ],
        extra_usage: {
          currency: 'USD',
          balance_formatted: '$25.00',
          limit_formatted: '$50.00',
          percentage: 50
        },
        most_urgent: { limit_type: 'Sonnet', percentage: 85, reset_time: '2 days', is_active: true },
        last_updated: new Date().toISOString()
      };
      loading = false;
    }, 500);
  }

  function handleRefresh() {
    loadMockData();
  }

  function handleSettings() {
    currentView = 'settings';
  }

  function handleCloseSettings() {
    currentView = 'popover';
  }

  function handleOnboardingComplete() {
    currentView = 'popover';
    loadMockData();
  }
</script>

<main class="app">
  {#if currentView === 'loading'}
    <div class="loading-screen">
      <div class="spinner"></div>
    </div>
  {:else if currentView === 'onboarding'}
    <Onboarding onComplete={handleOnboardingComplete} />
  {:else if currentView === 'settings'}
    <Settings onClose={handleCloseSettings} />
  {:else}
    <Popover 
      {usageState} 
      {loading} 
      {error}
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
