import React, { useState, useCallback } from 'react';
import { Header } from '../components/Header';
import { Input } from '../components/Input';
import { TextArea } from '../components/TextArea';
import { Select } from '../components/Select';
import { Button } from '../components/Button';
import { PhotoUploader } from '../components/PhotoUploader';
import { WorklogFormData, WorklogCategory, WORKLOG_CATEGORIES } from '../types/worklog';

// 오늘 날짜를 한국어 형식으로 포맷
function formatDate(date: Date): string {
  return date.toLocaleDateString('ko-KR', {
    year: 'numeric',
    month: 'long',
    day: 'numeric',
    weekday: 'short',
  });
}

export function WorklogFormPage() {
  const [formData, setFormData] = useState<WorklogFormData>({
    title: '',
    category: '',
    content: '',
    photos: [],
  });

  const [isSubmitting, setIsSubmitting] = useState(false);
  const [errors, setErrors] = useState<Partial<Record<keyof WorklogFormData, string>>>({});

  const today = new Date();
  const formattedDate = formatDate(today);

  // 입력 핸들러
  const handleChange = useCallback(
    (field: keyof WorklogFormData) =>
      (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>) => {
        setFormData((prev) => ({ ...prev, [field]: e.target.value }));
        // 에러 초기화
        if (errors[field]) {
          setErrors((prev) => ({ ...prev, [field]: undefined }));
        }
      },
    [errors]
  );

  const handlePhotosChange = useCallback((photos: File[]) => {
    setFormData((prev) => ({ ...prev, photos }));
  }, []);

  // 유효성 검사
  const validate = (): boolean => {
    const newErrors: Partial<Record<keyof WorklogFormData, string>> = {};

    if (!formData.title.trim()) {
      newErrors.title = '제목을 입력해주세요';
    }
    if (!formData.category) {
      newErrors.category = '카테고리를 선택해주세요';
    }
    if (!formData.content.trim()) {
      newErrors.content = '내용을 입력해주세요';
    }

    setErrors(newErrors);
    return Object.keys(newErrors).length === 0;
  };

  // 제출 핸들러
  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();

    if (!validate()) return;

    setIsSubmitting(true);

    try {
      // API 호출 (실제 구현 시 교체)
      const payload = {
        ...formData,
        date: today.toISOString(),
      };

      console.log('Submitting worklog:', payload);

      // 시뮬레이션: 2초 대기
      await new Promise((resolve) => setTimeout(resolve, 2000));

      // 성공 시 처리
      alert('업무일지가 등록되었습니다!');

      // 폼 초기화
      setFormData({
        title: '',
        category: '',
        content: '',
        photos: [],
      });
    } catch (error) {
      console.error('Submit error:', error);
      alert('등록 중 오류가 발생했습니다. 다시 시도해주세요.');
    } finally {
      setIsSubmitting(false);
    }
  };

  // 뒤로가기
  const handleBack = () => {
    if (formData.title || formData.content) {
      if (window.confirm('작성 중인 내용이 있습니다. 나가시겠습니까?')) {
        window.history.back();
      }
    } else {
      window.history.back();
    }
  };

  // 카테고리 옵션
  const categoryOptions = WORKLOG_CATEGORIES.map((cat) => ({
    value: cat,
    label: cat,
  }));

  return (
    <div className="min-h-screen bg-white">
      {/* Header */}
      <Header title="일지 작성" onBack={handleBack} />

      {/* Form */}
      <form onSubmit={handleSubmit} className="px-4 py-6 space-y-6">
        {/* 날짜 표시 (읽기 전용) */}
        <div className="flex items-center gap-2 py-3 px-4 bg-gray-50 rounded-xl">
          <svg
            className="w-5 h-5 text-gray-500"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z"
            />
          </svg>
          <span className="text-base text-gray-700 font-medium">
            {formattedDate}
          </span>
        </div>

        {/* 제목 */}
        <Input
          label="제목"
          placeholder="제목을 입력하세요"
          value={formData.title}
          onChange={handleChange('title')}
          error={errors.title}
          maxLength={100}
        />

        {/* 카테고리 */}
        <Select
          label="카테고리"
          placeholder="카테고리를 선택하세요"
          options={categoryOptions}
          value={formData.category}
          onChange={handleChange('category')}
          error={errors.category}
        />

        {/* 내용 */}
        <TextArea
          label="내용"
          placeholder="업무 내용을 자세히 입력하세요..."
          value={formData.content}
          onChange={handleChange('content')}
          error={errors.content}
          rows={8}
          className="min-h-[200px]"
        />

        {/* 사진 첨부 */}
        <PhotoUploader
          photos={formData.photos}
          onPhotosChange={handlePhotosChange}
          maxPhotos={5}
        />

        {/* 제출 버튼 */}
        <div className="pt-4 pb-safe">
          <Button
            type="submit"
            className="w-full"
            isLoading={isSubmitting}
            leftIcon={
              !isSubmitting && (
                <svg
                  className="w-5 h-5"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth={2}
                    d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z"
                  />
                </svg>
              )
            }
          >
            {isSubmitting ? '등록 중...' : '제출하기'}
          </Button>
        </div>
      </form>
    </div>
  );
}

export default WorklogFormPage;
