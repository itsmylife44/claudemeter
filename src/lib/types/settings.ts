export interface AppSettings {
  start_on_login: boolean;
  refresh_interval_seconds: number;
  show_notifications: boolean;
  persistent_popover: boolean;
  compact_view: boolean;
}

export const defaultSettings: AppSettings = {
  start_on_login: false,
  refresh_interval_seconds: 300,
  show_notifications: true,
  persistent_popover: false,
  compact_view: false,
};

export type SettingsTab = 'general' | 'authentication' | 'about';
