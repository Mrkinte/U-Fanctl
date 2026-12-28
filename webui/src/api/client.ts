import { createDiscreteApi } from "naive-ui";
import { basePath } from "../basePath";

const { message } = createDiscreteApi(["message"]);

export type ApiResult<T> = { data?: T; error?: unknown };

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

const notifyError = (status: number | undefined, error: unknown) => {
  const text = describeError(status, error);
  const now = Date.now();
  // 并发请求同时失败时只提示一次
  if (text !== lastErrorMessage || now - lastErrorAt > 3000) {
    message.error(text);
    lastErrorMessage = text;
    lastErrorAt = now;
  }
};

export async function request<T>(path: string, init?: RequestInit): Promise<ApiResult<T>> {
  const options: RequestInit = { credentials: "include", ...init };
  if (init?.body !== undefined) {
    options.headers = { "Content-Type": "application/json" };
  }

  let response: Response;
  try {
    response = await fetch(`${basePath}${path}`, options);
  } catch (error) {
    notifyError(undefined, error);
    return { error };
  }

  if (!response.ok) {
    const body = await response.json().catch(() => undefined);
    const error = body ?? { status: response.status };
    notifyError(response.status, error);
    return { error };
  }

  if (response.status === 204) {
    return {};
  }

  return { data: (await response.json()) as T };
}
