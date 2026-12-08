import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import Components from "unplugin-vue-components/vite";
import { NaiveUiResolver } from "unplugin-vue-components/resolvers";

export default defineConfig({
  // 网关挂载路径，构建后的资源使用绝对前缀
  base: process.env.NODE_ENV === "development" ? "/" : "/app/u-fanctl/",
  plugins: [
    vue(),
    Components({
      resolvers: [NaiveUiResolver()],
    }),
  ],
  server:
    process.env.NODE_ENV === "development"
      ? {
          host: "0.0.0.0",
          proxy: {
            "/api": {
              target: "http://127.0.0.1:3233",
              changeOrigin: true,
              secure: false, // 禁用 SSL 验证（测试环境使用）
              ws: true,
            },
          },
        }
      : undefined,
  build: {
    outDir: "../wwwroot",
    // outDir 在项目根目录之外，vite 默认不清空，会累积带 hash 的旧资源
    emptyOutDir: true,
  },
});
