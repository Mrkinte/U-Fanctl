<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  CheckmarkCircle32Filled,
  DismissCircle32Filled,
  Temperature24Regular,
} from "@vicons/fluent";
import { getDevice } from "../../api/generated";
import { deviceStatus } from "../../composables/useAppState";
import FanIcon from "../FanIcon.vue";

const i2cIsValid = ref(false);

const speedLabel = computed(() =>
  deviceStatus.value.fanSpeed < 0 ? "--%" : `${deviceStatus.value.fanSpeed}%`,
);

const speedPercent = computed(() => Math.min(100, Math.max(0, deviceStatus.value.fanSpeed)));

const formatTemperature = (value: number) => (value < 0 ? "--" : `${Math.round(value)} °C`);

const cpuTemperature = computed(() => formatTemperature(deviceStatus.value.cpuTemperature));
const diskTemperature = computed(() => formatTemperature(deviceStatus.value.diskTemperature));

onMounted(async () => {
  const { data } = await getDevice();
  if (data) {
    i2cIsValid.value = data.i2cValid;
  }
});
</script>

<template>
  <n-card hoverable>
    <n-grid class="status-grid" cols="1 640:3" :x-gap="24" :y-gap="20">
      <n-grid-item>
        <n-flex justify="center">
          <FanIcon :size="180" :speed="speedPercent" />
        </n-flex>
      </n-grid-item>
      <n-grid-item>
        <n-flex vertical align="center" :size="12" class="speed-block">
          <n-text depth="3">当前转速</n-text>
          <n-text class="speed-value">{{ speedLabel }}</n-text>
          <n-progress
            class="speed-progress"
            type="line"
            :percentage="speedPercent"
            :show-indicator="false"
            :height="8"
          />
          <n-tooltip>
            <template #trigger>
              <n-tag :type="i2cIsValid ? 'success' : 'error'" round :bordered="false">
                <template #icon>
                  <n-icon
                    :component="i2cIsValid ? CheckmarkCircle32Filled : DismissCircle32Filled"
                  />
                </template>
                i2c {{ i2cIsValid ? "就绪" : "未就绪" }}
              </n-tag>
            </template>
            使用i2c总线控制风扇转速，请确认i2c驱动是否正常（/dev/i2c-0），可以使用i2c-tools工具进行测试。
          </n-tooltip>
        </n-flex>
      </n-grid-item>
      <n-grid-item>
        <n-grid cols="2 s:1" :x-gap="16" :y-gap="20" class="temperature-stats" responsive="screen">
          <n-grid-item>
            <n-statistic :value="cpuTemperature">
              <template #label>
                <div class="temp-label">
                  <n-icon :component="Temperature24Regular" :size="24" />
                  当前温度（CPU）
                </div>
              </template>
            </n-statistic>
          </n-grid-item>
          <n-grid-item>
            <n-statistic :value="diskTemperature">
              <template #label>
                <div class="temp-label">
                  <n-icon :component="Temperature24Regular" :size="24" />
                  当前温度（硬盘）
                </div>
              </template>
            </n-statistic>
          </n-grid-item>
        </n-grid>
      </n-grid-item>
    </n-grid>
  </n-card>
</template>

<style scoped>
:deep(.status-grid) {
  align-items: center;
}

.speed-block,
.temperature-stats {
  max-width: 260px;
  margin: 0 auto;
}

.speed-value {
  font-family: "JetBrains Mono", monospace;
  font-size: 56px;
  font-weight: 600;
  line-height: 1;
}

:deep(.n-statistic-value) {
  font-family: "JetBrains Mono", monospace;
  margin-left: 48px;
}

.temp-label {
  display: flex;
  align-items: center;
  gap: 6px;
}

.speed-progress {
  width: 100%;
}

@media (max-width: 639px) {
  :deep(.temperature-stats) {
    max-width: none;
    text-align: center;
  }

  .temp-label {
    justify-content: center;
  }

  .speed-value {
    font-size: 44px;
  }

  :deep(.n-statistic-value) {
    font-family: "JetBrains Mono", monospace;
    margin-left: 0;
  }
}
</style>
