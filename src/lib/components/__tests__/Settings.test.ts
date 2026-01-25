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
    expect(screen.getByText('SETTINGS')).toBeInTheDocument();
  });

  it('shows all tabs', () => {
    render(Settings);
    expect(screen.getByText('GENERAL')).toBeInTheDocument();
    expect(screen.getByText('ACCOUNT')).toBeInTheDocument();
    expect(screen.getByText('ABOUT')).toBeInTheDocument();
  });

  it('general tab is active by default', () => {
    render(Settings);
    expect(screen.getByText('START ON LOGIN')).toBeInTheDocument();
    expect(screen.getByText('REFRESH INTERVAL')).toBeInTheDocument();
  });

  it('switches to authentication tab', async () => {
    render(Settings);
    await fireEvent.click(screen.getByText('ACCOUNT'));
    expect(screen.getByText('SESSION KEY')).toBeInTheDocument();
  });

  it('switches to about tab', async () => {
    render(Settings);
    await fireEvent.click(screen.getByText('ABOUT'));
    expect(screen.getByText('CLAUDEMETER')).toBeInTheDocument();
    expect(screen.getByText('GITHUB REPOSITORY')).toBeInTheDocument();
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
    expect(screen.getByText('I MINUTE')).toBeInTheDocument();
    expect(screen.getByText('V MINUTES')).toBeInTheDocument();
    expect(screen.getByText('X MINUTES')).toBeInTheDocument();
  });

  it('shows about info in about tab', async () => {
    render(Settings);
    await fireEvent.click(screen.getByText('ABOUT'));
    expect(screen.getByText(/CRAFTED/)).toBeInTheDocument();
  });
});
