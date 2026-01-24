import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import LimitRow from '../LimitRow.svelte';
import type { UsageSummary } from '$lib/types/usage';

describe('LimitRow', () => {
  const mockLimit: UsageSummary = {
    limit_type: 'FiveHour',
    percentage: 45,
    reset_time: '2h 30m',
    is_active: true
  };

  it('displays limit name', () => {
    render(LimitRow, { props: { limit: mockLimit } });
    expect(screen.getByText('5-Hour')).toBeInTheDocument();
  });

  it('displays percentage', () => {
    render(LimitRow, { props: { limit: mockLimit } });
    expect(screen.getByText('45%')).toBeInTheDocument();
  });

  it('displays reset time', () => {
    render(LimitRow, { props: { limit: mockLimit } });
    expect(screen.getByText('resets in 2h 30m')).toBeInTheDocument();
  });

  it('handles missing reset time', () => {
    const limitNoReset: UsageSummary = { ...mockLimit, reset_time: null };
    render(LimitRow, { props: { limit: limitNoReset } });
    expect(screen.queryByText(/resets in/)).not.toBeInTheDocument();
  });

  it('displays SevenDay limit correctly', () => {
    const sevenDayLimit: UsageSummary = {
      limit_type: 'SevenDay',
      percentage: 72,
      reset_time: '3 days',
      is_active: true
    };
    render(LimitRow, { props: { limit: sevenDayLimit } });
    expect(screen.getByText('7-Day')).toBeInTheDocument();
  });

  it('displays Opus limit correctly', () => {
    const opusLimit: UsageSummary = {
      limit_type: 'Opus',
      percentage: 30,
      reset_time: null,
      is_active: true
    };
    render(LimitRow, { props: { limit: opusLimit } });
    expect(screen.getByText('Opus')).toBeInTheDocument();
  });

  it('displays Sonnet limit correctly', () => {
    const sonnetLimit: UsageSummary = {
      limit_type: 'Sonnet',
      percentage: 85,
      reset_time: '2 days',
      is_active: true
    };
    render(LimitRow, { props: { limit: sonnetLimit } });
    expect(screen.getByText('Sonnet')).toBeInTheDocument();
  });
});
