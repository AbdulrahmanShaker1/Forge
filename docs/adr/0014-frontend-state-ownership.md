# ADR 0014: Frontend state ownership

**Status:** Accepted. SQLite remains canonical, TanStack Query owns cached Tauri query results and mutation invalidation, Zustand holds only ephemeral cross-route interaction state, React local state handles component-local interaction, and React Hook Form with Zod manages editor state; no frontend store may duplicate canonical habit, occurrence, progress, streak, or consistency rules.
