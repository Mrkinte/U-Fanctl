// 统一网关挂载前缀；直接访问端口时为空
export const basePath = window.location.pathname.startsWith("/app/u-fanctl") ? "/app/u-fanctl" : "";
