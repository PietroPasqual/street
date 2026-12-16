import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: 'tests/e2e',
  timeout: 30_000,
  use: { baseURL: 'http://localhost:4173', trace: 'off' },
  webServer: {
    command: 'trunk build --release --config ui/Trunk.toml && python3 -m http.server 4173 --bind 127.0.0.1 -d ui/dist',
    url: 'http://localhost:4173',
    reuseExistingServer: false,
    timeout: 600_000,
  },
});
