import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: { include: ['packages/@heph/*/test/**/*.test.ts'], environment: 'node' },
});

