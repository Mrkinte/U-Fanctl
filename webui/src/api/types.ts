// 由 cargo test 从 src/api/dto 导出，不要手改

export type SystemInfoResponse = { version: string, };
export type ControlResponse = { manual: boolean, manualSpeed: number, };
export type ControlUpdateRequest = { manual: boolean, manualSpeed: number, };
export type CurvePointResponse = { temperature: number, speed: number, };
export type CurveResponse = { points: Array<CurvePointResponse>, };
export type CurveUpdateRequest = { points: Array<CurvePointResponse> | null, };
export type DeviceResponse = { i2cValid: boolean, };
export type TemperatureSettingsResponse = { source: string, interval: number, diskDevice: string, };
export type TemperatureSettingsUpdateRequest = { source: string | null, interval: number, diskDevice: string | null, };
export type DiskInfoResponse = { device: string, model: string, serial: string, sizeBytes: number, temperature: number, };
