<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";
import { getTemperature } from "../api/generated";
import ControlModeCard from "../components/control/ControlModeCard.vue";
import CurveEditorCard from "../components/control/CurveEditorCard.vue";
import StatusCard from "../components/dashboard/StatusCard.vue";
import TemperatureChartCard from "../components/dashboard/TemperatureChartCard.vue";
import {
  normalizeTemperatureSource,
  temperatureSettings,
  type StatusMessage,
} from "../composables/useAppState";
import { useDeviceStatus } from "../composables/useDeviceStatus";

const chartRef = ref<InstanceType<typeof TemperatureChartCard> | null>(null);

const { connect, disconnect } = useDeviceStatus({
  onStatus: (status: StatusMessage) => {
    chartRef.value?.pushStatus(status);
  },
});

const loadTemperatureSettings = async () => {
  const { data } = await getTemperature();
  if (data) {
    temperatureSettings.value = {
      source: normalizeTemperatureSource(data.source),
      interval: Number(data.interval),
      diskDevice: data.diskDevice,
    };
  }
};

onMounted(async () => {
  const temperatureRequest = loadTemperatureSettings();
  await connect();
  await temperatureRequest;
});

onBeforeUnmount(() => {
  disconnect();
});
</script>

<template>
  <div class="control-view">
    <StatusCard />
    <ControlModeCard />
    <CurveEditorCard />
    <TemperatureChartCard ref="chartRef" />
  </div>
</template>

<style scoped>
.control-view {
  max-width: 880px;
  margin: 0 auto;
  padding: 24px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

@media (max-width: 767px), (max-height: 500px) and (pointer: coarse) {
  .control-view {
    padding: 12px;
    gap: 12px;
  }
}
</style>
