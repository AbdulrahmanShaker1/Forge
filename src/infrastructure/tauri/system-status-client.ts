import { invoke } from "@tauri-apps/api/core";
import { z } from "zod";

import type { SystemStatusViewModel } from "@/types/generated/system-status-view-model";

const systemStatusSchema: z.ZodType<SystemStatusViewModel> = z.object({
  databaseStatus: z.literal("ready"),
  schemaVersion: z.number().int().positive(),
});

export async function getSystemStatus(): Promise<SystemStatusViewModel> {
  const payload: unknown = await invoke("get_system_status");
  return systemStatusSchema.parse(payload);
}
