import { RouterProvider } from "react-router-dom";

import { QueryProvider } from "@/app/providers/query-provider";
import { router } from "@/app/router/router";
import { ForgeMotionProvider } from "@/styles/motion/motion-provider";

export function AppProviders() {
  return (
    <QueryProvider>
      <ForgeMotionProvider>
        <RouterProvider router={router} />
      </ForgeMotionProvider>
    </QueryProvider>
  );
}
