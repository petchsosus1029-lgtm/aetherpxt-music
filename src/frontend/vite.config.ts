import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
import path from 'path';

export default defineConfig({
  plugins: [sveltekit()],
  resolve: {
    alias: {
      '$lib': path.resolve('./src/lib'),
      '$shared': path.resolve('../../shared'),
    },
  },
  build: { outDir: '../../dist' },
  server: { port: 1420 },
});