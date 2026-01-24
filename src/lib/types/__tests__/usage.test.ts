import { describe, it, expect } from 'vitest';
import { getColorFromPercentage, getLimitDisplayName } from '../usage';

describe('getColorFromPercentage', () => {
  it('returns green for low usage', () => {
    expect(getColorFromPercentage(0)).toBe('green');
    expect(getColorFromPercentage(50)).toBe('green');
    expect(getColorFromPercentage(69)).toBe('green');
  });

  it('returns orange for medium usage', () => {
    expect(getColorFromPercentage(70)).toBe('orange');
    expect(getColorFromPercentage(80)).toBe('orange');
    expect(getColorFromPercentage(89)).toBe('orange');
  });

  it('returns red for high usage', () => {
    expect(getColorFromPercentage(90)).toBe('red');
    expect(getColorFromPercentage(100)).toBe('red');
    expect(getColorFromPercentage(150)).toBe('red');
  });
});

describe('getLimitDisplayName', () => {
  it('returns correct display names', () => {
    expect(getLimitDisplayName('FiveHour')).toBe('5-Hour');
    expect(getLimitDisplayName('SevenDay')).toBe('7-Day');
    expect(getLimitDisplayName('ExtraUsage')).toBe('Extra Usage');
    expect(getLimitDisplayName('Opus')).toBe('Opus');
    expect(getLimitDisplayName('Sonnet')).toBe('Sonnet');
  });
});
