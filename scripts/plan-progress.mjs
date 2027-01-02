#!/usr/bin/env node
/**
 * Measures the progress of PLAN-006 by running tests/lcd-e2e/rev008-checks.mjs against the real
 * engine (rust-wasm-v1) and the real Pixel-Exact renderer, then writes the result into the plan.
 *
 *   node scripts/plan-progress.mjs                # measure and update the plan
 *   node scripts/plan-progress.mjs --check        # exit 1 if the plan does not match reality
 *   node scripts/plan-progress.mjs --task T2.4    # list every check of one task (prefix: T2, T)
 *
 * A task is done only when all its checks pass; "manual" tasks follow their checkbox in the plan.
 * Needs the WASM build: npm run build:wasm
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { MILESTONES, TASKS } from "../tests/lcd-e2e/rev008-checks.mjs";
import {
  REF_ROOT, compareRegion, decodePngRgba, loadLcdAtlas,
} from "../casio-fx580vnx-ui-spec/04-verification/scripts/verify-lcd-pixel-diff.mjs";
import {
  LcdFramebuffer, renderDisplayFrameToFramebuffer, renderDisplayFrameToRgba3x,
} from "../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/index.mjs";
import { normalizePixelDisplayFrame } from "../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/dom-canvas-adapter.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const PLAN_REL = "docs/plans/PLAN-006-2027-01-02-lcd-symbols-and-operations-fix.md";
const PLAN = path.join(ROOT, PLAN_REL);
const STATUS = ["<!-- progress:begin -->", "<!-- progress:end -->"];
const LOG = ["<!-- progress-log:begin -->", "<!-- progress-log:end -->"];

const atlas = loadLcdAtlas();
const missing = new Set();
for (const font of Object.values(atlas.fonts)) {
  const get = font.glyphs.get.bind(font.glyphs);
  font.glyphs.get = (ch) => {
    const glyph = get(ch);
    if (!glyph && ch !== " ") missing.add(ch);
    return glyph;
  };
}

const backends = new Map();
async function press(keys, backendId = "rust-wasm-v1") {
  if (!backends.has(backendId)) {
    const { createBackend } = await import(`../models/casio-fx580vnx/backends/${backendId}/index.mjs`);
    backends.set(backendId, await createBackend());
  }
  const backend = backends.get(backendId);
  let frame = await backend.resetAll();
  for (const token of keys.split(" ")) {
    const [key, times = "1"] = token.split("*");
    for (let i = 0; i < Number(times); i++) frame = await backend.pressKey(`KEY_${key}`);
  }
  return frame;
}

function dots(frame) {
  const fb = new LcdFramebuffer();
  missing.clear();
  renderDisplayFrameToFramebuffer(fb, normalizePixelDisplayFrame(frame), atlas);
  return { bits: fb.dotMatrix.join(""), missing: [...missing] };
}

/** Engine spellings that the calculator shows as symbols instead. */
const INTERNAL_NAMES = /integrate|diff|sum|prod|log_base|a(?:sin|cos|tan)|CONST|CONV|\dE-?\d/;

/** Visible characters of a math2d tree, in order. */
function treeText(node) {
  if (typeof node === "string") return node;
  if (Array.isArray(node)) return node.map(treeText).join("");
  if (!node || typeof node !== "object") return "";
  return Object.entries(node).filter(([key]) => key !== "type" && key !== "style").map(([, v]) => treeText(v)).join("");
}

const KINDS = {
  async img(check) {
    const want = decodePngRgba(path.join(REF_ROOT, check.name));
    let best = Infinity;
    for (const keys of check.keys) {
      const frame = await press(keys);
      for (const cursorVisible of [true, false]) {
        const shown = normalizePixelDisplayFrame({ ...frame, cursorVisible });
        const got = renderDisplayFrameToRgba3x(shown, atlas, "light-pure-bw", { exactMode: true });
        best = Math.min(best, compareRegion(got, want.rgba, 0, 0, want.width - 1, want.height - 1, 1).diffPixels);
        if (best === 0) return null;
      }
    }
    return `lệch ${best} pixel so với ảnh chính hãng`;
  },
  async val(check) {
    const frame = await press(check.keys[0], check.backend);
    if (check.orUnsupported && /not supported/i.test(String(frame.display))) return null;
    const got = String(frame.display);
    const ok = frame.screen !== "ErrorScreen" && (check.want instanceof RegExp ? check.want.test(got) : got === check.want);
    return ok ? null : `ra "${got}", cần ${check.want}`;
  },
  async line(check) {
    const got = String((await press(check.keys[0])).inputLine);
    return got === check.want ? null : `dòng nhập là "${got}", cần ${check.want}`;
  },
  async drawn(check) {
    const frame = await press(check.keys[0]);
    const placeholder = dots({ screen: "UnmappedScreen", baseNRadix: frame.baseNRadix, indicators: [] });
    const got = dots(frame);
    if (got.bits === placeholder.bits) return `màn hình ${frame.screen} chưa được vẽ`;
    return got.missing.length ? `thiếu glyph ${got.missing.join(" ")}` : null;
  },
  async sym(check) {
    const shown = normalizePixelDisplayFrame(await press(check.keys[0]));
    const text = treeText(shown.math2d ?? shown.inputLine);
    const raw = text.match(INTERNAL_NAMES);
    return raw ? `còn hiện chữ "${raw[0]}" trong "${text}"` : null;
  },
  async ind(check) {
    const lit = (await press(check.keys[0])).indicators;
    const wrong = [...check.on.filter((i) => !lit.includes(i)), ...check.off.filter((i) => lit.includes(i))];
    return wrong.length ? `sai chỉ báo ${wrong.join(", ")}` : null;
  },
};

async function runTask(id) {
  const results = [];
  for (const check of TASKS[id] ?? []) {
    let failure;
    try {
      failure = await KINDS[check.kind](check);
    } catch (err) {
      failure = `lỗi khi chạy: ${err.message}`;
    }
    results.push({ check, failure });
  }
  return results;
}

/** Put off by the project owner: listed, but not counted as work to do. */
const DEFERRED = "Tạm hoãn";

/** Plan checkbox of a manual task: "- [x] **T4.7**", "- [ ] **T5.7** (tạm hoãn)". */
function manualState(plan, id) {
  const m = plan.match(new RegExp(`^- \\[([ x])\\] \\*\\*${id.replace(".", "\\.")}\\*\\*( \\(tạm hoãn\\))?`, "m"));
  if (!m) throw new Error(`${PLAN_REL} has no checkbox for manual task ${id}`);
  return m[1] === "x" ? "Xong" : m[2] ? DEFERRED : "Chưa làm";
}

const bar = (ok, n) => "█".repeat(Math.floor((ok / n) * 10)).padEnd(10, "░");
const between = (text, [a, b]) => text.slice(text.indexOf(a) + a.length, text.indexOf(b));
const replaceBetween = (text, marks, body) =>
  text.slice(0, text.indexOf(marks[0]) + marks[0].length) + body + text.slice(text.indexOf(marks[1]));

async function measure(plan) {
  const summary = [];
  const detail = [];
  const sum = { ok: 0, n: 0, done: 0, tasks: 0 };
  for (const [mid, title, tasks] of MILESTONES) {
    const ms = { ok: 0, n: 0, done: 0, tasks: tasks.length };
    for (const [id, name, manual] of tasks) {
      if (!plan.includes(`**${id}**`)) throw new Error(`${PLAN_REL} does not describe task ${id}`);
      let state;
      let count = "kiểm tay";
      if (manual) {
        state = manualState(plan, id);
      } else {
        const results = await runTask(id);
        const ok = results.filter((r) => !r.failure).length;
        ms.ok += ok;
        ms.n += results.length;
        count = `${ok}/${results.length}`;
        state = ok === results.length ? "Xong" : ok > 0 ? "Một phần" : "Chưa đạt";
      }
      if (state === "Xong") ms.done++;
      if (state === DEFERRED) ms.tasks--;
      detail.push(`| ${id} | ${name} | ${count} | ${state} |`);
    }
    summary.push(`| **${mid}** ${title} | ${ms.done}/${ms.tasks} | ${ms.n ? `${ms.ok}/${ms.n}` : "—"} | ${ms.n ? `\`${bar(ms.ok, ms.n)}\`` : "—"} |`);
    sum.ok += ms.ok;
    sum.n += ms.n;
    sum.done += ms.done;
    sum.tasks += ms.tasks;
  }
  const body = [
    "", `**Tổng: ${sum.done}/${sum.tasks} việc xong · ${sum.ok}/${sum.n} kiểm tra đạt (${Math.floor((sum.ok / sum.n) * 100)}%)**`, "",
    "| Mốc | Việc xong | Kiểm tra đạt | |", "| --- | :---: | :---: | --- |", ...summary, "",
    "| Mã | Việc | Kiểm tra đạt | Trạng thái |", "| --- | --- | :---: | --- |", ...detail, "", "",
  ].join("\n");
  return { body, sum };
}

const argv = process.argv.slice(2);
if (!fs.existsSync(path.join(ROOT, "packages/web-sdk/dist/casio_wasm.wasm"))) {
  console.error("[plan:006] FAIL: missing packages/web-sdk/dist/casio_wasm.wasm. Run: npm run build:wasm");
  process.exit(1);
}
const taskFlag = argv.indexOf("--task");
if (taskFlag >= 0) {
  const prefix = argv[taskFlag + 1] ?? "T";
  let failed = 0;
  for (const id of Object.keys(TASKS).filter((t) => t.startsWith(prefix))) {
    for (const { check, failure } of await runTask(id)) {
      if (failure) failed++;
      console.log(`${failure ? "✗" : "✓"} ${id} ${check.name}${failure ? ` — ${failure}\n      ${check.keys[0]}` : ""}`);
    }
  }
  process.exit(failed ? 1 : 0);
}

const plan = fs.readFileSync(PLAN, "utf8");
const { body, sum } = await measure(plan);
if (argv.includes("--check")) {
  if (between(plan, STATUS) !== body) {
    console.error(`[plan:006] FAIL: ${PLAN_REL} does not match the measured progress (${sum.ok}/${sum.n}). Run: npm run plan:006`);
    process.exit(1);
  }
  console.log(`[plan:006] PASS: plan matches reality, ${sum.done}/${sum.tasks} tasks, ${sum.ok}/${sum.n} checks.`);
} else {
  let next = replaceBetween(plan, STATUS, body);
  const rows = between(next, LOG).trim().split("\n");
  const entry = `| ${sum.done}/${sum.tasks} | ${sum.ok}/${sum.n} |`;
  if (!rows.at(-1).endsWith(entry)) {
    rows.push(`| ${new Date().toISOString().slice(0, 10)} ${entry}`);
    next = replaceBetween(next, LOG, `\n${rows.join("\n")}\n`);
  }
  fs.writeFileSync(PLAN, next, "utf8");
  console.log(`[plan:006] WROTE ${PLAN_REL}: ${sum.done}/${sum.tasks} tasks, ${sum.ok}/${sum.n} checks.`);
}
