// =============================================================================
//  outils/generer-licences.mjs : prépare les licences jointes aux zips
//
//  Penderie est construite avec des bibliothèques libres écrites par d'autres
//  personnes. Leurs licences (MIT, Apache 2.0…) demandent de joindre leur texte
//  quand on distribue le programme. Ce script fabrique ces textes, dans
//  packaging/licences/ :
//    - bibliotheques-rust-windows.txt, -macos.txt, -linux.txt : les
//      bibliothèques Rust compilées dans le programme, pour chaque système ;
//    - bibliotheques-javascript.txt : celles de l'interface (Svelte, API de Tauri) ;
//    - empreinte-des-dependances.txt : une « empreinte » des versions utilisées,
//      qui permet de savoir plus tard si les listes sont encore à jour.
//
//  Quand le relancer : après avoir ajouté, retiré ou mis à jour une bibliothèque
//  (Cargo.lock ou package-lock.json modifié). Le script qui fabrique le zip
//  le signale (il lance ce script avec l'option --check).
//
//  Il a besoin de cargo-about, un outil qui lit les licences des bibliothèques
//  Rust. Pour l'installer (une fois) :
//    cargo install cargo-about --locked --features cli
//
//  Usage, depuis le dossier du projet :
//    node outils/generer-licences.mjs           fabrique les listes
//    node outils/generer-licences.mjs --check   dit seulement si elles sont à jour
//                                               (code de sortie 0 : oui, 1 : non)
// =============================================================================

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

// Le dossier du projet : celui qui contient le dossier « outils ».
const projectDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
// Le dossier où les listes sont écrites.
const licencesDir = path.join(projectDir, "packaging", "licences");
// Le fichier qui garde l'empreinte des bibliothèques.
const fingerprintFile = path.join(licencesDir, "empreinte-des-dependances.txt");

// Les systèmes, et les « cibles » de compilation Rust de chacun (une cible =
// un système + un type de processeur). Le Mac a deux cibles : la version Mac
// est un programme « universel », qui contient les deux.
const SYSTEMS = [
  { id: "windows", label: "Windows", targets: ["x86_64-pc-windows-msvc"] },
  { id: "macos", label: "macOS", targets: ["aarch64-apple-darwin", "x86_64-apple-darwin"] },
  { id: "linux", label: "Linux", targets: ["x86_64-unknown-linux-gnu"] },
];

// Le paragraphe d'explication en tête de chaque liste.
const INTRO = [
  "Penderie est construite avec des bibliothèques libres (« open source »)",
  "écrites par d'autres personnes. Leurs licences autorisent à les utiliser,",
  "les copier et les distribuer, à condition de joindre leur texte : le voici.",
];

// -----------------------------------------------------------------------------
//  L'empreinte des bibliothèques
// -----------------------------------------------------------------------------

/**
 * Calcule une empreinte (SHA-256) de la liste « nom + version » de toutes les
 * bibliothèques Rust (Cargo.lock) et JavaScript (package-lock.json). Elle change
 * dès qu'une bibliothèque est ajoutée, retirée ou mise à jour, mais pas quand
 * seule la version de Penderie change.
 */
function dependencyFingerprint() {
  const lines = [];
  // Cargo.lock : une suite de blocs « [[package]] » avec name = "…" et version = "…".
  // (Sous Windows, Git peut terminer les lignes par CRLF : on les ramène à LF.)
  const cargoLock = readFileSync(path.join(projectDir, "src-tauri", "Cargo.lock"), "utf8").replace(/\r\n/g, "\n");
  for (const block of cargoLock.split("[[package]]").slice(1)) {
    const name = block.match(/^name = "(.+)"$/m)?.[1];
    const version = block.match(/^version = "(.+)"$/m)?.[1];
    // Penderie elle-même n'est pas une bibliothèque : on l'ignore.
    if (name && name !== "penderie") lines.push(`cargo ${name} ${version}`);
  }
  // package-lock.json : la liste « packages », sauf l'entrée vide (Penderie elle-même).
  const npmLock = JSON.parse(readFileSync(path.join(projectDir, "package-lock.json"), "utf8"));
  for (const [key, info] of Object.entries(npmLock.packages ?? {})) {
    if (key !== "") lines.push(`npm ${key} ${info.version ?? ""}`);
  }
  // Toujours dans le même ordre, pour que l'empreinte ne dépende que du contenu.
  lines.sort();
  return createHash("sha256").update(lines.join("\n") + "\n").digest("hex");
}

/** Lit l'empreinte enregistrée lors de la dernière génération (ou null). */
function savedFingerprint() {
  if (!existsSync(fingerprintFile)) return null;
  // La dernière ligne qui ne commence pas par « # ».
  const lines = readFileSync(fingerprintFile, "utf8").split(/\r?\n/).filter((l) => l.trim() && !l.startsWith("#"));
  return lines.at(-1)?.trim() ?? null;
}

// -----------------------------------------------------------------------------
//  Les bibliothèques Rust
// -----------------------------------------------------------------------------

/** Lance une commande et renvoie ce qu'elle affiche ; arrête tout en cas d'échec. */
function run(command, args) {
  return execFileSync(command, args, {
    cwd: projectDir,
    encoding: "utf8",
    // La réponse de cargo-about peut peser plusieurs mégaoctets.
    maxBuffer: 256 * 1024 * 1024,
    // Les messages d'avancement (sortie d'erreur) restent visibles dans le terminal.
    stdio: ["ignore", "pipe", "inherit"],
  });
}

/** Demande à cargo-about les licences des bibliothèques compilées pour ces cibles. */
function cargoAbout(targets) {
  const args = [
    "about", "generate", "--format", "json",
    // --offline : lit seulement les fichiers déjà téléchargés (pas d'internet) ;
    // --locked : utilise exactement les versions de Cargo.lock.
    "--offline", "--locked",
    "--manifest-path", path.join(projectDir, "src-tauri", "Cargo.toml"),
    "--config", path.join(licencesDir, "about.toml"),
  ];
  for (const target of targets) args.push("--target", target);
  return JSON.parse(run("cargo", args));
}

/** Fabrique le texte de la liste Rust d'un système. */
function rustListText(system, about) {
  // Les bibliothèques, triées par nom puis par version.
  const crates = about.crates
    .map((c) => ({ name: c.package.name, version: c.package.version, license: c.license }))
    .sort((a, b) => a.name.localeCompare(b.name, "en") || a.version.localeCompare(b.version, "en"));
  // Le résumé : combien de bibliothèques par licence retenue.
  const summary = about.overview.map((o) => `${o.id} (${o.count})`).join(", ");
  const out = [];
  out.push(`Penderie : bibliothèques Rust de la version ${system.label}`);
  out.push("=".repeat(out[0].length));
  out.push("");
  out.push(...INTRO);
  out.push("");
  out.push("Le code source de chacune est publié sur crates.io, à l'adresse");
  out.push("https://crates.io/crates/<nom>/<version>.");
  out.push("");
  out.push("S'ajoutent, sans figurer dans la liste ci-dessous :");
  out.push("- la bibliothèque standard de Rust, présente dans tout programme Rust");
  out.push("  (licence MIT ou Apache-2.0, au choix) ;");
  out.push("- SQLite, le moteur de la base de données, inclus par libsqlite3-sys");
  out.push("  (domaine public : il n'a pas de licence à joindre) ;");
  if (system.id === "windows") {
    out.push("- le chargeur WebView2 de Microsoft, inclus par webview2-com-sys :");
    out.push("  voir le fichier microsoft-webview2-sdk.txt ;");
  }
  out.push("- le modèle de détourage u2netp : voir modele-u2netp-Apache-2.0.txt.");
  out.push("");
  out.push(`${crates.length} bibliothèques. Licences retenues : ${summary}.`);
  out.push("Quand une bibliothèque laisse le choix entre plusieurs licences (« OR »),");
  out.push("Penderie l'utilise sous la licence MIT si elle est proposée, sinon sous");
  out.push("Apache-2.0, sinon sous la suivante : c'est le texte de celle-là qui est joint.");
  out.push("");
  out.push("Liste des bibliothèques (nom, version, licence)");
  out.push("-".repeat(46));
  for (const c of crates) out.push(`${c.name} ${c.version} : ${c.license}`);
  out.push("");
  out.push("");
  out.push("Textes des licences");
  out.push("===================");
  about.licenses.forEach((licence, index) => {
    // Les bibliothèques qui utilisent ce texte précis.
    const users = licence.used_by
      .map((u) => `${u.crate.name} ${u.crate.version}`)
      .sort((a, b) => a.localeCompare(b, "en"));
    out.push("");
    out.push(`[${index + 1}] ${licence.name} (${licence.id})`);
    out.push(`Pour : ${users.join(", ")}`);
    out.push("-".repeat(72));
    out.push(licence.text.replace(/\r\n/g, "\n").trimEnd());
  });
  return out.join("\n") + "\n";
}

// -----------------------------------------------------------------------------
//  Les bibliothèques JavaScript
// -----------------------------------------------------------------------------

/**
 * Compile l'interface (sans rien écrire sur le disque) et renvoie les noms des
 * paquets npm dont du code se retrouve réellement dans le résultat. Les outils
 * de compilation (Vite, TypeScript…) n'y sont pas : ils ne sont pas livrés.
 */
async function bundledNpmPackages() {
  // Vite est installé dans node_modules par « npm install ».
  const { build } = await import("vite");
  const moduleIds = new Set();
  await build({
    root: projectDir,
    logLevel: "silent",
    // write: false : la compilation reste en mémoire, dist/ n'est pas touché.
    build: { write: false, emptyOutDir: false },
    plugins: [
      {
        name: "penderie-liste-des-modules",
        // Appelé à la fin de la compilation, avec les fichiers produits.
        generateBundle(_options, bundle) {
          for (const item of Object.values(bundle)) {
            if (item.type !== "chunk") continue;
            for (const id of item.moduleIds ?? Object.keys(item.modules ?? {})) moduleIds.add(id);
          }
        },
      },
    ],
  });
  // Un module de node_modules a un chemin « …/node_modules/<paquet>/… » (ou
  // « …/node_modules/@groupe/<paquet>/… »).
  const packages = new Set();
  for (const id of moduleIds) {
    const match = id.replace(/\\/g, "/").match(/\/node_modules\/((?:@[^/]+\/)?[^/]+)\//);
    if (match) packages.add(match[1]);
  }
  return [...packages].sort((a, b) => a.localeCompare(b, "en"));
}

/** Fabrique le texte de la liste JavaScript. */
function javascriptListText(packageNames) {
  const out = [];
  out.push("Penderie : bibliothèques JavaScript de l'interface");
  out.push("=".repeat(out[0].length));
  out.push("");
  out.push(...INTRO);
  out.push("");
  out.push("Le code source de chacune est publié sur npmjs.com, à l'adresse");
  out.push("https://www.npmjs.com/package/<nom>.");
  out.push("");
  out.push("S'ajoutent les polices de caractères Inter et Space Grotesk (licence SIL");
  out.push("Open Font License 1.1) : voir police-inter-OFL.txt et police-space-grotesk-OFL.txt.");
  out.push("");
  const details = [];
  for (const name of packageNames) {
    const dir = path.join(projectDir, "node_modules", ...name.split("/"));
    const info = JSON.parse(readFileSync(path.join(dir, "package.json"), "utf8"));
    out.push(`${name} ${info.version} : ${info.license}`);
    // Les fichiers de licence du paquet (LICENSE, LICENSE.md, LICENSE-MIT…).
    const files = readdirSync(dir).filter((f) => /^(licen[cs]e|copying)/i.test(f)).sort();
    if (files.length === 0) throw new Error(`Aucun fichier de licence trouvé pour ${name} (${dir}).`);
    for (const file of files) {
      details.push("");
      details.push(`[${name} ${info.version} : ${file}]`);
      details.push("-".repeat(72));
      details.push(readFileSync(path.join(dir, file), "utf8").replace(/\r\n/g, "\n").trimEnd());
    }
  }
  out.push("");
  out.push("");
  out.push("Textes des licences");
  out.push("===================");
  out.push(...details);
  return out.join("\n") + "\n";
}

// -----------------------------------------------------------------------------
//  Le programme principal
// -----------------------------------------------------------------------------

const current = dependencyFingerprint();

// Option --check : on compare seulement les empreintes.
if (process.argv.includes("--check")) {
  if (savedFingerprint() === current) {
    console.log("Listes de licences : à jour.");
    process.exit(0);
  }
  console.log("Listes de licences : PAS à jour (des bibliothèques ont changé depuis leur génération).");
  console.log("Pour les refaire : node outils/generer-licences.mjs  (voir docs/COMPRENDRE_LE_PROJET.md).");
  process.exit(1);
}

// Télécharge (si besoin) les bibliothèques Rust de TOUS les systèmes : cargo-about
// travaille ensuite sans internet (--offline) et doit trouver leurs fichiers.
console.log("Bibliothèques Rust : téléchargement de celles qui manquent…");
run("cargo", ["fetch", "--locked", "--manifest-path", path.join(projectDir, "src-tauri", "Cargo.toml")]);

for (const system of SYSTEMS) {
  console.log(`Bibliothèques Rust, version ${system.label}…`);
  const file = path.join(licencesDir, `bibliotheques-rust-${system.id}.txt`);
  writeFileSync(file, rustListText(system, cargoAbout(system.targets)));
  console.log(`  écrit : ${path.relative(projectDir, file)}`);
}

console.log("Bibliothèques JavaScript (compilation de l'interface en mémoire)…");
const jsFile = path.join(licencesDir, "bibliotheques-javascript.txt");
writeFileSync(jsFile, javascriptListText(await bundledNpmPackages()));
console.log(`  écrit : ${path.relative(projectDir, jsFile)}`);

writeFileSync(
  fingerprintFile,
  [
    "# Empreinte des bibliothèques (Rust et JavaScript) utilisées quand les listes",
    "# de licences de ce dossier ont été fabriquées par outils/generer-licences.mjs.",
    "# Si une bibliothèque change, l'empreinte change : la fabrication du zip le signale.",
    current,
    "",
  ].join("\n"),
);
console.log(`Empreinte enregistrée : ${current}`);
