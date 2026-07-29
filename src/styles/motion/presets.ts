import type { Transition } from "framer-motion";

export const motionTransitions = {
  instant: { duration: 0 },
  micro: { duration: 0.12, ease: [0.2, 0, 0, 1] },
  standard: { duration: 0.18, ease: [0.2, 0, 0, 1] },
  layout: { duration: 0.24, ease: [0.2, 0, 0, 1] },
  ambient: { duration: 8, ease: "linear", repeat: Infinity },
  ceremony: { duration: 0.8, ease: [0.16, 1, 0.3, 1] },
} as const satisfies Record<string, Transition>;

export const motionVariants = {
  surfaceEnter: {
    hidden: { opacity: 0, y: 6 },
    visible: { opacity: 1, y: 0 },
  },
} as const;
