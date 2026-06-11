import { useState } from 'react';
import {
  FileText, Layers, FolderOpen, Eye,
  Plus, Trash2, Pencil, X, Save,
} from 'lucide-react';
import { Header } from '../components/layout/Header';
import {
  useFdePrototypes, useFdeBrief,
  useCreatePrototype, useDeletePrototype, useRenamePrototype,
  useSaveBrief, useDeleteBrief, useDeleteVariant,
} from '../hooks/useFde';
import { MarkdownRenderer } from '../components/common/MarkdownRenderer';
import type { FdePrototype } from '../api/fde';
import clsx from 'clsx';

type PendingDelete =
  | { kind: 'prototype'; label: string; detail?: string }
  | { kind: 'variant'; label: string }
  | { kind: 'brief'; label: string }
  | null;

const PENDING_DELETE_KIND_LABEL = {
  prototype: '프로토타입',
  variant: '포트폴리오',
  brief: '브리프',
} as const;

export function FdePage() {
  const { data, isLoading, error } = useFdePrototypes();
  const [selectedBrief, setSelectedBrief] = useState<{ name: string; brief: string } | null>(null);
  const [showCreate, setShowCreate] = useState(false);

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="FDE 프로토타입" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="h-full">
        <Header title="FDE 프로토타입" />
        <div className="flex items-center justify-center h-96">
          프로토타입 목록을 불러올 수 없습니다
        </div>
      </div>
    );
  }

  return (
    <div className="h-full overflow-y-auto">
      <Header title="FDE 프로토타입" />
      <div className="p-6 space-y-6">
        {/* 요약 카드 */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <SummaryCard
            icon={<FolderOpen className="w-5 h-5" />}
            label="프로토타입"
            value={data.total}
            color="amber"
          />
          <SummaryCard
            icon={<Layers className="w-5 h-5" />}
            label="포트폴리오"
            value={data.prototypes.reduce((s, p) => s + p.variant_count, 0)}
            color="blue"
          />
          <SummaryCard
            icon={<FileText className="w-5 h-5" />}
            label="디자인 브리프"
            value={data.prototypes.reduce((s, p) => s + p.brief_count, 0)}
            color="green"
          />
        </div>

        {/* 생성 버튼 */}
        <div className="flex justify-end">
          <button
            onClick={() => setShowCreate(true)}
            className="flex items-center gap-3 px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white font-medium transition-colors"
          >
            <Plus className="w-4 h-4" />
            새 프로토타입
          </button>
        </div>

        {/* 생성 모달 */}
        {showCreate && <CreateModal onClose={() => setShowCreate(false)} />}

        {/* 프로토타입 카드 그리드 */}
        {data.prototypes.length === 0 ? (
          <div className="text-center py-16 text-gray-500 dark:text-gray-400">
            <FolderOpen className="w-12 h-12 mx-auto mb-4 opacity-50" />
            <p className="text-lg font-medium mb-2">프로토타입이 없습니다</p>
            <p className="text-sm">
              위의 <strong>새 프로토타입</strong> 버튼 또는{' '}
              <code className="px-2 py-1 rounded bg-gray-100 dark:bg-gray-700">/gido:fde:brainstorm</code>
              으로 시작하세요
            </p>
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
            {data.prototypes.map((proto) => (
              <PrototypeCard
                key={proto.name}
                proto={proto}
                onViewBrief={(brief) => setSelectedBrief({ name: proto.name, brief })}
              />
            ))}
          </div>
        )}

        {/* BRIEF 모달 */}
        {selectedBrief && (
          <BriefModal
            name={selectedBrief.name}
            brief={selectedBrief.brief}
            onClose={() => setSelectedBrief(null)}
          />
        )}
      </div>
    </div>
  );
}

/* ─── 요약 카드 ─── */

function SummaryCard({ icon, label, value, color }: {
  icon: React.ReactNode;
  label: string;
  value: number;
  color: 'amber' | 'blue' | 'green';
}) {
  const bg: Record<string, string> = {
    amber: 'bg-amber-50 dark:bg-amber-900/30 text-amber-600 dark:text-amber-400',
    blue: 'bg-blue-50 dark:bg-blue-900/30 text-blue-600 dark:text-blue-400',
    green: 'bg-green-50 dark:bg-green-900/30 text-green-600 dark:text-green-400',
  };
  return (
    <div className="p-5 border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
      <div className="flex items-center gap-3 mb-1">
        <div className={clsx('p-2 ', bg[color])}>{icon}</div>
        <span className="text-sm text-gray-500 dark:text-gray-400">{label}</span>
      </div>
      <div className="text-2xl font-bold text-gray-900 dark:text-white">{value}</div>
    </div>
  );
}

/* ─── 생성 모달 ─── */

function CreateModal({ onClose }: { onClose: () => void }) {
  const [name, setName] = useState('');
  const [briefContent, setBriefContent] = useState('');
  const create = useCreatePrototype();

  const handleSubmit = () => {
    const trimmed = name.trim();
    if (!trimmed) return;
    create.mutate(
      { name: trimmed, briefContent: briefContent.trim() || undefined },
      { onSuccess: onClose },
    );
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50" onClick={onClose}>
      <div
        className="bg-white dark:bg-gray-800 w-full max-w-lg flex flex-col mx-4"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-6 py-4 border-b border-gray-200 dark:border-gray-700">
          <h2 className="font-bold text-lg text-gray-900 dark:text-white">새 프로토타입 생성</h2>
          <button onClick={onClose} className="p-3 hover:bg-gray-100 dark:hover:bg-gray-700 text-gray-500 focus-visible:ring-2 focus-visible:ring-offset-1" aria-label="button">
            <X className="w-5 h-5" />
          </button>
        </div>
        <div className="p-6 space-y-4">
          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
              프로토타입 이름 <span className="text-red-500">*</span>
            </label>
            <input
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="예: my-dashboard"
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:border-blue-500 focus:border-transparent"
              autoFocus
            />
            <p className="mt-1 text-xs text-gray-400">영문 소문자, 숫자, 하이픈만 권장</p>
          </div>
          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
              초기 Design Brief (선택)
            </label>
            <textarea
              value={briefContent}
              onChange={(e) => setBriefContent(e.target.value)}
              rows={6}
              placeholder="# Design Brief&#10;&#10;프로토타입 설명을 마크다운으로 작성하세요..."
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:border-blue-500 focus:border-transparent font-mono text-sm"
            />
          </div>
          {create.isError && (
            <p className="text-sm">
              생성 실패: 이름이 중복되거나 잘못되었습니다
            </p>
          )}
        </div>
        <div className="flex justify-end gap-3 px-6 py-4 border-t border-gray-200 dark:border-gray-700">
          <button
            onClick={onClose}
            className="px-4 py-2 text-gray-600 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700 focus-visible:ring-2 focus-visible:ring-offset-1"
           aria-label="button">
            취소
          </button>
          <button
            onClick={handleSubmit}
            disabled={!name.trim() || create.isPending}
            className="flex items-center gap-3 px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed text-white font-medium focus-visible:ring-2 focus-visible:ring-offset-1"
           aria-label="button">
            {create.isPending ? '생성 중...' : '생성'}
          </button>
        </div>
      </div>
    </div>
  );
}

/* ─── 리치 프로토타입 카드 ─── */

function PrototypeCard({
  proto,
  onViewBrief,
}: {
  proto: FdePrototype;
  onViewBrief: (brief: string) => void;
}) {
  const hasVariants = proto.variant_count > 0;
  const [renaming, setRenaming] = useState(false);
  const [newName, setNewName] = useState(proto.name);
  const [pendingDelete, setPendingDelete] = useState<PendingDelete>(null);
  const deleteProto = useDeletePrototype();
  const rename = useRenamePrototype();
  const deleteBrief = useDeleteBrief();
  const deleteVariant = useDeleteVariant();

  const handleRename = () => {
    const trimmed = newName.trim();
    if (!trimmed || trimmed === proto.name) {
      setRenaming(false);
      return;
    }
    rename.mutate({ name: proto.name, newName: trimmed }, { onSuccess: () => setRenaming(false) });
  };

  const handleDelete = () => {
    setPendingDelete({
      kind: 'prototype',
      label: proto.name,
      detail: proto.variant_count > 0 ? `포트폴리오 ${proto.variant_count}개 포함` : undefined,
    });
  };

  const confirmDelete = () => {
    if (!pendingDelete) return;
    if (pendingDelete.kind === 'prototype') {
      deleteProto.mutate(proto.name);
    } else if (pendingDelete.kind === 'variant') {
      deleteVariant.mutate({ name: proto.name, variant: pendingDelete.label });
    } else {
      deleteBrief.mutate({ name: proto.name, brief: pendingDelete.label });
    }
    setPendingDelete(null);
  };
  const pendingDeleteTypeLabel = pendingDelete ? PENDING_DELETE_KIND_LABEL[pendingDelete.kind] : '';

  return (
    <div
      data-testid={`fde-prototype-card-${proto.name}`}
      className="border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 flex flex-col"
    >
      {/* 헤더: 이름 + 액션 */}
      <div className="flex items-center justify-between px-4 py-3 border-b border-gray-100 dark:border-gray-700/50">
        {renaming ? (
          <div className="flex items-center gap-2 flex-1 min-w-0">
            <input
              type="text"
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') handleRename();
                if (e.key === 'Escape') setRenaming(false);
              }}
              className="px-2 py-1 rounded border bg-white dark:bg-gray-700 text-gray-900 dark:text-white text-sm focus:ring-2 focus:outline-none flex-1 min-w-0"
              autoFocus
            />
            <button onClick={handleRename} className="p-1.5 text-green-600 hover:bg-green-50 dark:hover:bg-green-900/20 rounded" aria-label="저장">
              <Save className="w-4 h-4" />
            </button>
            <button onClick={() => setRenaming(false)} className="p-1.5 text-gray-400 hover:text-gray-600 rounded" aria-label="취소">
              <X className="w-4 h-4" />
            </button>
          </div>
        ) : (
          <h3 className="font-semibold text-gray-900 dark:text-white truncate pr-2">{proto.name}</h3>
        )}
        {!renaming && (
          <div className="flex items-center gap-1 flex-shrink-0">
            <button
              onClick={() => { setRenaming(true); setNewName(proto.name); }}
              className="p-1.5 text-gray-400 hover:text-gray-600 dark:hover:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700 rounded transition-colors"
              title="이름 변경"
            >
              <Pencil className="w-3.5 h-3.5" />
            </button>
            <button
              onClick={handleDelete}
              aria-label={`${proto.name} 프로토타입 삭제`}
              className="p-1.5 text-gray-400 hover:text-red-500 dark:hover:text-red-400 hover:bg-red-50 dark:hover:bg-red-900/20 rounded transition-colors"
              title="삭제"
            >
              <Trash2 className="w-3.5 h-3.5" />
            </button>
          </div>
        )}
      </div>

      {pendingDelete && (
        <div
          role="alert"
          data-testid="fde-delete-confirmation"
          className="mx-4 mt-3 border border-red-200 bg-red-50 px-3 py-2 text-sm text-red-700 dark:border-red-900/50 dark:bg-red-900/20 dark:text-red-300"
        >
          <p>
            <strong>{pendingDelete.label}</strong> {pendingDeleteTypeLabel}를 삭제하시겠습니까?
          </p>
          {pendingDelete.detail && <p className="mt-1 text-xs">{pendingDelete.detail}</p>}
          <div className="mt-2 flex gap-2">
            <button
              type="button"
              onClick={confirmDelete}
              className="border border-red-300 px-2 py-1 text-xs font-semibold text-red-700 dark:border-red-800 dark:text-red-300"
            >
              삭제 확인
            </button>
            <button
              type="button"
              onClick={() => setPendingDelete(null)}
              className="border border-gray-300 px-2 py-1 text-xs text-gray-700 dark:border-gray-600 dark:text-gray-300"
            >
              취소
            </button>
          </div>
        </div>
      )}

      {/* 포트폴리오 섹션 */}
      {proto.variants.length > 0 && (
        <div className="px-4 py-3 border-b border-gray-100 dark:border-gray-700/50">
          <h4 className="text-xs font-medium text-gray-400 dark:text-gray-500 uppercase tracking-wide mb-2">
            포트폴리오 ({proto.variant_count})
          </h4>
          <div className="space-y-1">
            {proto.variants.map((v) => (
              <div
                key={v.id}
                className="flex items-center justify-between px-2.5 py-1.5 rounded-lg bg-gray-50 dark:bg-gray-700/30 group"
              >
                <div className="flex items-center gap-2 min-w-0">
                  <Layers className="w-3.5 h-3.5 text-blue-500 flex-shrink-0" />
                  <span className="text-sm text-gray-700 dark:text-gray-300 truncate">{v.id}</span>
                </div>
                <div className="flex items-center gap-0.5 flex-shrink-0">
                  {v.preview_url && (
                    <button
                      onClick={() => window.open(v.preview_url, '_blank', 'noopener,noreferrer')}
                      className="flex items-center gap-1 px-1.5 py-1 text-xs text-blue-500 dark:text-blue-400 hover:bg-blue-50 dark:hover:bg-blue-900/20 rounded transition-colors"
                    >
                      <Eye className="w-3 h-3" />
                      <span className="hidden sm:inline">미리보기</span>
                    </button>
                  )}
                  <button
                    onClick={() => setPendingDelete({ kind: 'variant', label: v.id })}
                    aria-label={`${v.id} 포트폴리오 삭제`}
                    className="p-1 text-gray-300 hover:text-red-500 dark:hover:text-red-400 opacity-0 group-hover:opacity-100 transition-all"
                    title="삭제"
                  >
                    <Trash2 className="w-3 h-3" />
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* 브리프 섹션 */}
      {proto.briefs.length > 0 && (
        <div className="px-4 py-3">
          <h4 className="text-xs font-medium text-gray-400 dark:text-gray-500 uppercase tracking-wide mb-2">
            브리프 ({proto.brief_count})
          </h4>
          <div className="space-y-1">
            {proto.briefs.map((brief) => (
              <div
                key={brief}
                className="flex items-center justify-between px-2.5 py-1.5 rounded bg-gray-50 dark:bg-gray-700/30 group"
              >
                <button
                  onClick={() => onViewBrief(brief)}
                  className="flex items-center gap-2 min-w-0 text-left hover:text-blue-600 dark:hover:text-blue-400 transition-colors"
                >
                  <FileText className="w-3.5 h-3.5 text-green-500 flex-shrink-0" />
                  <span className="text-sm text-gray-700 dark:text-gray-300 truncate">{brief}</span>
                </button>
                <button
                  onClick={() => setPendingDelete({ kind: 'brief', label: brief })}
                  aria-label={`${brief} 브리프 삭제`}
                  className="p-1 text-gray-300 hover:text-red-500 dark:hover:text-red-400 opacity-0 group-hover:opacity-100 transition-all"
                  title="삭제"
                >
                  <Trash2 className="w-3 h-3" />
                </button>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* 하단 상태 뱃지 */}
      <div className="px-4 py-2 flex justify-end">
        <span
          className={clsx(
            'px-2 py-0.5 text-xs font-medium rounded',
            hasVariants
              ? 'bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400'
              : 'bg-gray-100 text-gray-500 dark:bg-gray-700 dark:text-gray-400',
          )}
        >
          {hasVariants ? '준비됨' : '브리프만'}
        </span>
      </div>
    </div>
  );
}

/* ─── BRIEF 모달 (조회 + 편집) ─── */

function BriefModal({ name, brief, onClose }: { name: string; brief: string; onClose: () => void }) {
  const { data, isLoading } = useFdeBrief(name, brief);
  const save = useSaveBrief();
  const [editing, setEditing] = useState(false);
  const [editContent, setEditContent] = useState('');

  const startEdit = () => {
    setEditContent(data?.content ?? '');
    setEditing(true);
  };

  const handleSave = () => {
    save.mutate(
      { name, brief, content: editContent },
      { onSuccess: () => setEditing(false) },
    );
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50" onClick={onClose}>
      <div
        className="bg-white dark:bg-gray-800 w-full max-w-4xl max-h-[85vh] flex flex-col mx-4"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center justify-between px-6 py-4 border-b border-gray-200 dark:border-gray-700">
          <div>
            <h2 className="font-bold text-lg text-gray-900 dark:text-white">{name}</h2>
            <p className="text-sm text-gray-500 dark:text-gray-400">{brief}</p>
          </div>
          <div className="flex items-center gap-2">
            {!editing && data?.content && (
              <button
                onClick={startEdit}
                className="flex items-center gap-3 px-3 py-1.5 text-sm text-gray-600 dark:text-gray-400 hover:bg-gray-100 dark:hover:bg-gray-800/20 transition-colors"
               aria-label="button">
                <Pencil className="w-4 h-4" />
                편집
              </button>
            )}
            <button
              onClick={onClose}
              className="p-3 hover:bg-gray-100 dark:hover:bg-gray-700 text-gray-500"
             aria-label="button">
              <X className="w-5 h-5" />
            </button>
          </div>
        </div>
        <div className="flex-1 overflow-y-auto p-6">
          {isLoading ? (
            <div className="flex items-center justify-center h-48">
              <div className="animate-spin h-8 w-8 border-t-2 border-b-2 border-blue-500" />
            </div>
          ) : editing ? (
            <div className="space-y-3">
              <textarea
                value={editContent}
                onChange={(e) => setEditContent(e.target.value)}
                rows={20}
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:border-blue-500 focus:border-transparent font-mono text-sm"
              />
              <div className="flex justify-end gap-2">
                <button
                  onClick={() => setEditing(false)}
                  className="px-4 py-2 text-gray-600 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700"
                >
                  취소
                </button>
                <button
                  onClick={handleSave}
                  disabled={save.isPending}
                  className="flex items-center gap-3 px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:opacity-50 text-white font-medium"
                 aria-label="button">
                  <Save className="w-4 h-4" />
                  {save.isPending ? '저장 중...' : '저장'}
                </button>
              </div>
              {save.isError && (
                <p className="text-sm">저장에 실패했습니다</p>
              )}
            </div>
          ) : data?.content ? (
            <div className="prose dark:prose-invert max-w-none">
              <MarkdownRenderer content={data.content} compact />
            </div>
          ) : (
            <p className="text-gray-500 dark:text-gray-400">내용을 불러올 수 없습니다</p>
          )}
        </div>
      </div>
    </div>
  );
}
