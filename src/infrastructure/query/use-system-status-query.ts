import { useQuery } from "@tanstack/react-query";

import { getSystemStatus } from "@/infrastructure/tauri/system-status-client";

const systemStatusQueryKey = ["system-status"] as const;

export function useSystemStatusQuery() {
  return useQuery({
    queryKey: systemStatusQueryKey,
    queryFn: getSystemStatus,
    staleTime: Number.POSITIVE_INFINITY,
  });
}
