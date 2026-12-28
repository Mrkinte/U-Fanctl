import { request } from "./client";
import type {
  ControlResponse,
  ControlUpdateRequest,
  CurveResponse,
  CurveUpdateRequest,
  DeviceResponse,
  DiskInfoResponse,
  SystemInfoResponse,
  TemperatureSettingsResponse,
  TemperatureSettingsUpdateRequest,
} from "./types";

export const getSystem = () => request<SystemInfoResponse>("/api/v1/system");

export const getControl = () => request<ControlResponse>("/api/v1/control");

export const updateControl = (body: ControlUpdateRequest) =>
  request<void>("/api/v1/control", { method: "PUT", body: JSON.stringify(body) });

export const getCurve = ({ defaults = false }: { defaults?: boolean } = {}) =>
  request<CurveResponse>(`/api/v1/curve${defaults ? "?defaults=true" : ""}`);

export const updateCurve = (body: CurveUpdateRequest) =>
  request<void>("/api/v1/curve", { method: "PUT", body: JSON.stringify(body) });

export const getTemperature = () => request<TemperatureSettingsResponse>("/api/v1/temperature");

export const updateTemperature = (body: TemperatureSettingsUpdateRequest) =>
  request<void>("/api/v1/temperature", { method: "PUT", body: JSON.stringify(body) });

export const getTemperatureDisks = () => request<DiskInfoResponse[]>("/api/v1/temperature/disks");

export const getDevice = () => request<DeviceResponse>("/api/v1/device");
