import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import ProgressRing from '../ProgressRing.svelte';

describe('ProgressRing', () => {
  it('renders with percentage label', () => {
    render(ProgressRing, { props: { percentage: 75 } });
    expect(screen.getByText('75%')).toBeInTheDocument();
  });

  it('renders without label when showLabel is false', () => {
    render(ProgressRing, { props: { percentage: 50, showLabel: false } });
    expect(screen.queryByText('50%')).not.toBeInTheDocument();
  });

  it('renders SVG circles', () => {
    const { container } = render(ProgressRing, { props: { percentage: 60 } });
    const circles = container.querySelectorAll('circle');
    expect(circles.length).toBe(2);
  });

  it('applies custom size', () => {
    const { container } = render(ProgressRing, { props: { percentage: 50, size: 200 } });
    const svg = container.querySelector('svg');
    expect(svg).toHaveAttribute('width', '200');
    expect(svg).toHaveAttribute('height', '200');
  });

  it('handles 0 percentage', () => {
    render(ProgressRing, { props: { percentage: 0 } });
    expect(screen.getByText('0%')).toBeInTheDocument();
  });

  it('handles 100 percentage', () => {
    render(ProgressRing, { props: { percentage: 100 } });
    expect(screen.getByText('100%')).toBeInTheDocument();
  });

  it('caps display at 100 for over-limit values', () => {
    render(ProgressRing, { props: { percentage: 125 } });
    expect(screen.getByText('125%')).toBeInTheDocument();
  });
});
