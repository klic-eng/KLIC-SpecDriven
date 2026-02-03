import React, { useRef } from 'react';

interface PhotoUploaderProps {
  photos: File[];
  onPhotosChange: (photos: File[]) => void;
  maxPhotos?: number;
}

export function PhotoUploader({
  photos,
  onPhotosChange,
  maxPhotos = 5,
}: PhotoUploaderProps) {
  const inputRef = useRef<HTMLInputElement>(null);

  const handleFileSelect = (e: React.ChangeEvent<HTMLInputElement>) => {
    const files = Array.from(e.target.files || []);
    const remainingSlots = maxPhotos - photos.length;
    const newPhotos = files.slice(0, remainingSlots);
    onPhotosChange([...photos, ...newPhotos]);

    // Reset input
    if (inputRef.current) {
      inputRef.current.value = '';
    }
  };

  const handleRemove = (index: number) => {
    const newPhotos = photos.filter((_, i) => i !== index);
    onPhotosChange(newPhotos);
  };

  const canAddMore = photos.length < maxPhotos;

  return (
    <div className="w-full">
      <label className="block text-sm font-medium text-gray-700 mb-2">
        사진 첨부 ({photos.length}/{maxPhotos})
      </label>

      <div className="flex gap-3 overflow-x-auto pb-2">
        {/* Add Photo Button */}
        {canAddMore && (
          <button
            type="button"
            onClick={() => inputRef.current?.click()}
            className="
              flex-shrink-0
              w-20 h-20
              flex flex-col items-center justify-center
              bg-gray-50 hover:bg-gray-100
              border-2 border-dashed border-gray-300
              rounded-xl
              transition-colors duration-200
              active:scale-95
            "
          >
            <svg
              className="w-6 h-6 text-gray-400"
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={2}
                d="M12 4v16m8-8H4"
              />
            </svg>
            <span className="text-xs text-gray-500 mt-1">추가</span>
          </button>
        )}

        {/* Photo Previews */}
        {photos.map((photo, index) => (
          <div
            key={index}
            className="relative flex-shrink-0 w-20 h-20 rounded-xl overflow-hidden bg-gray-100"
          >
            <img
              src={URL.createObjectURL(photo)}
              alt={`첨부 사진 ${index + 1}`}
              className="w-full h-full object-cover"
            />
            {/* Remove Button */}
            <button
              type="button"
              onClick={() => handleRemove(index)}
              className="
                absolute top-1 right-1
                w-6 h-6
                flex items-center justify-center
                bg-black/60 hover:bg-black/80
                rounded-full
                transition-colors duration-200
              "
            >
              <svg
                className="w-3.5 h-3.5 text-white"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2.5}
                  d="M6 18L18 6M6 6l12 12"
                />
              </svg>
            </button>
          </div>
        ))}
      </div>

      <input
        ref={inputRef}
        type="file"
        accept="image/*"
        multiple
        onChange={handleFileSelect}
        className="hidden"
      />
    </div>
  );
}
