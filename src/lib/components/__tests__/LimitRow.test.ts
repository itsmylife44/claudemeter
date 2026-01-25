import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import LimitRow from '../LimitRow.svelte';
import type { UsageSummary } from '$lib/types/usage';

const mockLimit: UsageSummary = {
  limit_type: 'FiveHour',
  percentage: 45,
  reset_time: '2h 30m',
  is_active: true,
};

describe('LimitRow', () => {
  it('renders limit name', () => {
    render(LimitRow, { props: { limit: mockLimit } });
    expect(screen.getByText('5-Hour')).toBeInTheDocument();
  });

  it('displays percentage', () => {
    render(LimitRow, { props: { limit: mockLimit } });
    expect(screen.getByText('45% used')).toBeInTheDocument();
  });

  it('displays reset time', () => {
    render(LimitRow, { props: { limit: mockLimit } });
    expect(screen.getByText(/Resets in 2h 30m/)).toBeInTheDocument();
  });

  it('renders progress ring', () => {
    render(LimitRow, { props: { limit: mockLimit } });
    const svg = document.querySelector('svg');
    expect(svg).toBeInTheDocument();
  });

  it('applies green color for low percentage', () => {
    render(LimitRow, { props: { limit: { ...mockLimit, percentage: 30 } } });
    const percentage = screen.getByText('30% used');
    expect(percentage).toHaveClass('green');
  });

  it('applies orange color for medium percentage', () => {
    render(LimitRow, { props: { limit: { ...mockLimit, percentage: 75 } } });
    const percentage = screen.getByText('75% used');
    expect(percentage).toHaveClass('orange');
  });

  it('applies red color for high percentage', () => {
    render(LimitRow, { props: { limit: { ...mockLimit, percentage: 95 } } });
    const percentage = screen.getByText('95% used');
    expect(percentage).toHaveClass('red');
  });
});
