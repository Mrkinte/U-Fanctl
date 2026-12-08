import { createDiscreteApi } from "naive-ui";
import { basePath } from "../basePath";
import { client } from "./generated/client.gen";

const { message } = createDiscreteApi(["message"]);

client.setConfig({
  baseUrl: basePath,
  credentials: "include",
});

const describeError = (status: number | undefined, error: unknown): string => {
  const detail = (error as { detail?: unknown } | undefined)?.detail;

  if (typeof detail === "string" && detail.length > 0) {
    return detail;
  }
  if (Array.isArray(detail)) {
    return "参数校验失败";
  }
  if (status === undefined) {
    return "网络异常，请检查连接";
  }

  switch (status) {
    case 401:
      return "未通过飞牛登录校验，请从飞牛桌面打开应用";
    case 403:
      return "没有权限执行该操作";
    case 404:
      return "请求的资源不存在";
    case 500:
      return "服务器内部错误";
    default:
      return `请求失败（${status}）`;
  }
};

let lastErrorMessage = "";
let lastErrorAt = 0;

client.interceptors.error.use((error, response) => {
  const text = describeError(response?.status, error);
  const now = Date.now();
  // 并发请求同时失败时只提示一次
  if (text !== lastErrorMessage || now - lastErrorAt > 3000) {
    message.error(text);
    lastErrorMessage = text;
    lastErrorAt = now;
  }
  return error;
});
