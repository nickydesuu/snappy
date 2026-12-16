// Publica una versión nueva:  npm run release -- 0.2.0
//
// 1. Pone la versión en package.json, Cargo.toml, Cargo.lock y tauri.conf.json.
// 2. Crea el commit y la etiqueta vX.Y.Z y los sube a GitHub.
// 3. La GitHub Action "Release" compila, firma y publica el instalador;
//    las apps instaladas lo detectan desde Ajustes → Actualizaciones.

import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const version = process.argv[2];
if (!/^\d+\.\d+\.\d+$/.test(version ?? "")) {
  console.error("Uso: npm run release -- <versión>   (por ejemplo 0.2.0)");
  process.exit(1);
}

const git = (...args) => execFileSync("git", args, { stdio: "inherit" });
const edit = (file, fn) => writeFileSync(file, fn(readFileSync(file, "utf8")));

if (execFileSync("git", ["status", "--porcelain"]).toString().trim()) {
  console.error("Hay cambios sin guardar en git: haz commit antes de publicar.");
  process.exit(1);
}

edit("package.json", (s) => s.replace(/"version": "[^"]+"/, `"version": "${version}"`));
edit("src-tauri/tauri.conf.json", (s) => s.replace(/"version": "[^"]+"/, `"version": "${version}"`));
edit("src-tauri/Cargo.toml", (s) => s.replace(/^version = "[^"]+"/m, `version = "${version}"`));
edit("src-tauri/Cargo.lock", (s) =>
  s.replace(/(name = "snappy"\r?\nversion = )"[^"]+"/, `$1"${version}"`),
);

git("add", "package.json", "src-tauri/tauri.conf.json", "src-tauri/Cargo.toml", "src-tauri/Cargo.lock");
git("commit", "-m", `release: v${version}`);
git("tag", "-a", `v${version}`, "-m", `Snappy v${version}`); // anotada: --follow-tags solo sube estas
git("push", "--follow-tags");

console.log(`\nv${version} subida. La Release aparecerá en GitHub en unos minutos.`);
