import { onBeforeUnmount, ref } from "vue";

// 横屏手机宽度通常超过 767px，补高度与指针类型判定
const mediaQuery = window.matchMedia(
  "(max-width: 767px), (max-height: 500px) and (pointer: coarse)",
);

export const useIsMobile = () => {
  const isMobile = ref(mediaQuery.matches);

  const sync = () => {
    isMobile.value = mediaQuery.matches;
  };

  mediaQuery.addEventListener("change", sync);
  onBeforeUnmount(() => mediaQuery.removeEventListener("change", sync));

  return isMobile;
};
