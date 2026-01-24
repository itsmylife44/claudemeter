import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';
import Onboarding from '../Onboarding.svelte';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn().mockImplementation((cmd: string) => {
    switch (cmd) {
      case 'save_session_key':
        return Promise.resolve();
      default:
        return Promise.resolve();
    }
  }),
}));

describe('Onboarding', () => {
  it('renders welcome screen on step 1', () => {
    render(Onboarding);
    expect(screen.getByText('Welcome to Usage4Claude')).toBeInTheDocument();
    expect(screen.getByText('Get Started')).toBeInTheDocument();
  });

  it('shows step indicator', () => {
    render(Onboarding);
    expect(screen.getByText('Step 1 of 3')).toBeInTheDocument();
  });

  it('shows features list on step 1', () => {
    render(Onboarding);
    expect(screen.getByText(/Track 5-hour and 7-day usage limits/)).toBeInTheDocument();
    expect(screen.getByText(/Color-coded indicators/)).toBeInTheDocument();
  });

  it('navigates to step 2 when clicking Get Started', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    expect(screen.getByText('Connect Your Account')).toBeInTheDocument();
    expect(screen.getByText('Step 2 of 3')).toBeInTheDocument();
  });

  it('shows session key input on step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    expect(screen.getByLabelText('Session Key')).toBeInTheDocument();
    expect(screen.getByPlaceholderText('sk-ant-sid01-...')).toBeInTheDocument();
  });

  it('shows instructions on step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    expect(screen.getByText('How to find your session key:')).toBeInTheDocument();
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
    await fireEvent.click(screen.getByText('Continue'));
    
    expect(screen.getByText('Please enter your session key')).toBeInTheDocument();
  });

  it('validates session key format', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    const input = screen.getByLabelText('Session Key');
    await fireEvent.input(input, { target: { value: 'invalid-key' } });
    await fireEvent.click(screen.getByText('Continue'));
    
    expect(screen.getByText('Session key should start with "sk-ant-sid"')).toBeInTheDocument();
  });

  it('shows success screen on step 3', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('Get Started'));
    
    const input = screen.getByLabelText('Session Key');
    await fireEvent.input(input, { target: { value: 'sk-ant-sid01-test-key' } });
    await fireEvent.click(screen.getByText('Continue'));
    
    await vi.waitFor(() => {
      expect(screen.getByText("You're All Set!")).toBeInTheDocument();
    });
  });

  it('calls onComplete when finishing', async () => {
    const onComplete = vi.fn();
    render(Onboarding, { props: { onComplete } });
    
    await fireEvent.click(screen.getByText('Get Started'));
    
    const input = screen.getByLabelText('Session Key');
    await fireEvent.input(input, { target: { value: 'sk-ant-sid01-test-key' } });
    await fireEvent.click(screen.getByText('Continue'));
    
    await vi.waitFor(() => {
      expect(screen.getByText('Start Using Usage4Claude')).toBeInTheDocument();
    });
    
    await fireEvent.click(screen.getByText('Start Using Usage4Claude'));
    expect(onComplete).toHaveBeenCalled();
  });
});
