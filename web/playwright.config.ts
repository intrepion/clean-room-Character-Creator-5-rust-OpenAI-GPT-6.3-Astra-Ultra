import { defineConfig } from '@playwright/test';

const base = process.env.BASE_PATH || '/';
export default defineConfig({
  testDir: 'tests',
  timeout: 60_000,
  expect: { timeout: 10_000 },
  workers: 1,
  use: {
    baseURL: process.env.PUBLISHED_URL || 'http://127.0.0.1:4392' + base,
    screenshot: 'only-on-failure',
    viewport: { width: 1440, height: 930 },
    launchOptions: {
      executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH || undefined,
      args: [
        '--enable-unsafe-swiftshader',
        '--enable-unsafe-webgpu',
        '--use-angle=swiftshader',
        '--enable-features=Vulkan',
        '--use-vulkan=swiftshader',
      ],
    },
  },
  webServer: process.env.PUBLISHED_URL
    ? undefined
    : {
        command: 'node scripts/serve.mjs',
        url: 'http://127.0.0.1:4392' + base,
        timeout: 15_000,
      },
});
