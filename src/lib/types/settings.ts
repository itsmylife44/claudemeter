export interface AppSettings {
  start_on_login: boolean;
  refresh_interval_seconds: number;
  show_notifications: boolean;
}

export const defaultSettings: AppSettings = {
  start_on_login: false,
  refresh_interval_seconds: 300,
  show_notifications: true,
};

export type SettingsTab = 'general' | 'authentication' | 'about';
