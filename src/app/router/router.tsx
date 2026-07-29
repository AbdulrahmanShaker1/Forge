import { createHashRouter, Navigate } from "react-router-dom";

import { TodayPage } from "@/features/today";
import { RouteErrorPage } from "@/app/router/route-error-page";

export const router = createHashRouter([
  {
    path: "/",
    element: <Navigate to="/today" replace />,
    errorElement: <RouteErrorPage />,
  },
  {
    path: "/today",
    element: <TodayPage />,
    errorElement: <RouteErrorPage />,
  },
  {
    path: "*",
    element: <RouteErrorPage />,
  },
]);
