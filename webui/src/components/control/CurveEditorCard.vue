<script setup lang="ts">
import { computed, h, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import type { EChartsOption } from "echarts";
import VChart from "vue-echarts";
import { use } from "echarts/core";
import { CanvasRenderer } from "echarts/renderers";
import { LineChart } from "echarts/charts";
import { GridComponent, GraphicComponent, TooltipComponent } from "echarts/components";
import { NEllipsis, type SelectOption, useMessage } from "naive-ui";
import {
  Clock24Regular,
  FullScreenMaximize24Regular,
  FullScreenMinimize24Regular,
  QuestionCircle24Regular,
  Temperature24Regular,
} from "@vicons/fluent";
import {
  getCurve,
  getTemperatureDisks,
  updateCurve,
  updateTemperature,
  type DiskInfoResponse,
} from "../../api/generated";
import { temperatureSettings, type TemperatureSource } from "../../composables/useAppState";
import { useIsMobile } from "../../composables/useIsMobile";

use([CanvasRenderer, LineChart, GridComponent, GraphicComponent, TooltipComponent]);

const message = useMessage();
const isMobile = useIsMobile();
const maximized = ref(false);
const editingIndex = ref<number | null>(null);
const editingTemperature = ref(0);
const editingSpeed = ref<number | null>(0);

interface CurvePointView {
  temperature: number;
  speed: number;
}

const DEFAULT_POINTS: CurvePointView[] = [
  { temperature: 30, speed: 5 },
  { temperature: 40, speed: 20 },
  { temperature: 50, speed: 40 },
  { temperature: 60, speed: 60 },
  { temperature: 70, speed: 80 },
  { temperature: 80, speed: 100 },
  { temperature: 90, speed: 100 },
  { temperature: 100, speed: 100 },
];

const curveData = ref<CurvePointView[]>(DEFAULT_POINTS.map((point) => ({ ...point })));

const sourceLabel = computed(() => {
  switch (temperatureSettings.value.source) {
    case "disk":
      return "硬盘";
    case "max":
      return "取较高";
    default:
      return "CPU";
  }
});

const chartRef = ref<InstanceType<typeof VChart>>();

const showSourceModal = ref(false);
const showIntervalModal = ref(false);
const sourceDraft = ref<TemperatureSource>("cpu");
const diskDeviceDraft = ref("");
const disks = ref<DiskInfoResponse[]>([]);

const intervalOptions = computed(() => {
  const options: { label: string; value: number }[] = Array.from({ length: 10 }, (_, index) => ({
    label: `${index + 1} 秒`,
    value: index + 1,
  }));
  // 已保存的周期可能超过 10 秒，补上当前值避免下拉显示为空
  const current = temperatureSettings.value.interval;
  if (current > 10) {
    options.push({ label: `${current} 秒`, value: current });
  }
  return options;
});

const sourceOptions: { label: string; value: TemperatureSource }[] = [
  { label: "CPU", value: "cpu" },
  { label: "硬盘", value: "disk" },
  { label: "取较高", value: "max" },
];

const diskOptions = computed(() => [
  { label: "全部硬盘（取最高）", value: "" },
  ...disks.value.map((disk) => {
    const temperature = Number(disk.temperature);
    const suffix = temperature >= 0 ? `${temperature.toFixed(0)}°C` : "温度未知";
    return { label: `${disk.device} ${disk.model || ""}（${suffix}）`, value: disk.device };
  }),
]);

const renderDiskLabel = (option: SelectOption) =>
  h(NEllipsis, { tooltip: true }, { default: () => String(option.label ?? "") });

const saveTemperature = async (source: TemperatureSource, interval: number, diskDevice: string) => {
  const { error } = await updateTemperature({
    body: { source, interval, diskDevice: diskDevice || null },
  });
  if (error !== undefined) {
    return false;
  }
  temperatureSettings.value = { source, interval, diskDevice };
  message.success("设置成功");
  return true;
};

const openSourceModal = async () => {
  sourceDraft.value = temperatureSettings.value.source;
  diskDeviceDraft.value = temperatureSettings.value.diskDevice;
  showSourceModal.value = true;

  const { data } = await getTemperatureDisks();
  if (data) {
    disks.value = data;
  }
};

const handleSourceChange = async (value: string | number | Array<string | number> | null) => {
  const source: TemperatureSource = value === "disk" || value === "max" ? value : "cpu";
  sourceDraft.value = source;

  // 选硬盘时需继续指定具体硬盘，暂不关闭弹窗
  if (source === "disk") {
    await saveTemperature("disk", temperatureSettings.value.interval, diskDeviceDraft.value);
    return;
  }

  if (await saveTemperature(source, temperatureSettings.value.interval, "")) {
    showSourceModal.value = false;
  }
};

const handleDiskChange = async (value: string | number | Array<string | number> | null) => {
  const device = typeof value === "string" ? value : "";
  diskDeviceDraft.value = device;
  if (await saveTemperature("disk", temperatureSettings.value.interval, device)) {
    showSourceModal.value = false;
  }
};

const handleIntervalChange = async (value: string | number | Array<string | number> | null) => {
  const interval = Number(value);
  const { source, diskDevice } = temperatureSettings.value;
  if (await saveTemperature(source, interval, source === "disk" ? diskDevice : "")) {
    showIntervalModal.value = false;
  }
};

const getChart = () => chartRef.value?.chart;

const option = computed<EChartsOption>(() => ({
  animationDurationUpdate: 0,
  tooltip: {
    trigger: "axis",
    formatter: (params: unknown) => {
      const p = params as { name: string; value: number }[];
      if (!p || p.length === 0) return "";
      return `${p[0].value}%`;
    },
  },
  xAxis: {
    type: "category",
    data: curveData.value.map((point) => `${point.temperature}°C`),
    name: "温度",
  },
  yAxis: {
    type: "value",
    min: 5,
    max: 100,
    name: "转速",
    axisLabel: {
      formatter: (value: number) => (value === 5 || value === 100 ? value + "%" : ""),
    },
  },
  series: [
    {
      type: "line",
      data: curveData.value.map((point) => point.speed),
      symbol: "circle",
      symbolSize: 14,
      emphasis: {
        symbolSize: 20,
        scale: true,
      },
    },
  ],
}));

const setPointSpeed = (index: number, speed: number) => {
  const newData = [...curveData.value];
  newData[index] = { ...newData[index], speed };
  // 左侧点值高于当前点则下拉，右侧低于当前点则上拉，保证曲线非递减
  for (let i = 0; i < index; i++) {
    if (newData[i].speed > speed) newData[i] = { ...newData[i], speed };
  }
  for (let i = index + 1; i < newData.length; i++) {
    if (newData[i].speed < speed) newData[i] = { ...newData[i], speed };
  }
  curveData.value = newData;
};

const updateGraphic = () => {
  const chart = getChart();
  if (!chart) return;

  const graphicItems = curveData.value.map((point, idx) => {
    const pixel = chart.convertToPixel("grid", [idx, point.speed]) as number[];
    return {
      type: "circle" as const,
      shape: { r: 14 },
      x: pixel[0],
      y: pixel[1],
      invisible: true,
      draggable: "vertical" as const,
      z: 100,
      ondrag: function (this: { x: number; y: number }) {
        const c = getChart();
        if (!c) return;
        const pixelFrom = c.convertFromPixel("grid", [this.x, this.y]) as number[];
        const clampedY = Math.max(5, Math.min(100, Math.round(pixelFrom[1])));
        setPointSpeed(idx, clampedY);
        requestAnimationFrame(updateGraphic);
      },
    };
  });

  chart.setOption({ graphic: graphicItems });
};

const toggleMaximized = async () => {
  maximized.value = !maximized.value;
  await nextTick();
  // 布局与 ECharts 自适应完成后再按新尺寸重算圆点
  requestAnimationFrame(() => requestAnimationFrame(updateGraphic));
};

watch(isMobile, (mobile) => {
  if (!mobile) {
    maximized.value = false;
  }
});

const openPointEditor = (index: number) => {
  const point = curveData.value[index];
  editingIndex.value = index;
  editingTemperature.value = point.temperature;
  editingSpeed.value = point.speed;
};

const closePointEditor = () => {
  editingIndex.value = null;
};

const applyPointSpeed = () => {
  if (editingIndex.value === null) {
    return;
  }
  const speed = Math.max(5, Math.min(100, Math.round(editingSpeed.value ?? 5)));
  setPointSpeed(editingIndex.value, speed);
  closePointEditor();
  requestAnimationFrame(updateGraphic);
};

let lastChartTap = { time: 0, x: 0, y: 0 };

const handleChartClick = (e: { offsetX: number; offsetY: number }) => {
  const now = Date.now();
  // 触屏的 dblclick 不可靠，自行判定两次点击
  const isDoubleTap =
    now - lastChartTap.time < 300 &&
    Math.hypot(e.offsetX - lastChartTap.x, e.offsetY - lastChartTap.y) < 24;
  if (!isDoubleTap) {
    lastChartTap = { time: now, x: e.offsetX, y: e.offsetY };
    return;
  }
  lastChartTap = { time: 0, x: 0, y: 0 };

  const chart = getChart();
  if (!chart) {
    return;
  }
  let nearestIndex = -1;
  let nearestDistance = 24;
  curveData.value.forEach((point, index) => {
    const pixel = chart.convertToPixel("grid", [index, point.speed]) as number[];
    const distance = Math.hypot(pixel[0] - e.offsetX, pixel[1] - e.offsetY);
    if (distance < nearestDistance) {
      nearestDistance = distance;
      nearestIndex = index;
    }
  });
  if (nearestIndex >= 0) {
    openPointEditor(nearestIndex);
  }
};

const saveCurve = async () => {
  const { error } = await updateCurve({
    body: {
      points: curveData.value.map((point) => ({
        temperature: point.temperature,
        speed: point.speed,
      })),
    },
  });
  if (error === undefined) {
    message.success("设置成功");
  }
};

const loadCurve = async (defaults = false) => {
  const { data } = await getCurve({ query: { defaults } });
  if (!data || data.points.length === 0) {
    return false;
  }
  curveData.value = data.points.map((point) => ({
    temperature: Number(point.temperature),
    speed: Number(point.speed),
  }));
  return true;
};

const handleRestoreDefaultCurve = async () => {
  if (!(await loadCurve(true))) {
    return;
  }
  updateGraphic();
  await saveCurve();
};

const onResize = () => {
  updateGraphic();
};

onMounted(async () => {
  await loadCurve();
  window.addEventListener("resize", onResize);
  await nextTick();
  updateGraphic();
  chartRef.value?.chart?.getZr().on("click", handleChartClick);
});

onUnmounted(() => {
  window.removeEventListener("resize", onResize);
  chartRef.value?.chart?.getZr().off("click", handleChartClick);
});
</script>

<template>
  <n-card hoverable :class="{ 'curve-maximized': maximized }">
    <template #header>
      <n-flex align="center" :size="6">
        自动模式
        <n-tooltip>
          <template #trigger>
            <n-icon :component="QuestionCircle24Regular" depth="3" />
          </template>
          拖动圆点调整温度曲线，双击圆点可以精细调整。
        </n-tooltip>
      </n-flex>
    </template>
    <template #header-extra>
      <n-flex :size="8">
        <n-button
          v-if="isMobile"
          size="small"
          secondary
          :aria-label="maximized ? '退出全屏' : '全屏编辑'"
          @click="toggleMaximized"
        >
          <template #icon>
            <n-icon
              :component="
                maximized ? FullScreenMinimize24Regular : FullScreenMaximize24Regular
              "
            />
          </template>
        </n-button>
        <n-button v-if="!maximized" size="small" secondary @click="openSourceModal">
          <template #icon>
            <n-icon :component="Temperature24Regular" />
          </template>
          <span class="setting-label">温度源：</span>{{ sourceLabel }}
        </n-button>
        <n-button v-if="!maximized" size="small" secondary @click="showIntervalModal = true">
          <template #icon>
            <n-icon :component="Clock24Regular" />
          </template>
          <span class="setting-label">采集周期：</span>{{ temperatureSettings.interval }}秒
        </n-button>
      </n-flex>
    </template>
    <n-flex vertical :size="16">
      <v-chart ref="chartRef" class="chart" :option="option" theme="wonderland" autoresize />
      <n-flex justify="end" :size="8">
        <n-button @click="handleRestoreDefaultCurve">恢复默认</n-button>
        <n-button type="primary" @click="saveCurve">应用修改</n-button>
      </n-flex>
    </n-flex>
    <div v-if="editingIndex !== null" class="point-editor-mask" @click.self="closePointEditor">
      <div class="point-editor">
        <n-text depth="3">{{ editingTemperature }}°C 转速</n-text>
        <n-input-number
          v-model:value="editingSpeed"
          class="speed-input"
          :min="5"
          :max="100"
          :step="1"
          size="small"
        />
        <n-flex justify="end" :size="8">
          <n-button size="small" @click="closePointEditor">取消</n-button>
          <n-button size="small" type="primary" @click="applyPointSpeed">确定</n-button>
        </n-flex>
      </div>
    </div>
  </n-card>

  <n-modal
    v-model:show="showSourceModal"
    preset="card"
    title="温度源"
    style="width: 320px; max-width: calc(100vw - 32px)"
  >
    <n-flex vertical :size="16">
      <n-flex vertical :size="8">
        <n-text depth="3">温度源</n-text>
        <n-select
          :value="sourceDraft"
          :options="sourceOptions"
          @update:value="handleSourceChange"
        />
      </n-flex>
      <n-flex vertical :size="8">
        <n-text depth="3">控制硬盘</n-text>
        <n-select
          :value="diskDeviceDraft"
          :options="diskOptions"
          :disabled="sourceDraft !== 'disk'"
          :render-label="renderDiskLabel"
          @update:value="handleDiskChange"
        />
      </n-flex>
    </n-flex>
  </n-modal>

  <n-modal
    v-model:show="showIntervalModal"
    preset="card"
    title="采集周期"
    style="width: 320px; max-width: calc(100vw - 32px)"
  >
    <n-select
      :value="temperatureSettings.interval"
      :options="intervalOptions"
      @update:value="handleIntervalChange"
    />
  </n-modal>
</template>

<style scoped>
.chart {
  width: 100%;
  height: 300px;
  cursor: pointer;
  touch-action: none;
}

.point-editor-mask {
  position: absolute;
  inset: 0;
  z-index: 20;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(0, 0, 0, 0.35);
}

.point-editor {
  width: 200px;
  padding: 14px;
  border-radius: 8px;
  background: var(--n-color-modal, var(--n-color));
  border: 1px solid var(--n-border-color);
  box-shadow: var(--n-box-shadow);
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.speed-input {
  width: 100%;
}

@media (max-width: 639px) {
  .setting-label {
    display: none;
  }
}

@media (max-width: 767px), (max-height: 500px) and (pointer: coarse) {
  .chart {
    height: 220px;
  }

  .curve-maximized {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: flex;
    flex-direction: column;
    border-radius: 0;
    overflow: hidden;
  }

  .curve-maximized :deep(.n-card-content) {
    flex: 1;
    min-height: 0;
    padding: 0 12px 12px;
    display: flex;
    flex-direction: column;
  }

  .curve-maximized :deep(.n-card-content > .n-flex) {
    flex: 1;
    min-height: 0;
  }

  .curve-maximized .chart {
    flex: 1;
    height: auto;
    min-height: 0;
  }
}

@media (max-width: 767px) and (orientation: portrait) {
  .curve-maximized {
    inset: auto;
    top: 50%;
    left: 50%;
    width: 100vh;
    height: 100vw;
    width: 100dvh;
    height: 100dvw;
    transform: translate(-50%, -50%) rotate(90deg);
  }
}
</style>
