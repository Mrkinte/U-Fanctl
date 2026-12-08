import { createRouter, createWebHistory } from "vue-router";
import { basePath } from "../basePath";
import ControlView from "../views/ControlView.vue";

const routes = [
  {
    path: "/",
    name: "ControlView",
    component: ControlView,
  },
];

const router = createRouter({
  history: createWebHistory(basePath),
  routes,
});

export default router;
