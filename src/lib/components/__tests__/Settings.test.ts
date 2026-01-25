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
      case 'open_login_window':
        return Promise.resolve();
      default:
        return Promise.resolve();
    }
  }),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn().mockResolvedValue(() => {}),
}));

describe('Settings', () => {
  it('renders title', () => {
    render(Settings);
    expect(screen.getByText('Settings')).toBeInTheDocument();
  });

  it('shows all tabs', () => {
    render(Settings);
    expect(screen.getByText('General')).toBeInTheDocument();
    expect(screen.getByText('Account')).toBeInTheDocument();
    expect(screen.getByText('About')).toBeInTheDocument();
  });

  it('general tab is active by default', () => {
    render(Settings);
    expect(screen.getByText('Start on login')).toBeInTheDocument();
    expect(screen.getByText('Refresh interval')).toBeInTheDocument();
  });

  it('switches to authentication tab', async () => {
    render(Settings);
    await fireEvent.click(screen.getByText('Account'));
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
    
    const closeButton = document.querySelector('.close-btn');
    expect(closeButton).toBeInTheDocument();
    await fireEvent.click(closeButton!);
    
    expect(onClose).toHaveBeenCalled();
  });

  it('shows refresh interval options', () => {
    render(Settings);
    expect(screen.getByText('1 minute')).toBeInTheDocument();
    expect(screen.getByText('5 minutes')).toBeInTheDocument();
    expect(screen.getByText('10 minutes')).toBeInTheDocument();
  });

  it('shows about info in about tab', async () => {
    render(Settings);
    await fireEvent.click(screen.getByText('About'));
    expect(screen.getByText(/Made with/)).toBeInTheDocument();
  });
});
