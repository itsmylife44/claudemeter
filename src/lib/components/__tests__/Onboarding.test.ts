import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';
import Onboarding from '../Onboarding.svelte';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn().mockImplementation((cmd: string) => {
    switch (cmd) {
      case 'save_session_key':
        return Promise.resolve();
      case 'validate_session_key':
        return Promise.resolve('Test Organization');
      default:
        return Promise.resolve();
    }
  }),
}));

describe('Onboarding', () => {
  it('renders welcome screen on step 1', () => {
    render(Onboarding);
    expect(screen.getByText('Welcome to ClaudeMeter')).toBeInTheDocument();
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
    
    expect(screen.getByRole('heading', { name: 'Connect Account' })).toBeInTheDocument();
  });

  it('shows instructions on step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    expect(screen.getByText('How to get your Session Key')).toBeInTheDocument();
  });

  it('shows session key input on step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    expect(screen.getByPlaceholderText('sk-ant-sid01-...')).toBeInTheDocument();
  });

  it('can navigate back from step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    await fireEvent.click(screen.getByText('Back'));
    
    expect(screen.getByText('Welcome to ClaudeMeter')).toBeInTheDocument();
  });

  it('validates empty session key', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    const button = screen.getByRole('button', { name: 'Connect Account' });
    expect(button).toBeDisabled();
  });

  it('validates session key format', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    const input = screen.getByPlaceholderText('sk-ant-sid01-...');
    await fireEvent.input(input, { target: { value: 'invalid-key' } });
    
    const button = screen.getByRole('button', { name: 'Connect Account' });
    expect(button).not.toBeDisabled();
    
    await fireEvent.click(button);
    
    expect(screen.getByText('Session key should start with "sk-ant-sid"')).toBeInTheDocument();
  });

  it('shows success screen on step 3', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    const input = screen.getByPlaceholderText('sk-ant-sid01-...');
    await fireEvent.input(input, { target: { value: 'sk-ant-sid01-test-key' } });
    
    const button = screen.getByRole('button', { name: 'Connect Account' });
    await fireEvent.click(button);
    
    await vi.waitFor(() => {
      expect(screen.getByText("You're All Set!")).toBeInTheDocument();
    });
  });

  it('calls onComplete when finishing', async () => {
    const onComplete = vi.fn();
    render(Onboarding, { props: { onComplete } });
    
    await fireEvent.click(screen.getByText('Get Started'));
    
    const input = screen.getByPlaceholderText('sk-ant-sid01-...');
    await fireEvent.input(input, { target: { value: 'sk-ant-sid01-test-key' } });
    
    const button = screen.getByRole('button', { name: 'Connect Account' });
    await fireEvent.click(button);
    
    await vi.waitFor(() => {
      expect(screen.getByText('Start Using App')).toBeInTheDocument();
    });
    
    await fireEvent.click(screen.getByText('Start Using App'));
    expect(onComplete).toHaveBeenCalled();
  });
});
