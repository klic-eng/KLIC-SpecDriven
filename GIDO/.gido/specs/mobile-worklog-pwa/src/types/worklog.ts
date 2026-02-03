// 일지 타입 정의

export interface Worklog {
  id: string;
  title: string;
  category: WorklogCategory;
  content: string;
  date: string;
  photos: string[];
  createdAt: string;
  updatedAt: string;
}

export type WorklogCategory =
  | '일반 업무'
  | '회의'
  | '출장'
  | '교육/연수'
  | '프로젝트'
  | '기타';

export interface WorklogFormData {
  title: string;
  category: WorklogCategory | '';
  content: string;
  photos: File[];
}

export const WORKLOG_CATEGORIES: WorklogCategory[] = [
  '일반 업무',
  '회의',
  '출장',
  '교육/연수',
  '프로젝트',
  '기타',
];
