import { onBeforeUnmount } from "vue";
import { basePath } from "../basePath";
import { deviceStatus, type StatusMessage } from "./useAppState";

interface DeviceStatusOptions {
  onStatus?: (status: StatusMessage) => void;
}

const HEARTBEAT_INTERVAL = 5000;
const RECONNECT_DELAY = 3000;

let socket: WebSocket | undefined;
let heartbeatTimer: number | undefined;
let reconnectTimer: number | undefined;
let connecting: Promise<void> | undefined;
let reconnectEnabled = false;
let activeOptions: DeviceStatusOptions = {};

const stopHeartbeat = () => {
  if (heartbeatTimer !== undefined) {
    window.clearInterval(heartbeatTimer);
    heartbeatTimer = undefined;
  }
};

const stopReconnect = () => {
  if (reconnectTimer !== undefined) {
    window.clearTimeout(reconnectTimer);
    reconnectTimer = undefined;
  }
};

const scheduleReconnect = () => {
  if (!reconnectEnabled || reconnectTimer !== undefined) {
    return;
  }
  reconnectTimer = window.setTimeout(() => {
    reconnectTimer = undefined;
    if (reconnectEnabled) {
      void openSocket(activeOptions);
    }
  }, RECONNECT_DELAY);
};

const disconnect = () => {
  reconnectEnabled = false;
  stopReconnect();
  stopHeartbeat();
  if (socket === undefined) {
    return;
  }
  socket.onclose = null;
  socket.close();
  socket = undefined;
};

const buildSocketUrl = () => {
  const protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
  return `${protocol}//${window.location.host}${basePath}/api/v1/ws/status`;
};

const openSocket = async (options: DeviceStatusOptions): Promise<void> => {
  if (socket !== undefined) {
    return;
  }

  activeOptions = options;
  const ws = new WebSocket(buildSocketUrl());
  socket = ws;

  ws.onmessage = (event: MessageEvent<string>) => {
    let status: StatusMessage;
    try {
      status = JSON.parse(event.data) as StatusMessage;
    } catch {
      return;
    }
    deviceStatus.value = status;
    options.onStatus?.(status);
  };

  ws.onclose = () => {
    if (socket !== ws) {
      return;
    }
    socket = undefined;
    stopHeartbeat();
    scheduleReconnect();
  };

  heartbeatTimer = window.setInterval(() => {
    if (socket?.readyState === WebSocket.OPEN) {
      socket.send("heartbeat");
    }
  }, HEARTBEAT_INTERVAL);
};

export const useDeviceStatus = (options: DeviceStatusOptions = {}) => {
  const connect = (): Promise<void> => {
    reconnectEnabled = true;
    if (socket !== undefined) {
      return Promise.resolve();
    }
    stopReconnect();
    if (connecting === undefined) {
      connecting = openSocket(options).finally(() => {
        connecting = undefined;
      });
    }
    return connecting;
  };

  onBeforeUnmount(disconnect);

  return { connect, disconnect };
};
