// web/src/pages/MappingPage.tsx
import { useState } from 'react';
import { MappingTable } from '../components/mapping/MappingTable';
import { AddMappingDialog } from '../components/mapping/AddMappingDialog';

export function MappingPage() {
  const [isDialogOpen, setIsDialogOpen] = useState(false);

  return (
    <div className="container mx-auto px-4 py-8">
      <div className="mb-6 flex justify-between items-center">
        <div>
          <h1 className="text-3xl font-bold text-gray-900 dark:text-white">
            Spec-to-Code Mappings
          </h1>
          <p className="mt-2 text-gray-600 dark:text-gray-400">
            Manage explicit mappings between specifications and code files
          </p>
        </div>

        <button
          onClick={() => setIsDialogOpen(true)}
          className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 flex items-center gap-2"
        >
          <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
          </svg>
          Add Mapping
        </button>
      </div>

      <div className="bg-white dark:bg-gray-800 rounded-lg shadow">
        <MappingTable />
      </div>

      <AddMappingDialog
        isOpen={isDialogOpen}
        onClose={() => setIsDialogOpen(false)}
      />
    </div>
  );
}
