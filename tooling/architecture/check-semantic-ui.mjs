import fs from "node:fs";
import path from "node:path";
import process from "node:process";

const repositoryRoot = path.resolve(import.meta.dirname, "../..");
const sourceRoot = path.join(repositoryRoot, "src");
const tokenRoot = path.join(sourceRoot, "styles", "tokens");
const sourceExtensions = new Set([".css", ".ts", ".tsx"]);
const rawColorPattern = /(?:#[\da-f]{3,8}\b|(?:rgb|hsl|oklch|lab|lch)\s*\()/giu;
const rawPaletteUtilityPattern =
  /\b(?:bg|text|border|ring|fill|stroke)-(?:slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-\d{2,3}\b/gu;

function walk(directory) {
  return fs.readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const entryPath = path.join(directory, entry.name);

    if (entry.isDirectory()) {
      return walk(entryPath);
    }

    return [entryPath];
  });
}

const violations = [];

for (const filePath of walk(sourceRoot)) {
  if (
    filePath.startsWith(tokenRoot) ||
    !sourceExtensions.has(path.extname(filePath))
  ) {
    continue;
  }

  const source = fs.readFileSync(filePath, "utf8");
  const rawColors = source.match(rawColorPattern) ?? [];
  const rawUtilities = source.match(rawPaletteUtilityPattern) ?? [];

  for (const value of [...rawColors, ...rawUtilities]) {
    violations.push(
      `${path.relative(repositoryRoot, filePath)}: raw color "${value}"`,
    );
  }
}

if (violations.length > 0) {
  process.stderr.write(
    `Semantic UI token violations:\n${violations
      .map((violation) => `- ${violation}`)
      .join("\n")}\n`,
  );
  process.exit(1);
}

process.stdout.write("Semantic UI token boundaries are valid.\n");
