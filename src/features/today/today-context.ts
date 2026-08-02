import type { ListOccurrencesRequestViewModel } from "@/types/generated/list-occurrences-request-view-model";

export function getTodayRequest(): ListOccurrencesRequestViewModel {
  const profileTimezone =
    Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC";

  return {
    profileTimezone,
    weekStart: "monday",
  };
}

export function getCurrentLocalDate(): string {
  const now = new Date();
  const year = now.getFullYear();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");

  return `${year}-${month}-${day}`;
}
