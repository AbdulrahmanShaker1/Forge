import { create } from "zustand";

type InteractionState = {
  proofMessage: string | null;
  setProofMessage: (message: string) => void;
  clearProofMessage: () => void;
};

/*
 * This store is intentionally limited to ephemeral interaction state.
 * Persisted or Tauri-backed data belongs in TanStack Query, never Zustand.
 */
export const useInteractionStore = create<InteractionState>((set) => ({
  proofMessage: null,
  setProofMessage: (proofMessage) => {
    set({ proofMessage });
  },
  clearProofMessage: () => {
    set({ proofMessage: null });
  },
}));
