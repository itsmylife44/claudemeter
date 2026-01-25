export type UsageLimitType = 'FiveHour' | 'SevenDay' | 'ExtraUsage' | 'Opus' | 'Sonnet';

export interface UsageSummary {
  limit_type: UsageLimitType;
  percentage: number;
  reset_time: string | null;
  is_active: boolean;
}

export interface ExtraUsageSummary {
  currency: string;
  balance_formatted: string | null;
  limit_formatted: string | null;
  percentage: number | null;
}

export interface UsageState {
  organization_name: string;
  limits: UsageSummary[];
  extra_usage: ExtraUsageSummary | null;
  most_urgent: UsageSummary | null;
  last_updated: string;
}

export type IconColor = 'gold' | 'bronze' | 'copper';

export function getColorFromPercentage(percentage: number): IconColor {
  if (percentage < 70) return 'gold';
  if (percentage < 90) return 'bronze';
  return 'copper';
}

export function getLimitDisplayName(limitType: UsageLimitType): string {
  switch (limitType) {
    case 'FiveHour': return '5-Hour';
    case 'SevenDay': return '7-Day';
    case 'ExtraUsage': return 'Extra Usage';
    case 'Opus': return 'Opus';
    case 'Sonnet': return 'Sonnet';
  }
}
