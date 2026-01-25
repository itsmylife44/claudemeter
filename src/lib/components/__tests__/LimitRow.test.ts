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
    expect(screen.getByText('V-HOUR')).toBeInTheDocument();
  });

  it('displays percentage', () => {
    render(LimitRow, { props: { limit: mockLimit } });
    expect(screen.getByText('45% USED')).toBeInTheDocument();
  });

  it('displays reset time', () => {
    render(LimitRow, { props: { limit: mockLimit } });
    expect(screen.getByText(/RESETS 2h 30m/)).toBeInTheDocument();
  });

  it('renders progress ring', () => {
    render(LimitRow, { props: { limit: mockLimit } });
    const svg = document.querySelector('svg');
    expect(svg).toBeInTheDocument();
  });

  it('applies gold color for low percentage', () => {
    render(LimitRow, { props: { limit: { ...mockLimit, percentage: 30 } } });
    const percentage = screen.getByText('30% USED');
    expect(percentage).toHaveClass('gold');
  });

  it('applies bronze color for medium percentage', () => {
    render(LimitRow, { props: { limit: { ...mockLimit, percentage: 75 } } });
    const percentage = screen.getByText('75% USED');
    expect(percentage).toHaveClass('bronze');
  });

  it('applies copper color for high percentage', () => {
    render(LimitRow, { props: { limit: { ...mockLimit, percentage: 95 } } });
    const percentage = screen.getByText('95% USED');
    expect(percentage).toHaveClass('copper');
  });
});
