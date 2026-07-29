import {
  MotionConfig,
  motion,
  useReducedMotion,
  type HTMLMotionProps,
} from "framer-motion";
import type { PropsWithChildren } from "react";

import { motionTransitions, motionVariants } from "./presets";

export function ForgeMotionProvider({ children }: PropsWithChildren) {
  return (
    <MotionConfig reducedMotion="user" transition={motionTransitions.standard}>
      {children}
    </MotionConfig>
  );
}

type MotionSurfaceProps = Omit<
  HTMLMotionProps<"div">,
  "animate" | "exit" | "initial" | "transition" | "variants"
>;

export function MotionSurface(props: MotionSurfaceProps) {
  const shouldReduceMotion = useReducedMotion();

  return (
    <motion.div
      initial={shouldReduceMotion ? false : "hidden"}
      animate="visible"
      variants={motionVariants.surfaceEnter}
      transition={motionTransitions.standard}
      {...props}
    />
  );
}
