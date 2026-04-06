import type { SessionSummary } from '../../api/muse';
import { Calendar, CheckCircle, BookOpen } from 'lucide-react';

interface SessionCardProps {
  session: SessionSummary;
}

export function SessionCard({ session }: SessionCardProps) {
  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <div className="flex items-center gap-2 mb-3">
        <Calendar className="w-4 h-4 text-gray-500" />
        <span className="font-medium text-gray-900 dark:text-gray-100">
          {new Date(session.date).toLocaleDateString('ko-KR', {
            year: 'numeric',
            month: 'long',
            day: 'numeric',
          })}
        </span>
      </div>

      {session.tasks.length > 0 && (
        <div className="mb-2">
          <div className="flex items-center gap-1 text-sm text-gray-600 dark:text-gray-400 mb-1">
            <CheckCircle className="w-3 h-3" />
            <span>Tasks</span>
          </div>
          <ul className="text-sm text-gray-700 dark:text-gray-300 list-disc list-inside">
            {session.tasks.map((task, i) => (
              <li key={i}>{task}</li>
            ))}
          </ul>
        </div>
      )}

      {session.problems_solved.length > 0 && (
        <div className="mb-2">
          <div className="flex items-center gap-1 text-sm text-green-600 dark:text-green-400 mb-1">
            <CheckCircle className="w-3 h-3" />
            <span>Problems Solved</span>
          </div>
          <ul className="text-sm text-gray-700 dark:text-gray-300 list-disc list-inside">
            {session.problems_solved.map((problem, i) => (
              <li key={i}>{problem}</li>
            ))}
          </ul>
        </div>
      )}

      {session.learnings.length > 0 && (
        <div>
          <div className="flex items-center gap-1 text-sm text-blue-600 dark:text-blue-400 mb-1">
            <BookOpen className="w-3 h-3" />
            <span>Learnings</span>
          </div>
          <ul className="text-sm text-gray-700 dark:text-gray-300 list-disc list-inside">
            {session.learnings.map((learning, i) => (
              <li key={i}>{learning}</li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
