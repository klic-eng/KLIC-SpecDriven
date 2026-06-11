import { fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { AuthProvider, useAuth } from './AuthContext';

function tokenWithPayload(payload: Record<string, unknown>): string {
  return `header.${btoa(JSON.stringify(payload))}.signature`;
}

function AuthHarness() {
  const { authError, login, user } = useAuth();

  return (
    <div>
      <div data-testid="auth-error">{authError ?? ''}</div>
      <div data-testid="auth-user">{user?.credential ?? ''}</div>
      <button
        type="button"
        onClick={() => login({ credential: tokenWithPayload({}) } as google.accounts.oauth2.IdTokenResponse)}
      >
        invalid token
      </button>
      <button
        type="button"
        onClick={() => login({ credential: tokenWithPayload({ email: 'user@example.com' }) } as google.accounts.oauth2.IdTokenResponse)}
      >
        blocked domain
      </button>
      <button
        type="button"
        onClick={() => login({ credential: tokenWithPayload({ email: 'user@gmail.com' }) } as google.accounts.oauth2.IdTokenResponse)}
      >
        allowed domain
      </button>
    </div>
  );
}

function renderHarness() {
  return render(
    <AuthProvider>
      <AuthHarness />
    </AuthProvider>,
  );
}

describe('AuthContext', () => {
  afterEach(() => {
    sessionStorage.clear();
    vi.restoreAllMocks();
  });

  it('stores invalid token errors inline without using browser alert', () => {
    const alertSpy = vi.spyOn(window, 'alert').mockImplementation(() => undefined);
    renderHarness();

    fireEvent.click(screen.getByRole('button', { name: 'invalid token' }));

    expect(screen.getByTestId('auth-error')).toHaveTextContent('Invalid token: 이메일 정보를 찾을 수 없습니다');
    expect(screen.getByTestId('auth-user')).toHaveTextContent('');
    expect(sessionStorage.getItem('gido_auth')).toBeNull();
    expect(alertSpy).not.toHaveBeenCalled();
  });

  it('stores blocked domain errors inline without using browser alert', () => {
    const alertSpy = vi.spyOn(window, 'alert').mockImplementation(() => undefined);
    renderHarness();

    fireEvent.click(screen.getByRole('button', { name: 'blocked domain' }));

    expect(screen.getByTestId('auth-error')).toHaveTextContent('접근이 허용되지 않은 도메인입니다');
    expect(screen.getByTestId('auth-error')).toHaveTextContent('klic.co.kr, gmail.com');
    expect(sessionStorage.getItem('gido_auth')).toBeNull();
    expect(alertSpy).not.toHaveBeenCalled();
  });

  it('clears auth errors after a successful login', () => {
    renderHarness();

    fireEvent.click(screen.getByRole('button', { name: 'invalid token' }));
    expect(screen.getByTestId('auth-error')).toHaveTextContent('Invalid token');

    fireEvent.click(screen.getByRole('button', { name: 'allowed domain' }));

    expect(screen.getByTestId('auth-error').textContent).toBe('');
    expect(screen.getByTestId('auth-user')).toHaveTextContent('header.');
    expect(JSON.parse(sessionStorage.getItem('gido_auth') ?? '{}')).toMatchObject({
      credential: expect.stringContaining('header.'),
    });
  });
});
