import { ref } from "vue";

export type TemperatureSource = "cpu" | "disk" | "max";

interface TemperatureSettings {
  source: TemperatureSource;
  interval: number;
  diskDevice: string;
}

export interface StatusMessage {
  cpuTemperature: number;
  diskTemperature: number;
  controlTemperature: number;
  controlSource: string;
  fanSpeed: number;
  i2cValid: boolean;
}

export const version = ref("0.0.0");
export const temperatureSettings = ref<TemperatureSettings>({
  source: "cpu",
  interval: 1,
  diskDevice: "",
});
export const deviceStatus = ref<StatusMessage>({
  cpuTemperature: -1,
  diskTemperature: -1,
  controlTemperature: -1,
  controlSource: "cpu",
  fanSpeed: 0,
  i2cValid: false,
});

export const normalizeTemperatureSource = (source: string): TemperatureSource =>
  source === "disk" || source === "max" ? source : "cpu";
