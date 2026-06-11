import { useState } from 'react';
import { FileText, ChevronDown, ChevronRight, Check, Plus } from 'lucide-react';
import type { FileEvent } from '../../types/llm';

interface Props {
  files: FileEvent[];
}

export function FilePreview({ files }: Props) {
  const [expanded, setExpanded] = useState<string | null>(null);

  if (files.length === 0) {
    return null;
  }

  return (
    <div className="bg-white dark:bg-gray-800  border border-gray-200 dark:border-gray-700">
      <div className="px-4 py-2 border-b border-gray-200 dark:border-gray-700">
        <h3 className="text-sm font-medium text-gray-700 dark:text-gray-300">
          생성된 파일 ({files.length})
        </h3>
      </div>
      <div className="divide-y divide-gray-200 dark:divide-gray-700">
        {files.map((file, index) => (
          <FileItem
            key={`${file.path}-${index}`}
            file={file}
            isExpanded={expanded === file.path}
            onToggle={() =>
              setExpanded(expanded === file.path ? null : file.path)
            }
          />
        ))}
      </div>
    </div>
  );
}

function FileItem({
  file,
  isExpanded,
  onToggle,
}: {
  file: FileEvent;
  isExpanded: boolean;
  onToggle: () => void;
}) {
  const ActionIcon = file.action === 'create' ? Plus : Check;
  const actionColor =
    file.action === 'create'
      ? ''
      : '';

  return (
    <div>
      <button
        onClick={onToggle}
        className="w-full flex items-center gap-3 px-4 py-2 hover:bg-gray-50 dark:hover:bg-gray-700 transition-colors focus-visible:ring-2 focus-visible:ring-offset-1"
        aria-label={`${file.path} 미리보기 ${isExpanded ? '접기' : '펼치기'}`}
      >
        {isExpanded ? (
          <ChevronDown className="w-4 h-4 text-gray-400" />
        ) : (
          <ChevronRight className="w-4 h-4 text-gray-400" />
        )}
        <FileText className="w-4 h-4 text-gray-400" />
        <span className="flex-1 text-left text-sm text-gray-700 dark:text-gray-300 truncate">
          {file.path}
        </span>
        <ActionIcon className={`w-4 h-4 ${actionColor}`} />
        <span className={`text-xs ${actionColor}`}>
          {file.action === 'create' ? 'created' : 'updated'}
        </span>
      </button>
      {isExpanded && (
        <div className="px-4 py-2 bg-gray-50 dark:bg-gray-900">
          <pre className="text-xs text-gray-600 dark:text-gray-400 overflow-x-auto whitespace-pre-wrap">
            {file.content}
          </pre>
        </div>
      )}
    </div>
  );
}
