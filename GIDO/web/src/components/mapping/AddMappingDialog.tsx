// web/src/components/mapping/AddMappingDialog.tsx
import { useState } from 'react';
import { useAddMapping } from '../../api/mapping';

interface AddMappingDialogProps {
  isOpen: boolean;
  onClose: () => void;
}

export function AddMappingDialog({ isOpen, onClose }: AddMappingDialogProps) {
  const [specId, setSpecId] = useState('');
  const [file, setFile] = useState('');
  const [rules, setRules] = useState('');

  const addMapping = useAddMapping();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    await addMapping.mutateAsync({
      spec_id: specId,
      file: file,
      rules: rules ? rules.split(',').map(r => r.trim()) : undefined,
    });

    setSpecId('');
    setFile('');
    setRules('');
    onClose();
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50">
      <div className="bg-white dark:bg-gray-800 rounded-lg p-6 w-full max-w-md">
        <h2 className="text-xl font-bold mb-4 text-gray-900 dark:text-white">
          Add Mapping
        </h2>

        <form onSubmit={handleSubmit}>
          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Spec ID
              </label>
              <input
                type="text"
                value={specId}
                onChange={(e) => setSpecId(e.target.value)}
                placeholder="G-SFR-AUTH-001"
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
                required
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                File Path
              </label>
              <input
                type="text"
                value={file}
                onChange={(e) => setFile(e.target.value)}
                placeholder="src/auth/login.rs"
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
                required
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Quality Rules (comma-separated)
              </label>
              <input
                type="text"
                value={rules}
                onChange={(e) => setRules(e.target.value)}
                placeholder="no-hardcoded-secrets, max-complexity:10"
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 text-gray-900 dark:text-white"
              />
            </div>
          </div>

          <div className="mt-6 flex justify-end gap-3">
            <button
              type="button"
              onClick={onClose}
              className="px-4 py-2 text-gray-700 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-md"
            >
              Cancel
            </button>
            <button
              type="submit"
              className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700"
              disabled={addMapping.isPending}
            >
              {addMapping.isPending ? 'Adding...' : 'Add Mapping'}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
