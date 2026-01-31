import type { CommandInfo } from '../../types/llm';

interface Props {
  commands: CommandInfo[];
  value: string;
  onChange: (command: string) => void;
  disabled?: boolean;
}

export function CommandSelector({ commands, value, onChange, disabled }: Props) {
  return (
    <div className="space-y-2">
      <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
        명령어 선택
      </label>
      <div className="space-y-1 max-h-64 overflow-y-auto">
        {commands.map((cmd) => (
          <button
            key={cmd.name}
            onClick={() => onChange(cmd.name)}
            disabled={disabled}
            className={`w-full text-left px-3 py-2 rounded-lg transition-colors ${
              value === cmd.name
                ? 'bg-blue-500 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
            } ${disabled ? 'opacity-50 cursor-not-allowed' : ''}`}
          >
            <div className="font-medium">{cmd.name}</div>
            <div className="text-xs opacity-75 truncate">{cmd.description}</div>
          </button>
        ))}
      </div>
    </div>
  );
}
