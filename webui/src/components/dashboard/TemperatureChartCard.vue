<script setup lang="ts">
import { computed, ref } from "vue";
import type { EChartsOption } from "echarts";
import VChart from "vue-echarts";
import { use } from "echarts/core";
import { CanvasRenderer } from "echarts/renderers";
import { LineChart } from "echarts/charts";
import { GridComponent, LegendComponent, TooltipComponent } from "echarts/components";
import { DismissCircle32Filled } from "@vicons/fluent";
import { useThemeVars } from "naive-ui";
import type { StatusMessage } from "../../composables/useAppState";

use([CanvasRenderer, LineChart, GridComponent, LegendComponent, TooltipComponent]);

const themeVars = useThemeVars();

const MAX_DURATION = 60 * 1000;
const SAMPLE_COUNT = 61;

const nowRef = ref(Date.now());
const errorVisibility = ref(false);

const createEmptySeries = (): [number, number | null][] =>
  Array.from({ length: SAMPLE_COUNT }, (_, index) => {
    const time = Date.now() - (SAMPLE_COUNT - 1 - index) * 1000;
    return [time, null];
  });

const cpuData = ref<[number, number | null][]>(createEmptySeries());
const diskData = ref<[number, number | null][]>(createEmptySeries());

const option = computed<EChartsOption>(() => ({
  tooltip: {
    trigger: "axis",
    formatter: (params: unknown) => {
      const items = params as { seriesName: string; value: [number, number | null] }[];
      if (!items || items.length === 0) return "";
      return items
        .map((item) =>
          item.value[1] == null
            ? `${item.seriesName}: 无数据`
            : `${item.seriesName}: ${item.value[1].toFixed(1)}°C`,
        )
        .join("<br/>");
    },
  },
  legend: {
    top: 0,
    data: ["CPU", "硬盘"],
  },
  xAxis: {
    type: "time",
    max: nowRef.value,
    min: nowRef.value - MAX_DURATION,
    splitNumber: 4,
    axisLabel: {
      formatter: (value: number) => {
        const ago = Math.round((nowRef.value - value) / 1000);
        if (ago === 0) return "0s";
        if (ago === 60) return "60s";
        return `${ago}s`;
      },
    },
  },
  yAxis: {
    type: "value",
    name: "°C",
    min: 0,
    max: 100,
  },
  series: [
    {
      name: "CPU",
      type: "line",
      data: cpuData.value,
      showSymbol: false,
      animation: false,
      smooth: true,
      itemStyle: { color: themeVars.value.infoColor },
      areaStyle: { opacity: 0.15 },
    },
    {
      name: "硬盘",
      type: "line",
      data: diskData.value,
      showSymbol: false,
      animation: false,
      smooth: true,
      itemStyle: { color: themeVars.value.warningColor },
      areaStyle: { opacity: 0.15 },
    },
  ],
}));

const pushStatus = (status: StatusMessage) => {
  const now = Date.now();
  const cpu = status.cpuTemperature > -1 ? status.cpuTemperature : null;
  const disk = status.diskTemperature > -1 ? status.diskTemperature : null;

  nowRef.value = now;
  errorVisibility.value = cpu === null && disk === null;
  cpuData.value = [...cpuData.value.slice(1), [now, cpu]];
  diskData.value = [...diskData.value.slice(1), [now, disk]];
};

defineExpose({ pushStatus });
</script>

<template>
  <n-card hoverable>
    <template #header>温度实时图表</template>
    <template #header-extra>
      <n-tooltip v-if="errorVisibility">
        <template #trigger>
          <n-tag round :bordered="false" type="error" size="small">
            <template #icon>
              <n-icon :component="DismissCircle32Filled" />
            </template>
            无法获取温度数据
          </n-tag>
        </template>
        若您在虚拟机上运行该软件，可能无法准确获取温度信息。
      </n-tooltip>
    </template>
    <v-chart class="chart" :option="option" theme="wonderland" autoresize />
  </n-card>
</template>

<style scoped>
.chart {
  width: 100%;
  height: 300px;
}

@media (max-width: 767px), (max-height: 500px) and (pointer: coarse) {
  .chart {
    height: 220px;
  }
}
</style>
