const { defineConfig } = require("@playwright/test");
module.exports = defineConfig({
  testDir: "tests",
  use: { viewport: { width: 540, height: 376 } },
  webServer: {
    command: "python -m http.server 3000 --bind 127.0.0.1 --directory ui",
    url: "http://127.0.0.1:3000",
    reuseExistingServer: !process.env.CI,
  },
});
