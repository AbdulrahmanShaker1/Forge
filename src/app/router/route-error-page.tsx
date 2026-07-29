import { isRouteErrorResponse, Link, useRouteError } from "react-router-dom";

import {
  Button,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from "@/components/ui";

export function RouteErrorPage() {
  const error = useRouteError();
  const message = isRouteErrorResponse(error)
    ? `${error.status} ${error.statusText}`
    : "This Forge view is not available.";

  return (
    <main className="bg-background text-foreground grid min-h-screen place-items-center p-8">
      <Card className="w-full max-w-lg">
        <CardHeader>
          <CardTitle>Nothing here yet</CardTitle>
        </CardHeader>
        <CardContent className="space-y-4">
          <p className="text-muted-foreground text-sm">{message}</p>
          <Button asChild>
            <Link to="/today">Return to Today</Link>
          </Button>
        </CardContent>
      </Card>
    </main>
  );
}
