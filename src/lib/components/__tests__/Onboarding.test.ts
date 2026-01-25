import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';
import Onboarding from '../Onboarding.svelte';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn().mockImplementation((cmd: string) => {
    switch (cmd) {
      case 'save_session_key':
        return Promise.resolve();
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

describe('Onboarding', () => {
  it('renders welcome screen on step 1', () => {
    render(Onboarding);
    expect(screen.getByText('Welcome to Usage4Claude')).toBeInTheDocument();
    expect(screen.getByText('Get Started')).toBeInTheDocument();
  });

  it('shows step dots', () => {
    render(Onboarding);
    const dots = document.querySelectorAll('.dot');
    expect(dots.length).toBe(3);
  });

  it('shows features list on step 1', () => {
    render(Onboarding);
    expect(screen.getByText(/Track 5-hour and 7-day limits/)).toBeInTheDocument();
    expect(screen.getByText(/Smart color-coded indicators/)).toBeInTheDocument();
  });

  it('navigates to step 2 when clicking Get Started', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    expect(screen.getByText('Connect Account')).toBeInTheDocument();
  });

  it('shows login button on step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    expect(screen.getByText('Sign in with Claude')).toBeInTheDocument();
  });

  it('shows manual entry option on step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    expect(screen.getByText('Enter session key manually')).toBeInTheDocument();
  });

  it('shows session key input when expanding manual section', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    await fireEvent.click(screen.getByText('Enter session key manually'));
    
    expect(screen.getByPlaceholderText('sk-ant-sid01-...')).toBeInTheDocument();
  });

  it('can navigate back from step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    await fireEvent.click(screen.getByText('Back'));
    
    expect(screen.getByText('Welcome to Usage4Claude')).toBeInTheDocument();
  });

  it('validates empty session key', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    await fireEvent.click(screen.getByText('Enter session key manually'));
    await fireEvent.click(screen.getByText('Save Key'));
    
    expect(screen.getByText('Please enter your session key')).toBeInTheDocument();
  });

  it('validates session key format', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    await fireEvent.click(screen.getByText('Enter session key manually'));
    
    const input = screen.getByPlaceholderText('sk-ant-sid01-...');
    await fireEvent.input(input, { target: { value: 'invalid-key' } });
    await fireEvent.click(screen.getByText('Save Key'));
    
    expect(screen.getByText('Session key should start with "sk-ant-sid"')).toBeInTheDocument();
  });

  it('shows success screen on step 3', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    await fireEvent.click(screen.getByText('Enter session key manually'));
    
    const input = screen.getByPlaceholderText('sk-ant-sid01-...');
    await fireEvent.input(input, { target: { value: 'sk-ant-sid01-test-key' } });
    await fireEvent.click(screen.getByText('Save Key'));
    
    await vi.waitFor(() => {
      expect(screen.getByText("You're All Set!")).toBeInTheDocument();
    });
  });

  it('calls onComplete when finishing', async () => {
    const onComplete = vi.fn();
    render(Onboarding, { props: { onComplete } });
    
    await fireEvent.click(screen.getByText('Get Started'));
    await fireEvent.click(screen.getByText('Enter session key manually'));
    
    const input = screen.getByPlaceholderText('sk-ant-sid01-...');
    await fireEvent.input(input, { target: { value: 'sk-ant-sid01-test-key' } });
    await fireEvent.click(screen.getByText('Save Key'));
    
    await vi.waitFor(() => {
      expect(screen.getByText('Start Using App')).toBeInTheDocument();
    });
    
    await fireEvent.click(screen.getByText('Start Using App'));
    expect(onComplete).toHaveBeenCalled();
  });
});
