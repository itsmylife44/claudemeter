import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';
import Popover from '../Popover.svelte';
import type { UsageState } from '$lib/types/usage';

const mockUsageState: UsageState = {
  organization_name: 'Test Org',
  limits: [
    { limit_type: 'FiveHour', percentage: 45, reset_time: '2h 30m', is_active: true },
    { limit_type: 'SevenDay', percentage: 72, reset_time: '3 days', is_active: true },
  ],
  extra_usage: {
    currency: 'USD',
    balance_formatted: '$25.00',
    limit_formatted: '$50.00',
    percentage: 50
  },
  most_urgent: { limit_type: 'SevenDay', percentage: 72, reset_time: '3 days', is_active: true },
  last_updated: new Date().toISOString()
};

describe('Popover', () => {
  it('shows loading state when no data', () => {
    render(Popover, { props: { usageState: null } });
    expect(screen.getByText(/LOADING/)).toBeInTheDocument();
  });

  it('shows error state', () => {
    render(Popover, { props: { usageState: null, error: 'Connection failed' } });
    expect(screen.getByText('Connection failed')).toBeInTheDocument();
    expect(screen.getByText('RETRY')).toBeInTheDocument();
  });

  it('displays usage header', () => {
    render(Popover, { props: { usageState: mockUsageState } });
    expect(screen.getByText('USAGE')).toBeInTheDocument();
  });

  it('displays primary limit percentage', () => {
    render(Popover, { props: { usageState: mockUsageState } });
    expect(screen.getByText('45%')).toBeInTheDocument();
    expect(screen.getByText('V-HOUR LIMIT')).toBeInTheDocument();
  });

  it('displays secondary limit bar', () => {
    render(Popover, { props: { usageState: mockUsageState } });
    expect(screen.getByText('VII-DAY: 72%')).toBeInTheDocument();
  });

  it('calls onRefresh when refresh button clicked', async () => {
    const onRefresh = vi.fn();
    render(Popover, { props: { usageState: mockUsageState, onRefresh } });
    
    const refreshBtn = document.querySelector('.icon-btn');
    await fireEvent.click(refreshBtn!);
    
    expect(onRefresh).toHaveBeenCalled();
  });

  it('calls onSettings when settings button clicked', async () => {
    const onSettings = vi.fn();
    render(Popover, { props: { usageState: mockUsageState, onSettings } });
    
    const buttons = document.querySelectorAll('.icon-btn');
    await fireEvent.click(buttons[1]!);
    
    expect(onSettings).toHaveBeenCalled();
  });
});
