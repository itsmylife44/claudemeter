import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';
import Popover from '../Popover.svelte';
import type { UsageState } from '$lib/types/usage';

describe('Popover', () => {
  const mockUsageState: UsageState = {
    organization_name: 'Test Org',
    limits: [
      { limit_type: 'FiveHour', percentage: 45, reset_time: '2h 30m', is_active: true },
      { limit_type: 'SevenDay', percentage: 72, reset_time: '3 days', is_active: true },
    ],
    extra_usage: null,
    most_urgent: { limit_type: 'SevenDay', percentage: 72, reset_time: '3 days', is_active: true },
    last_updated: '2025-01-24T18:00:00Z'
  };

  it('renders title', () => {
    render(Popover, { props: { usageState: mockUsageState } });
    expect(screen.getByText('Usage4Claude')).toBeInTheDocument();
  });

  it('displays organization name', () => {
    render(Popover, { props: { usageState: mockUsageState } });
    expect(screen.getByText('Test Org')).toBeInTheDocument();
  });

  it('displays all limits', () => {
    render(Popover, { props: { usageState: mockUsageState } });
    expect(screen.getByText('5-Hour')).toBeInTheDocument();
    expect(screen.getByText('7-Day')).toBeInTheDocument();
  });

  it('shows loading state when no data', () => {
    render(Popover, { props: { usageState: null } });
    expect(screen.getByText('Loading usage data...')).toBeInTheDocument();
  });

  it('shows error state', () => {
    render(Popover, { props: { usageState: null, error: 'Failed to fetch' } });
    expect(screen.getByText('Failed to fetch')).toBeInTheDocument();
    expect(screen.getByText('Retry')).toBeInTheDocument();
  });

  it('calls onRefresh when refresh button clicked', async () => {
    const onRefresh = vi.fn();
    render(Popover, { props: { usageState: mockUsageState, onRefresh } });
    
    const refreshButton = screen.getByTitle('Refresh');
    await fireEvent.click(refreshButton);
    
    expect(onRefresh).toHaveBeenCalled();
  });

  it('calls onSettings when settings button clicked', async () => {
    const onSettings = vi.fn();
    render(Popover, { props: { usageState: mockUsageState, onSettings } });
    
    const settingsButton = screen.getByTitle('Settings');
    await fireEvent.click(settingsButton);
    
    expect(onSettings).toHaveBeenCalled();
  });

  it('displays extra usage when present', () => {
    const stateWithExtra: UsageState = {
      ...mockUsageState,
      extra_usage: {
        currency: 'USD',
        balance_formatted: '$25.00',
        limit_formatted: '$50.00',
        percentage: 50
      }
    };
    render(Popover, { props: { usageState: stateWithExtra } });
    expect(screen.getByText('Extra Usage')).toBeInTheDocument();
    expect(screen.getByText('$25.00 remaining')).toBeInTheDocument();
  });

  it('shows most urgent percentage in primary ring', () => {
    render(Popover, { props: { usageState: mockUsageState } });
    const percentages = screen.getAllByText('72%');
    expect(percentages.length).toBeGreaterThanOrEqual(1);
  });

  it('disables refresh button when loading', () => {
    render(Popover, { props: { usageState: mockUsageState, loading: true } });
    const refreshButton = screen.getByTitle('Refresh');
    expect(refreshButton).toBeDisabled();
  });
});
