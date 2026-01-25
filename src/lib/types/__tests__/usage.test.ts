import { describe, it, expect } from 'vitest';
import { getColorFromPercentage, getLimitDisplayName } from '../usage';

describe('getColorFromPercentage', () => {
  it('returns gold for low usage', () => {
    expect(getColorFromPercentage(0)).toBe('gold');
    expect(getColorFromPercentage(50)).toBe('gold');
    expect(getColorFromPercentage(69)).toBe('gold');
  });

  it('returns bronze for medium usage', () => {
    expect(getColorFromPercentage(70)).toBe('bronze');
    expect(getColorFromPercentage(80)).toBe('bronze');
    expect(getColorFromPercentage(89)).toBe('bronze');
  });

  it('returns copper for high usage', () => {
    expect(getColorFromPercentage(90)).toBe('copper');
    expect(getColorFromPercentage(100)).toBe('copper');
    expect(getColorFromPercentage(150)).toBe('copper');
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
