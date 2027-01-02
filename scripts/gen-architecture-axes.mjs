#!/usr/bin/env node
/**
 * Generates docs/architecture-axes.md: where every part of the 4 architecture axes
 * (Backend / Faceplate / LCD / Device Shell, DES-004) lives on disk.
 *
 * Everything is derived from model/plugin manifests, publish targets and the plugins'
 * own import statements, so the document cannot drift from the code.
 *
 * Usage:
 *   node scripts/gen-architecture-axes.mjs           # rewrite the document
 *   node scripts/gen-architecture-axes.mjs --check   # exit 1 if the document is stale
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const DOC_REL = "docs/architecture-axes.md";

const AXES = [
  { kind: "backend", dir: "backends", title: "Trục 1: Backend", role: "Lõi tính toán và máy trạng thái phím", api: "createBackend(opts)" },
  { kind: "faceplate", dir: "faceplates", title: "Trục 2: Faceplate", role: "Vỏ máy, phím, nhãn in; chừa khe `<lcd-slot>`", api: "mountFaceplate(hostEl, ctx)" },
  { kind: "lcd", dir: "lcds", title: "Trục 3: LCD", role: "Vẽ màn hình từ `DisplayFrame`", api: "mountLcd(lcdSlotEl, ctx)" },
  { kind: "shell", dir: "shells", title: "Trục 4: Device Shell", role: "Bố cục theo thiết bị, dùng chung mọi dòng máy", api: "mountShell(rootEl, ctx)" },
];

// Code outside the plugin folders that the axes rely on. A missing path fails generation.
const SHARED = [
  ["packages/contracts/src", "Hợp đồng giao diện 4 trục và JSON Schema"],
  ["packages/composer/src", "`CalcComposer`: lắp 4 trục, đổi nóng từng trục; `PluginRegistry`"],
  ["packages/web-sdk/src", "SDK nạp WASM cho backend `rust-wasm-v1`"],
  ["crates/casio-core/src", "Lõi tính toán Rust (kernel, parser, controller, modes)"],
  ["crates/casio-wasm/src", "Cầu nối `casio-core` sang WebAssembly"],
  ["crates/casio-ffi/src", "Cầu nối `casio-core` sang C ABI cho ứng dụng native"],
  ["casio-fx580vnx-ui-spec/src/faceplate-renderer.js", "Bộ vẽ vỏ máy dùng chung cho các Faceplate fx-580VN X"],
  ["casio-fx580vnx-ui-spec/src/lcd-renderer.js", "Thanh trạng thái, MENU và màn hình lỗi dạng SVG"],
  ["casio-fx580vnx-ui-spec/src/svg-lcd.mjs", "LCD dạng SVG dùng chung cho STN Classic và STN Math2D"],
  ["casio-fx580vnx-ui-spec/src/lcd-pixel-engine", "Bộ vẽ LCD khớp từng pixel 194×73"],
  ["casio-fx580vnx-ui-spec/02-extracted-blueprint", "Số đo, bảng màu, ma trận phím, font và biểu tượng LCD"],
  ["casio-fx580vnx-ui-spec/03-svg-glyphs", "Ký hiệu phím dạng vector"],
  ["casio-fx580vnx-kb/02-core-data", "SSOT: phím, chế độ, hằng số, mã lỗi"],
  ["publish-targets", "Cấu hình xuất bản: chọn bộ phận nào vào ứng dụng nào"],
  ["tools/build-target.mjs", "Đóng gói một publish target vào `dist/apps/<target>/`"],
  ["tools/workbench", "Thử riêng từng LCD, Faceplate, Shell"],
  ["apps/web-pwa", "Trang web tối giản khởi động `CalcComposer`"],
];

const abs = (rel) => path.join(ROOT, rel);
const readJson = (rel) => JSON.parse(fs.readFileSync(abs(rel), "utf8"));
const subdirs = (rel) =>
  fs.existsSync(abs(rel))
    ? fs.readdirSync(abs(rel), { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name).sort()
    : [];
const link = (rel) => `[\`${rel}\`](../${rel})`;
const cell = (text) => String(text).replace(/\|/g, "\\|");
const nameOf = (id) => id.split("/").pop();

/** Repo files a plugin imports from outside its own folder (contracts excluded: every plugin uses them). */
function sharedImports(dirRel, entry) {
  const entryRel = path.posix.join(dirRel, entry);
  const source = fs.readFileSync(abs(entryRel), "utf8");
  const found = [...source.matchAll(/(?:\bfrom|^\s*import)\s*["'](\.[^"']+)["']/gm)]
    .map((m) => path.posix.join(path.posix.dirname(entryRel), m[1]))
    .filter((rel) => !rel.startsWith(`${dirRel}/`) && !rel.startsWith("packages/contracts/"));
  return [...new Set(found)].sort();
}

function readPlugin(dirRel) {
  const manifest = readJson(`${dirRel}/plugin.manifest.json`);
  return { dirRel, manifest, shared: sharedImports(dirRel, manifest.entry) };
}

function collect() {
  const models = subdirs("models").map((dir) => ({ dir, manifest: readJson(`models/${dir}/model.manifest.json`) }));
  const plugins = Object.fromEntries(
    AXES.map(({ kind, dir }) => [
      kind,
      kind === "shell"
        ? subdirs("shells").map((name) => readPlugin(`shells/${name}`))
        : models.flatMap((m) => subdirs(`models/${m.dir}/${dir}`).map((name) => readPlugin(`models/${m.dir}/${dir}/${name}`))),
    ])
  );
  const targets = fs.readdirSync(abs("publish-targets")).filter((f) => f.endsWith(".json")).sort()
    .map((f) => ({ rel: `publish-targets/${f}`, config: readJson(`publish-targets/${f}`) }));
  return { models, plugins, targets };
}

function renderTree({ models, plugins }) {
  const lines = ["casio-emulator/"];
  const walk = (nodes, prefix) =>
    nodes.forEach(([label, children = []], i) => {
      const last = i === nodes.length - 1;
      lines.push(`${prefix}${last ? "└── " : "├── "}${label}`);
      walk(children, prefix + (last ? "    " : "│   "));
    });
  const files = (dirRel) => fs.readdirSync(abs(dirRel)).sort().map((f) => [f]);
  const axisNode = (modelDir, axis) => [
    `${axis.dir}/  # ${axis.title}`,
    plugins[axis.kind].filter((p) => p.dirRel.startsWith(`models/${modelDir}/`)).map((p) => [`${nameOf(p.dirRel)}/`, files(p.dirRel)]),
  ];
  walk(
    [
      ["models/", models.map((m) => [`${m.dir}/  # ${m.manifest.displayName}`, [["model.manifest.json"], ...AXES.slice(0, 3).map((a) => axisNode(m.dir, a))]])],
      [`shells/  # ${AXES[3].title}`, plugins.shell.map((p) => [`${nameOf(p.dirRel)}/`, files(p.dirRel)])],
    ],
    ""
  );
  return lines.join("\n");
}

function renderDoc() {
  const data = collect();
  const { models, plugins, targets } = data;
  const defaults = new Set(models.flatMap((m) => Object.values(m.manifest.defaultPlugins)));
  const out = [
    "# Cấu trúc thư mục 4 trục kiến trúc",
    "",
    "<!-- TỆP SINH TỰ ĐỘNG bởi scripts/gen-architecture-axes.mjs. Không sửa tay. -->",
    "",
    "Máy tính được lắp từ 4 trục độc lập, mỗi trục đổi được riêng mà không mất phép tính đang bấm (xem [DES-004](./design/DES-004-2027-01-01-modular-multi-model-composable-platform.md)).",
    "",
    "**Cập nhật:** sau khi thêm, xóa, đổi tên hoặc sửa manifest của một bộ phận, chạy `npm run docs:axes`. `npm run test:platform` báo lỗi nếu tệp này đã cũ.",
    "",
    "## Tổng quan",
    "",
    "| Trục | Vai trò | Thư mục | Hàm khởi tạo | Số bộ phận |",
    "| --- | --- | --- | --- | :---: |",
    ...AXES.map((a) => `| ${a.title} | ${a.role} | \`${a.kind === "shell" ? "shells/" : `models/<dòng-máy>/${a.dir}/`}\` | \`${a.api}\` | ${plugins[a.kind].length} |`),
    "",
    "## Cây thư mục",
    "",
    "```text",
    renderTree(data),
    "```",
    "",
    "Mỗi bộ phận gồm `plugin.manifest.json` (khai báo) và `index.mjs` (mã chạy).",
    "",
  ];
  for (const axis of AXES) {
    const isShell = axis.kind === "shell";
    out.push(
      `## ${axis.title}`,
      "",
      `| Bộ phận | Tên hiển thị |${isShell ? "" : " Mặc định của dòng máy |"} Mã dùng chung mà nó gọi |`,
      `| --- | --- |${isShell ? "" : " :---: |"} --- |`,
      ...plugins[axis.kind].map(({ dirRel, manifest, shared }) =>
        `| ${link(dirRel)} | ${cell(manifest.displayName)} |${isShell ? "" : ` ${defaults.has(manifest.id) ? "✓" : ""} |`} ${shared.map(link).join("<br>") || "Không"} |`
      ),
      ""
    );
  }
  out.push(
    "## Mã dùng chung ngoài 4 trục",
    "",
    "| Đường dẫn | Nội dung |",
    "| --- | --- |",
    ...SHARED.map(([rel, note]) => {
      if (!fs.existsSync(abs(rel))) throw new Error(`SHARED path no longer exists: ${rel} (update scripts/gen-architecture-axes.mjs)`);
      return `| ${link(rel)} | ${note} |`;
    }),
    "",
    "## Bộ phận nào nằm trong ứng dụng nào",
    "",
    "`●` là bộ phận chạy khi mở ứng dụng, `○` là bộ phận có sẵn để chuyển sang.",
    "",
    `| Bộ phận | ${targets.map((t) => `[${t.config.targetId}](../${t.rel})`).join(" | ")} |`,
    `| --- | ${targets.map(() => ":---:").join(" | ")} |`,
    ...AXES.flatMap((axis) =>
      plugins[axis.kind].map(({ manifest: { id } }) => {
        const marks = targets.map(({ config }) =>
          config.defaultSelection[axis.kind] === id ? "●" : config.include[axis.dir].includes(id) ? "○" : ""
        );
        return `| \`${id}\` | ${marks.join(" | ")} |`;
      })
    ),
    ""
  );
  return out.join("\n");
}

const next = renderDoc();
const docPath = abs(DOC_REL);
if (process.argv.includes("--check")) {
  const current = fs.existsSync(docPath) ? fs.readFileSync(docPath, "utf8") : "";
  if (current !== next) {
    console.error(`[docs:axes] FAIL: ${DOC_REL} is stale. Run: npm run docs:axes`);
    process.exit(1);
  }
  console.log(`[docs:axes] PASS: ${DOC_REL} matches the manifests.`);
} else {
  fs.writeFileSync(docPath, next, "utf8");
  console.log(`[docs:axes] WROTE ${DOC_REL}`);
}
