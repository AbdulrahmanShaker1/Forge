/** @type {import('dependency-cruiser').IConfiguration} */
module.exports = {
  forbidden: [
    {
      name: "no-circular",
      severity: "error",
      comment: "Module cycles obscure ownership and initialization order.",
      from: {},
      to: { circular: true },
    },
    {
      name: "ui-does-not-depend-on-features",
      severity: "error",
      comment: "Source-owned shadcn primitives must remain feature-agnostic.",
      from: { path: "^src/components/ui/" },
      to: { path: "^src/features/" },
    },
    {
      name: "features-use-public-entry-points",
      severity: "error",
      comment:
        "A feature may import another feature only through that feature's index.",
      from: { path: "^src/features/([^/]+)/" },
      to: {
        path: "^src/features/([^/]+)/",
        pathNot: [
          "^src/features/$1/",
          "^src/features/[^/]+/index\\.(?:ts|tsx)$",
        ],
      },
    },
    {
      name: "features-do-not-reach-native-adapters",
      severity: "error",
      comment:
        "Features use typed query/command facades, never native or database adapters.",
      from: { path: "^src/features/" },
      to: {
        path: "^src/infrastructure/(?:database|native|tauri)/",
      },
    },
    {
      name: "shared-code-does-not-depend-on-features",
      severity: "error",
      comment:
        "Shared UI, domain, styles, and types cannot depend on features.",
      from: {
        path: "^src/(?:components|domain|styles|types)/",
      },
      to: { path: "^src/features/" },
    },
    {
      name: "features-use-central-motion",
      severity: "error",
      comment:
        "Feature code uses Forge motion wrappers and cannot define Framer transitions.",
      from: { path: "^src/features/" },
      to: { path: "^node_modules/framer-motion/" },
    },
  ],
  options: {
    doNotFollow: {
      path: "node_modules",
    },
    tsConfig: {
      fileName: "tsconfig.json",
    },
    enhancedResolveOptions: {
      exportsFields: ["exports"],
    },
    reporterOptions: {
      text: {
        highlightFocused: true,
      },
    },
  },
};
