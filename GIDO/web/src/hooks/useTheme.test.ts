/**
 * useTheme Hook Tests
 *
 * Spec: dark-mode-fix
 * Requirements: G-SFR-DARK-002, G-SFR-DARK-003
 *
 * Test Plan:
 * 1. Theme toggle functionality
 * 2. LocalStorage persistence
 * 3. System theme detection
 * 4. HTML class application
 */

import { renderHook, act } from '@testing-library/react';
import { describe, it, expect, beforeEach, vi } from 'vitest';
import { useTheme } from './useTheme';

// Mock localStorage
const localStorageMock = (() => {
  let store: Record<string, string> = {};
  return {
    getItem: (key: string) => store[key] || null,
    setItem: (key: string, value: string) => { store[key] = value; },
    removeItem: (key: string) => { delete store[key]; },
    clear: () => { store = {}; },
  };
})();

Object.defineProperty(window, 'localStorage', {
  value: localStorageMock,
});

// Mock matchMedia
const mockMatchMedia = vi.fn();
Object.defineProperty(window, 'matchMedia', {
  writable: true,
  value: mockMatchMedia,
});

describe('useTheme', () => {
  beforeEach(() => {
    localStorage.clear();
    vi.clearAllMocks();
    // Reset document class
    document.documentElement.classList.remove('dark');
    // Default matchMedia mock
    mockMatchMedia.mockReturnValue({
      matches: false,
      media: '(prefers-color-scheme: dark)',
      onchange: null,
      addListener: vi.fn(),
      removeListener: vi.fn(),
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      dispatchEvent: vi.fn(),
    });
  });

  /**
   * AC-DARK-002: Theme Toggle
   * WHEN user clicks toggle button
   * THEN system SHALL switch between light and dark mode
   */
  describe('AC-DARK-002: Theme Toggle', () => {
    it('should toggle theme from light to dark', () => {
      // Given: Start with light theme
      const { result } = renderHook(() => useTheme());
      act(() => {
        result.current.setTheme('light');
      });
      expect(result.current.theme).toBe('light');

      // When: Toggle theme
      act(() => {
        result.current.toggleTheme();
      });

      // Then: Theme should be dark
      expect(result.current.theme).toBe('dark');
    });

    it('should toggle theme from dark to light', () => {
      // Given: Start with dark theme
      const { result } = renderHook(() => useTheme());
      act(() => {
        result.current.setTheme('dark');
      });
      expect(result.current.theme).toBe('dark');

      // When: Toggle theme
      act(() => {
        result.current.toggleTheme();
      });

      // Then: Theme should be light
      expect(result.current.theme).toBe('light');
    });
  });

  /**
   * AC-DARK-002: LocalStorage Persistence
   * WHEN user changes theme
   * THEN system SHALL save to localStorage with 'gido-theme' key
   */
  describe('AC-DARK-002: LocalStorage Persistence', () => {
    it('should save theme to localStorage when setTheme is called', () => {
      // Given
      const { result } = renderHook(() => useTheme());

      // When
      act(() => {
        result.current.setTheme('dark');
      });

      // Then
      expect(localStorage.getItem('gido-theme')).toBe('dark');
    });

    it('should save theme to localStorage when toggleTheme is called', () => {
      // Given
      const { result } = renderHook(() => useTheme());

      // When
      act(() => {
        result.current.toggleTheme();
      });

      // Then
      expect(localStorage.getItem('gido-theme')).toBeTruthy();
    });

    it('should load theme from localStorage on initialization', () => {
      // Given: Set theme in localStorage
      localStorage.setItem('gido-theme', 'dark');

      // When
      const { result } = renderHook(() => useTheme());

      // Then
      expect(result.current.theme).toBe('dark');
    });
  });

  /**
   * AC-DARK-003: System Theme Detection
   * WHEN no saved theme exists
   * THEN system SHALL use OS prefers-color-scheme setting
   */
  describe('AC-DARK-003: System Theme Detection', () => {
    it('should use dark theme when system prefers dark mode', () => {
      // Given: System prefers dark mode
      mockMatchMedia.mockReturnValue({
        matches: true,
        media: '(prefers-color-scheme: dark)',
        onchange: null,
        addListener: vi.fn(),
        removeListener: vi.fn(),
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
        dispatchEvent: vi.fn(),
      });

      // When
      const { result } = renderHook(() => useTheme());

      // Then
      expect(result.current.theme).toBe('dark');
    });

    it('should use light theme when system prefers light mode', () => {
      // Given: System prefers light mode
      mockMatchMedia.mockReturnValue({
        matches: false,
        media: '(prefers-color-scheme: dark)',
        onchange: null,
        addListener: vi.fn(),
        removeListener: vi.fn(),
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
        dispatchEvent: vi.fn(),
      });

      // When
      const { result } = renderHook(() => useTheme());

      // Then
      expect(result.current.theme).toBe('light');
    });

    it('should prioritize saved theme over system preference', () => {
      // Given: System prefers light mode but saved theme is dark
      localStorage.setItem('gido-theme', 'dark');
      mockMatchMedia.mockReturnValue({
        matches: false,
        media: '(prefers-color-scheme: dark)',
        onchange: null,
        addListener: vi.fn(),
        removeListener: vi.fn(),
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
        dispatchEvent: vi.fn(),
      });

      // When
      const { result } = renderHook(() => useTheme());

      // Then
      expect(result.current.theme).toBe('dark');
    });
  });

  /**
   * HTML Class Application
   * WHEN theme changes
   * THEN system SHALL apply 'dark' class to document element
   */
  describe('HTML Class Application', () => {
    it('should add dark class when theme is dark', () => {
      // Given
      const { result } = renderHook(() => useTheme());

      // When
      act(() => {
        result.current.setTheme('dark');
      });

      // Then
      expect(document.documentElement.classList.contains('dark')).toBe(true);
    });

    it('should remove dark class when theme is light', () => {
      // Given
      const { result } = renderHook(() => useTheme());
      act(() => {
        result.current.setTheme('dark');
      });
      expect(document.documentElement.classList.contains('dark')).toBe(true);

      // When
      act(() => {
        result.current.setTheme('light');
      });

      // Then
      expect(document.documentElement.classList.contains('dark')).toBe(false);
    });
  });
});
