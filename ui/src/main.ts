declare global {
  interface Window {
    __TAURI__: {
      core: {
        invoke<T>(command: string): Promise<T>;
      };
    };
  }
}

function invoke<T>(command: string): Promise<T> {
  return window.__TAURI__.core.invoke<T>(command);
}

import "./style.css";

interface DiskInfo {
  mount_point: string;
  available_gb: number;
  total_gb: number;
}

interface HealthMetrics {
  hostname: string;
  os_version: string;
  system_uptime_seconds: number;
  app_uptime_seconds: number;
  cpu_usage_percent: number;
  memory_used_mb: number;
  memory_total_mb: number;
  disks: DiskInfo[];
}

const hostname = document.querySelector<HTMLHeadingElement>("#hostname");
const os = document.querySelector<HTMLParagraphElement>("#os");
const status = document.querySelector<HTMLParagraphElement>("#status");
const cpu = document.querySelector<HTMLDivElement>("#cpu");
const ram = document.querySelector<HTMLDivElement>("#ram");
const systemUptime = document.querySelector<HTMLDivElement>("#sys-uptime");
const appUptime = document.querySelector<HTMLDivElement>("#app-uptime");
const disks = document.querySelector<HTMLUListElement>("#disks");

if (!hostname || !os || !status || !cpu || !ram || !systemUptime || !appUptime || !disks) {
  throw new Error("The dashboard page is missing a required element.");
}

function formatUptime(totalSeconds: number): string {
  if (!Number.isFinite(totalSeconds)) {
    return "--";
  }

  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  return `${hours}h ${minutes}m ${seconds}s`;
}

function renderDisks(items: DiskInfo[]): void {
  disks!.replaceChildren(
    ...items.map((disk) => {
      const item = document.createElement("li");
      const mountPoint = document.createElement("strong");
      mountPoint.textContent = disk.mount_point;
      item.append(
        mountPoint,
        document.createTextNode(
          `: ${disk.available_gb} GB free / ${disk.total_gb} GB`,
        ),
      );
      return item;
    }),
  );
}

async function update(): Promise<void> {
  try {
    const data = await invoke<HealthMetrics>("get_health");
    hostname!.textContent = data.hostname;
    os!.textContent = data.os_version;
    cpu!.textContent = `${data.cpu_usage_percent.toFixed(1)}%`;
    ram!.textContent = `${data.memory_used_mb} / ${data.memory_total_mb} MB`;
    systemUptime!.textContent = formatUptime(data.system_uptime_seconds);
    appUptime!.textContent = formatUptime(data.app_uptime_seconds);
    renderDisks(data.disks);
    status!.textContent = "";
  } catch (error) {
    console.error("Failed to load health metrics:", error);
    status!.textContent = "Unable to load health metrics. See the console for details.";
  }
}

void update();
window.setInterval(() => void update(), 1000);
