import type { AppInfo, Snapshot } from "@blaketime/contracts";
export interface DashboardClient {
  getInfo(signal?: AbortSignal): Promise<AppInfo>;
  getSnapshot(signal?: AbortSignal): Promise<Snapshot>;
  check(signal?: AbortSignal): Promise<void>;
  chooseConfig?: (signal?: AbortSignal) => Promise<void>;
}
