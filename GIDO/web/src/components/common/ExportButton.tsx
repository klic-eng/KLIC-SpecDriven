import { useState } from 'react';
import { Download, FileText, Code, Table, FileCode, FileImage } from 'lucide-react';
import { fetchExport, downloadExport } from '../../api/export';
import type { ExportFormat } from '../../types/export';
import clsx from 'clsx';

interface ExportButtonProps {
  specId: string;
}

const exportOptions: { format: ExportFormat; label: string; icon: typeof FileText }[] = [
  { format: 'pdf', label: 'PDF', icon: FileImage },
  { format: 'html', label: 'HTML', icon: FileCode },
  { format: 'json', label: 'JSON', icon: Code },
  { format: 'csv', label: 'CSV', icon: Table },
  { format: 'markdown', label: 'Markdown', icon: FileText },
];

export function ExportButton({ specId }: ExportButtonProps) {
  const [isOpen, setIsOpen] = useState(false);
  const [isExporting, setIsExporting] = useState(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  const handleExport = async (format: ExportFormat) => {
    setIsExporting(true);
    setErrorMessage(null);
    try {
      if (format === 'pdf') {
        // PDF 내보내기: HTML을 먼저 가져와서 PDF로 변환
        const response = await fetchExport(specId, 'html');
        const html2pdf = (await import('html2pdf.js')).default;

        // HTML 콘텐츠를 임시 컨테이너에 렌더링
        const container = document.createElement('div');
        container.innerHTML = response.content;
        container.style.padding = '20px';
        container.style.fontFamily = 'Arial, sans-serif';
        document.body.appendChild(container);

        // PDF 생성 및 다운로드
        await html2pdf()
          .set({
            margin: 10,
            filename: `${specId}-spec.pdf`,
            image: { type: 'jpeg', quality: 0.98 },
            html2canvas: { scale: 2 },
            jsPDF: { unit: 'mm', format: 'a4', orientation: 'portrait' }
          })
          .from(container)
          .save();

        // 임시 컨테이너 제거
        document.body.removeChild(container);
      } else {
        const response = await fetchExport(specId, format);
        downloadExport(response);
      }
    } catch (error) {
      console.error('Export failed:', error);
      setErrorMessage(error instanceof Error ? `내보내기에 실패했습니다: ${error.message}` : '내보내기에 실패했습니다');
    } finally {
      setIsExporting(false);
      setIsOpen(false);
    }
  };

  return (
    <div className="relative">
      <button aria-label="내보내기"
        onClick={() => {
          setErrorMessage(null);
          setIsOpen(!isOpen);
        }}
        disabled={isExporting}
        className={clsx(
          'inline-flex items-center gap-2 px-3 py-1.5 text-sm  transition-colors',
          isExporting
            ? 'bg-gray-300 dark:bg-gray-600 text-gray-500 cursor-not-allowed'
            : ' text-white hover:'
        )}
      >
        {isExporting ? (
          <div className="animate-spin  h-4 w-4 border-t-2 border-b-2 border-white" />
        ) : (
          <Download className="w-4 h-4" />
        )}
        내보내기
      </button>

      {isOpen && (
        <>
          {/* 배경 클릭 시 닫기 */}
          <div
            className="fixed inset-0 z-10"
            onClick={() => setIsOpen(false)}
          />

          {/* 드롭다운 메뉴 */}
          <div className="absolute right-0 mt-2 w-40 bg-white dark:bg-gray-800   border border-gray-200 dark:border-gray-700 py-1 z-20">
            {exportOptions.map(({ format, label, icon: Icon }) => (
              <button key={format} aria-label={`${label}로 내보내기`}
                onClick={() => handleExport(format)}
                className="w-full flex items-center gap-2 px-4 py-2 text-sm text-gray-700 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700 transition-colors"
              >
                <Icon className="w-4 h-4" />
                {label}
              </button>
            ))}
          </div>
        </>
      )}

      {errorMessage && (
        <div
          role="alert"
          className="absolute right-0 z-20 mt-2 w-64 rounded border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-700 dark:border-red-800 dark:bg-red-950 dark:text-red-200"
        >
          {errorMessage}
        </div>
      )}
    </div>
  );
}
