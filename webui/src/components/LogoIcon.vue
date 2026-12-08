<script setup lang="ts">
withDefaults(defineProps<{ size?: number }>(), { size: 32 });
</script>

<template>
  <span class="logo" :style="{ width: `${size}px`, height: `${size}px` }" />
</template>

<style scoped>
.logo {
  display: inline-block;
  flex: none;
  background-color: currentColor;
  mask: url("../assets/fan.svg") center / contain no-repeat;
}
</style>
