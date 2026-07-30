import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui";
import { DatabaseStatus } from "@/features/today/components/database-status";
import { ToolchainForm } from "@/features/today/components/toolchain-form";
import { MotionSurface } from "@/styles/motion/motion-provider";

export function TodayPage() {
  return (
    <main className="bg-background text-foreground min-h-screen px-12 py-10">
      <MotionSurface className="mx-auto max-w-3xl space-y-8">
        <header className="space-y-2">
          <p className="text-primary text-sm font-medium tracking-wide">
            Into the Forge
          </p>
          <h1 className="text-4xl font-semibold tracking-tight">Today</h1>
          <p className="text-muted-foreground max-w-2xl">
            Phase 0 verifies the desktop shell and frontend architecture. Habit
            persistence arrives with the next vertical slice.
          </p>
        </header>

        <Card>
          <CardHeader>
            <CardTitle>System status</CardTitle>
          </CardHeader>
          <CardContent>
            <DatabaseStatus />
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Toolchain proof</CardTitle>
            <CardDescription>
              React Hook Form, Zod, shadcn/ui, Zustand, semantic Tailwind
              tokens, and centralized motion are connected.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <ToolchainForm />
          </CardContent>
        </Card>
      </MotionSurface>
    </main>
  );
}
