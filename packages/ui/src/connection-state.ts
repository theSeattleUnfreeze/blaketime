import type { ErrorCode, Snapshot } from "@blaketime/contracts";
import { receivedStaleAfterMs } from "./use-dashboard";

const blockingErrors: ReadonlySet<ErrorCode> = new Set([
  "unreachable",
  "auth",
  "permission",
  "invalidResponse",
]);

export function headerConnectionState(
  live: Snapshot | null,
  fetchError: unknown,
  receivedAt: number | null,
  now: number,
): Snapshot["state"] | "connecting" {
  if (
    fetchError &&
    (receivedAt == null || now - receivedAt >= receivedStaleAfterMs)
  ) {
    return "disconnected";
  }
  if (live?.error && blockingErrors.has(live.error)) {
    return "disconnected";
  }
  return live?.state ?? "connecting";
}