<script setup lang="ts">
import { computed, h, onBeforeUnmount, onMounted, ref } from "vue";
import { NIcon, type GlobalThemeOverrides, type MenuOption } from "naive-ui";
import {
  Home24Filled,
  Info24Regular,
  WeatherMoon24Filled,
  WeatherSunny24Regular,
} from "@vicons/fluent";
import { getSystem } from "./api/generated";
import LogoIcon from "./components/LogoIcon.vue";
import { version } from "./composables/useAppState";
import { useIsMobile } from "./composables/useIsMobile";
import { currentTheme, toggleTheme } from "./composables/useTheme";

const isMobile = useIsMobile();

const activeMenu = ref("home");
const showAbout = ref(false);

const themeOverrides: GlobalThemeOverrides = {
  common: {
    borderRadius: "6px",
  },
};

const menuOptions: MenuOption[] = [
  {
    label: "首页",
    key: "home",
    icon: () => h(NIcon, null, { default: () => h(Home24Filled) }),
  },
  {
    label: "关于",
    key: "about",
    icon: () => h(NIcon, null, { default: () => h(Info24Regular) }),
  },
];

const handleMenuSelect = (key: string) => {
  if (key === "about") {
    showAbout.value = true;
  }
};

const themeMenuOptions = computed<MenuOption[]>(() => [
  {
    label: currentTheme.value.name === "light" ? "暗色模式" : "亮色模式",
    key: "theme",
    icon: () =>
      h(NIcon, null, {
        default: () =>
          h(currentTheme.value.name === "light" ? WeatherMoon24Filled : WeatherSunny24Regular),
      }),
  },
]);

const handleThemeSelect = (key: string) => {
  if (key === "theme") {
    toggleTheme();
  }
};

const handleGithub = () => {
  window.open("https://github.com/mrkinte/U-Fanctl", "_blank");
};

const preventContextMenu = (event: MouseEvent) => event.preventDefault();

onMounted(async () => {
  document.addEventListener("contextmenu", preventContextMenu);

  const { data } = await getSystem();
  if (data) {
    version.value = data.version;
  }
});

onBeforeUnmount(() => {
  document.removeEventListener("contextmenu", preventContextMenu);
});
</script>

<template>
  <n-config-provider :theme="currentTheme" :theme-overrides="themeOverrides">
    <n-dialog-provider>
      <n-message-provider>
        <n-layout has-sider class="app-layout">
          <n-layout-sider v-if="!isMobile" bordered :width="200" :native-scrollbar="false">
            <n-flex vertical justify="space-between" class="sider">
              <n-flex vertical :size="24">
                <n-flex align="center" :size="10" class="brand">
                  <LogoIcon :size="32" />
                  <n-text strong>U-Fanctl</n-text>
                </n-flex>
                <n-menu
                  :options="menuOptions"
                  :value="activeMenu"
                  @update:value="handleMenuSelect"
                />
              </n-flex>
              <n-menu :options="themeMenuOptions" :value="null" @update:value="handleThemeSelect" />
            </n-flex>
          </n-layout-sider>

          <n-layout>
            <n-layout-header v-if="isMobile" bordered class="mobile-header">
              <n-flex align="center" :size="10">
                <LogoIcon :size="26" />
                <n-text strong>U-Fanctl</n-text>
              </n-flex>
              <n-flex :size="4">
                <n-button quaternary @click="toggleTheme">
                  <template #icon>
                    <n-icon>
                      <WeatherMoon24Filled v-if="currentTheme.name === 'light'" />
                      <WeatherSunny24Regular v-else />
                    </n-icon>
                  </template>
                </n-button>
              </n-flex>
            </n-layout-header>
            <n-layout-content class="app-content" :native-scrollbar="false">
              <router-view />
            </n-layout-content>
          </n-layout>
        </n-layout>

        <n-modal
          v-model:show="showAbout"
          preset="card"
          title="关于"
          style="width: 300px; max-width: calc(100vw - 32px)"
        >
          <n-flex vertical align="center" :size="12">
            <n-flex align="center" :size="10">
              <LogoIcon :size="28" />
              <n-text strong>U-Fanctl</n-text>
            </n-flex>
            <n-text depth="3">版本 {{ version }}</n-text>
            <n-text depth="3">适用于万由HS-201P、HS-401P</n-text>
            <n-button secondary block @click="handleGithub">打开 GitHub 仓库</n-button>
          </n-flex>
        </n-modal>
      </n-message-provider>
    </n-dialog-provider>
    <n-global-style />
  </n-config-provider>
</template>

<style scoped>
.app-layout {
  height: 100vh;
}

.sider {
  height: 100vh;
  box-sizing: border-box;
  padding: 20px 0;
}

.brand {
  padding: 0 20px;
}

.mobile-header {
  height: 52px;
  padding: 0 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.app-content {
  height: 100vh;
}

@media (max-width: 767px), (max-height: 500px) and (pointer: coarse) {
  .app-content {
    height: calc(100vh - 52px);
  }
}
</style>
