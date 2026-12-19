// Builds dist/ with wasm-pack, once per kind of consumer:
//   bundler  ESM that imports the .wasm, for Vite, webpack, Rollup...
//   node     CommonJS that reads the .wasm from disk, for Node
//   web      ESM with an async init(), for a browser without a bundler
// package.json's "exports" picks between them.

import { execFileSync } from "node:child_process";
import { renameSync, rmSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const dev = process.argv.includes("--dev");

rmSync(`${root}dist`, { recursive: true, force: true });
for (const target of ["bundler", "nodejs", "web"]) {
  const dir = target === "nodejs" ? "node" : target;
  execFileSync(
    "wasm-pack",
    ["build", root, dev ? "--dev" : "--release", "--target", target,
      "--out-dir", `dist/${dir}`, "--out-name", "kenning", "--no-pack"],
    { stdio: "inherit" },
  );
  // wasm-pack writes a .gitignore of "*", which would also keep npm from
  // packing the folder.
  rmSync(`${root}dist/${dir}/.gitignore`, { force: true });
}
// The package is "type": "module", so Node needs to be told the CommonJS
// build is CommonJS.
renameSync(`${root}dist/node/kenning.js`, `${root}dist/node/kenning.cjs`);
