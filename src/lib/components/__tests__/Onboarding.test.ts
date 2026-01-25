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
    expect(screen.getByText('CLAUDEMETER')).toBeInTheDocument();
    expect(screen.getByText('WELCOME')).toBeInTheDocument();
    expect(screen.getByText('BEGIN SETUP')).toBeInTheDocument();
  });

  it('shows step diamonds', () => {
    render(Onboarding);
    const diamonds = document.querySelectorAll('.step-diamond');
    expect(diamonds.length).toBe(3);
  });

  it('shows features list on step 1', () => {
    render(Onboarding);
    expect(screen.getByText(/Track V-hour and VII-day limits/)).toBeInTheDocument();
    expect(screen.getByText(/Color-coded indicators/)).toBeInTheDocument();
  });

  it('navigates to step 2 when clicking BEGIN SETUP', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('BEGIN SETUP'));
    
    expect(screen.getByRole('heading', { name: 'CONNECT ACCOUNT' })).toBeInTheDocument();
  });

  it('shows instructions on step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('BEGIN SETUP'));
    
    expect(screen.getByText('SESSION KEY INSTRUCTIONS')).toBeInTheDocument();
  });

  it('shows session key input on step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('BEGIN SETUP'));
    
    expect(screen.getByPlaceholderText('sk-ant-sid01-...')).toBeInTheDocument();
  });

  it('can navigate back from step 2', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('BEGIN SETUP'));
    await fireEvent.click(screen.getByText('← BACK'));
    
    expect(screen.getByText('CLAUDEMETER')).toBeInTheDocument();
  });

  it('validates empty session key', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('BEGIN SETUP'));
    
    const button = screen.getByRole('button', { name: 'CONNECT' });
    expect(button).toBeDisabled();
  });

  it('validates session key format', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('BEGIN SETUP'));
    
    const input = screen.getByPlaceholderText('sk-ant-sid01-...');
    await fireEvent.input(input, { target: { value: 'invalid-key' } });
    
    const button = screen.getByRole('button', { name: 'CONNECT' });
    expect(button).not.toBeDisabled();
    
    await fireEvent.click(button);
    
    expect(screen.getByText('Session key should start with "sk-ant-sid"')).toBeInTheDocument();
  });

  it('shows success screen on step 3', async () => {
    render(Onboarding);
    await fireEvent.click(screen.getByText('BEGIN SETUP'));
    
    const input = screen.getByPlaceholderText('sk-ant-sid01-...');
    await fireEvent.input(input, { target: { value: 'sk-ant-sid01-test-key' } });
    
    const button = screen.getByRole('button', { name: 'CONNECT' });
    await fireEvent.click(button);
    
    await vi.waitFor(() => {
      expect(screen.getByText('CONNECTED')).toBeInTheDocument();
    });
  });

  it('calls onComplete when finishing', async () => {
    const onComplete = vi.fn();
    render(Onboarding, { props: { onComplete } });
    
    await fireEvent.click(screen.getByText('BEGIN SETUP'));
    
    const input = screen.getByPlaceholderText('sk-ant-sid01-...');
    await fireEvent.input(input, { target: { value: 'sk-ant-sid01-test-key' } });
    
    const button = screen.getByRole('button', { name: 'CONNECT' });
    await fireEvent.click(button);
    
    await vi.waitFor(() => {
      expect(screen.getByText('LAUNCH APPLICATION')).toBeInTheDocument();
    });
    
    await fireEvent.click(screen.getByText('LAUNCH APPLICATION'));
    expect(onComplete).toHaveBeenCalled();
  });
});
