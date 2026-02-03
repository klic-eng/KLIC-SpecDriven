import React from 'react';

interface HeaderProps {
  title: string;
  onBack?: () => void;
  rightAction?: React.ReactNode;
}

export function Header({ title, onBack, rightAction }: HeaderProps) {
  return (
    <header className="sticky top-0 z-50 bg-white/80 backdrop-blur-lg border-b border-gray-100">
      <div className="flex items-center justify-between h-14 px-4">
        {/* Left: Back Button */}
        <div className="w-10">
          {onBack && (
            <button
              onClick={onBack}
              className="
                w-10 h-10
                flex items-center justify-center
                -ml-2
                rounded-full
                hover:bg-gray-100
                active:bg-gray-200
                transition-colors duration-200
              "
            >
              <svg
                className="w-6 h-6 text-gray-700"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M15 19l-7-7 7-7"
                />
              </svg>
            </button>
          )}
        </div>

        {/* Center: Title */}
        <h1 className="text-lg font-semibold text-gray-900">
          {title}
        </h1>

        {/* Right: Action */}
        <div className="w-10 flex justify-end">
          {rightAction}
        </div>
      </div>
    </header>
  );
}
