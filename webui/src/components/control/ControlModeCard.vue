<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useMessage } from "naive-ui";
import { getControl, updateControl } from "../../api/generated";
import { deviceStatus } from "../../composables/useAppState";

const message = useMessage();

const mode = ref<"manual" | "auto">("auto");
const manualSpeed = ref(100);

const saveControl = async () => {
  const { error } = await updateControl({
    body: { manual: mode.value === "manual", manualSpeed: manualSpeed.value },
  });
  if (error === undefined) {
    message.success("设置成功");
  }
};

const handleModeChange = async (value: string | number | boolean) => {
  mode.value = value === "manual" ? "manual" : "auto";
  await saveControl();
};

onMounted(async () => {
  const { data } = await getControl();
  if (!data) {
    return;
  }
  mode.value = data.manual ? "manual" : "auto";
  manualSpeed.value = Number(data.manualSpeed);
  if (data.manual) {
    deviceStatus.value.fanSpeed = manualSpeed.value;
  }
});
</script>

<template>
  <n-card hoverable>
    <n-flex vertical :size="24">
      <n-radio-group class="mode-group" size="large" :value="mode" @update:value="handleModeChange">
        <n-radio-button value="manual">手动模式</n-radio-button>
        <n-radio-button value="auto">自动模式</n-radio-button>
      </n-radio-group>
      <n-flex v-if="mode === 'manual'" align="center" :size="16">
        <n-slider
          v-model:value="manualSpeed"
          :min="5"
          class="speed-slider"
          @dragend="saveControl"
        />
        <n-tag class="speed-tag" :bordered="false" size="large">{{ manualSpeed }}%</n-tag>
      </n-flex>
    </n-flex>
  </n-card>
</template>

<style scoped>
.mode-group {
  display: flex;
  width: 100%;
}

.mode-group :deep(.n-radio-button) {
  flex: 1;
  text-align: center;
}

.speed-slider {
  flex: 1;
}

:deep(.speed-tag) {
  width: 60px;
  justify-content: center;
}
</style>
