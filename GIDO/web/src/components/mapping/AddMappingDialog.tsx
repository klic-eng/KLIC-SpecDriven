// web/src/components/mapping/AddMappingDialog.tsx
import { useState, useMemo, useCallback, useRef, useEffect } from 'react';
import { useQuery } from '@tanstack/react-query';
import { useAddMapping } from '../../api/mapping';
import { useSpecs } from '../../hooks/useSpecs';
import { Search, ChevronDown, File, X, GripVertical } from 'lucide-react';

interface ScanResult {
  file: string;
  functions: string[];
}

interface AddMappingDialogProps {
  isOpen: boolean;
  onClose: () => void;
}

const MIN_WIDTH = 400;
const MAX_WIDTH = 900;
const DEFAULT_WIDTH = 560;

export function AddMappingDialog({ isOpen, onClose }: AddMappingDialogProps) {
  const [specId, setSpecId] = useState('');
  const [specDropdownOpen, setSpecDropdownOpen] = useState(false);
  const [file, setFile] = useState('');
  const [fileSearch, setFileSearch] = useState('');
  const [fileDropdownOpen, setFileDropdownOpen] = useState(false);
  const [rules, setRules] = useState('');

  // 드로어 크기 조절
  const [drawerWidth, setDrawerWidth] = useState(DEFAULT_WIDTH);
  const isDragging = useRef(false);
  const startX = useRef(0);
  const startWidth = useRef(DEFAULT_WIDTH);

  const addMapping = useAddMapping();
  const { data: specsData } = useSpecs();
  const specs = specsData?.specs || [];

  const { data: scanResults, isLoading: scanLoading } = useQuery<ScanResult[]>({
    queryKey: ['mapping', 'scan'],
    queryFn: async () => {
      const response = await fetch('/api/mapping/scan');
      if (!response.ok) throw new Error('Scan failed');
      return response.json();
    },
    enabled: isOpen,
    staleTime: 60000,
  });

  const filteredFiles = useMemo(() => {
    if (!scanResults) return [];
    if (!fileSearch) return scanResults;
    const lower = fileSearch.toLowerCase();
    return scanResults.filter(r => r.file.toLowerCase().includes(lower));
  }, [scanResults, fileSearch]);

  // 리사이즈 핸들러
  const onMouseDown = useCallback((e: React.MouseEvent) => {
    isDragging.current = true;
    startX.current = e.clientX;
    startWidth.current = drawerWidth;
    document.body.style.cursor = 'col-resize';
    document.body.style.userSelect = 'none';
  }, [drawerWidth]);

  useEffect(() => {
    const onMouseMove = (e: MouseEvent) => {
      if (!isDragging.current) return;
      const delta = startX.current - e.clientX;
      const newWidth = Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, startWidth.current + delta));
      setDrawerWidth(newWidth);
    };

    const onMouseUp = () => {
      if (!isDragging.current) return;
      isDragging.current = false;
      document.body.style.cursor = '';
      document.body.style.userSelect = '';
    };

    document.addEventListener('mousemove', onMouseMove);
    document.addEventListener('mouseup', onMouseUp);
    return () => {
      document.removeEventListener('mousemove', onMouseMove);
      document.removeEventListener('mouseup', onMouseUp);
    };
  }, []);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await addMapping.mutateAsync({
        spec_id: specId,
        file: file,
        rules: rules ? rules.split(',').map(r => r.trim()) : undefined,
      });
      setSpecId('');
      setFile('');
      setFileSearch('');
      setRules('');
      onClose();
    } catch {
      // addMapping.error로 UI에 표시됨
    }
  };

  const selectSpec = (id: string) => {
    setSpecId(id);
    setSpecDropdownOpen(false);
  };

  const selectFile = (path: string) => {
    setFile(path);
    setFileSearch('');
    setFileDropdownOpen(false);
  };

  if (!isOpen) return null;

  return (
    <>
      {/* 오버레이 */}
      <div
        className="fixed inset-0 bg-black/30 z-40 transition-opacity"
        onClick={onClose}
      />

      {/* 드로어 패널 */}
      <div
        className="fixed top-0 right-0 h-full z-50 flex transition-transform duration-75"
        style={{ width: drawerWidth }}
      >
        {/* 리사이즈 핸들 */}
        <div
          onMouseDown={onMouseDown}
          className="w-3 h-full cursor-col-resize flex items-center justify-center group hover:bg-blue-500/10 active:bg-blue-500/20 transition-colors flex-shrink-0"
        >
          <GripVertical className="w-3.5 h-3.5 text-gray-400 group-hover:text-blue-500 transition-colors" />
        </div>

        {/* 드로어 본문 */}
        <div className="flex-1 bg-white dark:bg-gray-800 border-l border-gray-200 dark:border-gray-700 shadow-2xl flex flex-col overflow-hidden">
          {/* 헤더 */}
          <div className="flex items-center justify-between px-5 py-4 border-b border-gray-200 dark:border-gray-700 flex-shrink-0">
            <h2 className="text-lg font-bold text-gray-900 dark:text-white">
              매핑 추가
            </h2>
            <button
              onClick={onClose}
              className="p-1 rounded-md text-gray-400 hover:text-gray-600 dark:hover:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700 transition-colors"
             aria-label="button">
              <X className="w-5 h-5" />
            </button>
          </div>

          {/* 본문 (스크롤) */}
          <form onSubmit={handleSubmit} className="flex-1 flex flex-col overflow-hidden">
            <div className="flex-1 overflow-y-auto px-5 py-4 space-y-5">
              {/* 스펙 선택 */}
              <div>
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1.5">
                  스펙 선택
                </label>
                <div className="relative">
                  <button
                    type="button"
                    onClick={() => setSpecDropdownOpen(!specDropdownOpen)}
                    className="w-full flex items-center justify-between px-3 py-2.5 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-white text-left"
                  >
                    {specId ? (
                      <span className="flex items-center gap-2 min-w-0">
                        <span className="font-mono text-sm text-blue-600 dark:text-blue-400 flex-shrink-0">{specId}</span>
                        <span className="text-gray-500 dark:text-gray-400 text-sm truncate">
                          {specs.find(s => s.id === specId)?.title || ''}
                        </span>
                      </span>
                    ) : (
                      <span className="text-gray-400">스펙을 선택하세요</span>
                    )}
                    <ChevronDown className="w-4 h-4 text-gray-400 flex-shrink-0 ml-2" />
                  </button>

                  {specDropdownOpen && (
                    <div className="absolute z-10 mt-1 w-full bg-white dark:bg-gray-700 border border-gray-200 dark:border-gray-600 rounded-lg shadow-lg max-h-60 overflow-y-auto">
                      {specs.length === 0 ? (
                        <div className="px-3 py-3 text-sm text-gray-500">등록된 스펙이 없습니다</div>
                      ) : (
                        specs.map(spec => (
                          <button
                            key={spec.id}
                            type="button"
                            onClick={() => selectSpec(spec.id)}
                            className={`w-full text-left px-3 py-2.5 hover:bg-blue-50 dark:hover:bg-blue-900/30 transition-colors ${
                              specId === spec.id ? 'bg-blue-50 dark:bg-blue-900/30' : ''
                            }`}
                          >
                            <div className="font-mono text-sm text-blue-600 dark:text-blue-400">{spec.id}</div>
                            <div className="text-sm text-gray-600 dark:text-gray-300 truncate">{spec.title}</div>
                          </button>
                        ))
                      )}
                    </div>
                  )}
                </div>
              </div>

              {/* 파일 경로 */}
              <div>
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1.5">
                  파일 경로
                </label>

                {file && (
                  <div className="flex items-center gap-2 mb-2 px-3 py-2.5 bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-700 rounded-lg">
                    <File className="w-4 h-4 text-blue-500 flex-shrink-0" />
                    <span className="font-mono text-sm text-blue-700 dark:text-blue-300 break-all">{file}</span>
                    <button
                      type="button"
                      onClick={() => setFile('')}
                      className="ml-auto text-blue-400 hover:text-blue-600 flex-shrink-0"
                    >
                      <X className="w-4 h-4" />
                    </button>
                  </div>
                )}

                <div className="relative">
                  <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-gray-400" />
                  <input
                    type="text"
                    value={fileSearch}
                    onChange={(e) => {
                      setFileSearch(e.target.value);
                      setFileDropdownOpen(true);
                    }}
                    onFocus={() => setFileDropdownOpen(true)}
                    placeholder="파일명으로 검색... (예: login, auth)"
                    className="w-full pl-9 pr-3 py-2.5 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-white text-sm"
                  />
                </div>

                {fileDropdownOpen && (
                  <div className="mt-1 bg-white dark:bg-gray-700 border border-gray-200 dark:border-gray-600 rounded-lg shadow-lg max-h-64 overflow-y-auto">
                    {scanLoading ? (
                      <div className="px-3 py-6 text-center text-sm text-gray-500">
                        <div className="animate-spin rounded-full h-5 w-5 border-t-2 border-b-2 border-blue-500 mx-auto mb-2" />
                        프로젝트 파일 스캔 중...
                      </div>
                    ) : filteredFiles.length === 0 ? (
                      <div className="px-3 py-3 text-sm text-gray-500">
                        {fileSearch ? '일치하는 파일이 없습니다' : '스캔된 파일이 없습니다'}
                      </div>
                    ) : (
                      filteredFiles.slice(0, 80).map(result => (
                        <button
                          key={result.file}
                          type="button"
                          onClick={() => selectFile(result.file)}
                          className="w-full text-left px-3 py-2 hover:bg-blue-50 dark:hover:bg-blue-900/30 transition-colors border-b border-gray-100 dark:border-gray-600/50 last:border-0"
                        >
                          <div className="flex items-start gap-2">
                            <File className="w-3.5 h-3.5 text-gray-400 flex-shrink-0 mt-0.5" />
                            <span className="font-mono text-sm text-gray-900 dark:text-gray-100 break-all">
                              {result.file}
                            </span>
                          </div>
                          {result.functions.length > 0 && (
                            <div className="ml-6 mt-0.5 text-xs text-gray-400 truncate">
                              {result.functions.slice(0, 4).join(', ')}
                              {result.functions.length > 4 && ` 외 ${result.functions.length - 4}개`}
                            </div>
                          )}
                        </button>
                      ))
                    )}
                    {filteredFiles.length > 80 && (
                      <div className="px-3 py-2 text-xs text-gray-400 text-center border-t border-gray-100 dark:border-gray-600">
                        검색어를 입력해 결과를 좁혀주세요 ({filteredFiles.length}개 파일)
                      </div>
                    )}
                  </div>
                )}
              </div>

              {/* 품질 규칙 */}
              <div>
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1.5">
                  품질 규칙 (쉼표로 구분, 선택사항)
                </label>
                <input
                  type="text"
                  value={rules}
                  onChange={(e) => setRules(e.target.value)}
                  placeholder="no-hardcoded-secrets, max-complexity:10"
                  className="w-full px-3 py-2.5 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-white text-sm"
                />
              </div>
            </div>

            {/* 하단 버튼 (고정) */}
            <div className="px-5 py-4 border-t border-gray-200 dark:border-gray-700 flex justify-end gap-3 flex-shrink-0 bg-gray-50 dark:bg-gray-800/50">
              <button
                type="button"
                onClick={onClose}
                className="px-4 py-2 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-700 rounded-lg transition-colors"
               aria-label="button">
                취소
              </button>
              <button
                type="submit"
                className="px-5 py-2 bg-blue-500 text-white hover:bg-blue-600 rounded-lg disabled:opacity-50 transition-colors"
                disabled={addMapping.isPending || !specId || !file}
               aria-label="button">
                {addMapping.isPending ? '추가 중...' : '매핑 추가'}
              </button>
            </div>
          </form>
        </div>
      </div>
    </>
  );
}
