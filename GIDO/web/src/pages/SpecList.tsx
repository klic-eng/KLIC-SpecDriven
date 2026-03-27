import { useState } from 'react';
import { Plus } from 'lucide-react';
import { Header } from '../components/layout/Header';
import { SpecTable } from '../components/specs/SpecTable';
import { SpecCreateModal } from '../components/specs/SpecCreateModal';
import { DeleteConfirmModal } from '../components/common/DeleteConfirmModal';
import { useSpecs } from '../hooks/useSpecs';
import { useDeleteSpec } from '../hooks/useSpecMutation';

export function SpecList() {
  const { data, isLoading, error } = useSpecs();
  const [isCreateOpen, setIsCreateOpen] = useState(false);
  const [deleteTarget, setDeleteTarget] = useState<{ id: string; title: string } | null>(null);

  const deleteMutation = useDeleteSpec();

  const handleDelete = async () => {
    if (!deleteTarget) return;
    try {
      await deleteMutation.mutateAsync(deleteTarget.id);
      setDeleteTarget(null);
    } catch {
      // 에러는 mutation에서 처리
    }
  };

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="스펙 목록" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin  h-12 w-12 border-t-2 border-b-2 " />
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="h-full">
        <Header title="스펙 목록" />
        <div className="flex items-center justify-center h-96 ">
          스펙을 불러올 수 없습니다
        </div>
      </div>
    );
  }

  return (
    <div className="h-full">
      <Header title="스펙 목록" />

      <div className="p-6">
        <h1 className="text-5xl font-bold text-gray-900 dark:text-gray-100 mb-6">스펙 목록</h1>
        <div className="bg-white dark:bg-gray-800  border border-gray-200 dark:border-gray-700">
          <div className="p-4 border-b border-gray-200 dark:border-gray-700 flex items-center justify-between">
            <h2 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
              전체 스펙 ({data.total}개)
            </h2>
            <button aria-label="새 스펙 생성"
              onClick={() => setIsCreateOpen(true)}
              className="px-4 py-2  hover: text-white text-sm font-medium  flex items-center gap-2 transition-colors"
            >
              <Plus className="w-4 h-4" />
              새 스펙
            </button>
          </div>
          <SpecTable
            specs={data.specs}
            onDelete={(id, title) => setDeleteTarget({ id, title })}
          />
        </div>
      </div>

      {/* 생성 모달 */}
      <SpecCreateModal
        isOpen={isCreateOpen}
        onClose={() => setIsCreateOpen(false)}
      />

      {/* 삭제 확인 모달 */}
      <DeleteConfirmModal
        isOpen={deleteTarget !== null}
        title="스펙 삭제"
        message="정말 이 스펙을 삭제하시겠습니까? 관련된 모든 파일(requirements.md, design.md, tasks.md)이 함께 삭제됩니다."
        itemName={deleteTarget?.title}
        onConfirm={handleDelete}
        onCancel={() => setDeleteTarget(null)}
        isDeleting={deleteMutation.isPending}
      />
    </div>
  );
}
