import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import path from 'node:path'

// https://vite.dev/config/
export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    dedupe: ['react', 'react-dom'],
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
  server: {
    proxy: {
      '/api': 'http://localhost:5555',
      '/.gido': 'http://localhost:5555',
    },
  },
  build: {
    chunkSizeWarningLimit: 3000, // 3MB (index.js가 2.36MB라 경고 방지)
  },
})
