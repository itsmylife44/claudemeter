import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';
import Settings from '../Settings.svelte';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn().mockImplementation((cmd: string) => {
    switch (cmd) {
      case 'get_settings':
        return Promise.resolve({
          start_on_login: false,
          refresh_interval_seconds: 300,
          show_notifications: true,
        });
      case 'get_app_version':
        return Promise.resolve('1.0.0');
      case 'get_stored_session_key':
        return Promise.resolve(null);
      default:
        return Promise.resolve();
    }
  }),
}));

describe('Settings', () => {
  it('renders title', () => {
    render(Settings);
    expect(screen.getByText('Settings')).toBeInTheDocument();
  });

  it('shows all tabs', () => {
    render(Settings);
    expect(screen.getByText('General')).toBeInTheDocument();
    expect(screen.getByText('Authentication')).toBeInTheDocument();
    expect(screen.getByText('About')).toBeInTheDocument();
  });

  it('general tab is active by default', () => {
    render(Settings);
    expect(screen.getByText('Start on login')).toBeInTheDocument();
    expect(screen.getByText('Refresh interval')).toBeInTheDocument();
  });

  it('switches to authentication tab', async () => {
    render(Settings);
    await fireEvent.click(screen.getByText('Authentication'));
    expect(screen.getByText('Session Key')).toBeInTheDocument();
  });

  it('switches to about tab', async () => {
    render(Settings);
    await fireEvent.click(screen.getByText('About'));
    expect(screen.getByText('Usage4Claude')).toBeInTheDocument();
    expect(screen.getByText('GitHub Repository')).toBeInTheDocument();
  });

  it('calls onClose when close button clicked', async () => {
    const onClose = vi.fn();
    render(Settings, { props: { onClose } });
    
    const closeButton = screen.getByText('×');
    await fireEvent.click(closeButton);
    
    expect(onClose).toHaveBeenCalled();
  });

  it('shows refresh interval options', () => {
    render(Settings);
    expect(screen.getByText('1 minute')).toBeInTheDocument();
    expect(screen.getByText('5 minutes')).toBeInTheDocument();
    expect(screen.getByText('10 minutes')).toBeInTheDocument();
  });

  it('shows API disclaimer in about tab', async () => {
    render(Settings);
    await fireEvent.click(screen.getByText('About'));
    expect(screen.getByText(/unofficial API/)).toBeInTheDocument();
  });
});
