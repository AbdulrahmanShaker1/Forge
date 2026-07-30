import { useSystemStatusQuery } from "@/infrastructure/query/use-system-status-query";

export function DatabaseStatus() {
  const status = useSystemStatusQuery();

  if (status.isPending) {
    return (
      <p data-testid="database-status" role="status">
        Checking SQLite…
      </p>
    );
  }

  if (status.isError) {
    return (
      <p data-testid="database-status" role="alert">
        SQLite status unavailable
      </p>
    );
  }

  return (
    <p data-testid="database-status" role="status">
      SQLite {status.data.databaseStatus} · schema {status.data.schemaVersion}
    </p>
  );
}
