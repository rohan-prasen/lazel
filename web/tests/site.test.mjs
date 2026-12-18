import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
const { test } = process.env.VITEST ? await import("vite-plus/test") : await import("node:test");

const html = readFileSync(new URL("../dist/index.html", import.meta.url), "utf8");

test("both installers match the documented commands", () => {
  const readme = readFileSync(new URL("../../README.md", import.meta.url), "utf8");
  const commands = readme.match(/^(?:curl |powershell ).+$/gm);
  assert.equal(commands.length, 2);
  for (const command of commands) {
    assert.ok(html.includes(`<code>${command.replaceAll('"', "&quot;")}</code>`));
  }
});

test("the demo matches cold and warm output from the mixed-language verifier", () => {
  const verifier = readFileSync(
    new URL("../../examples/mixed-language/verify.sh", import.meta.url),
    "utf8",
  );
  const traces = [...html.matchAll(/<samp>(.*?)<\/samp>/gs)].map(([, output]) =>
    output
      .replaceAll("</span>", "\n")
      .replace(/<[^>]+>/g, "")
      .trim(),
  );
  const expected = [...verifier.matchAll(/^(?:miss|hit)=\$\(printf '([^']+)'\)/gm)].map(
    ([, lines]) => lines.replaceAll("\\n", "\n"),
  );
  assert.equal(expected.length, 2);
  assert.deepEqual(traces, expected);
});

test("the comprehensive landing page documents v0.1.6 caching, parallelism, self-update, and roadmap", () => {
  for (const snippet of [
    "lazel.toml",
    "--concurrency 2",
    "--filter",
    "323.5 ms",
    "206.0 ms",
    "6.6 ms",
    "lazel update",
    "Turborepo",
    "Bazel",
    "PLAN.md",
  ]) {
    assert.ok(html.includes(snippet), `expected built page to include ${snippet}`);
  }
});

test("example commands use supported flags and TOML annotations stay out of copied text", () => {
  assert.doesNotMatch(html, /lazel run [^<]* -j\b/);
  const [, sample] = html.match(/<pre class="annotated-toml"[^>]*><code>(.*?)<\/code>/s);
  const toml = sample.replace(/<[^>]+>/g, "");
  assert.match(toml, /^\s*\[projects.generator\]/);
  assert.doesNotMatch(toml, /^\s*\d/m);
});

test("homepage reveals are lazy and the original demos remain available", () => {
  const demo = readFileSync(new URL("../dist/demo/index.html", import.meta.url), "utf8");
  const reveal = html.indexOf('aria-label="Parallel build example"');
  assert.ok(reveal > html.indexOf('id="config"') && reveal < html.indexOf('id="scheduler"'));
  assert.match(html, /aria-label="Replay Lazel logo reveal"/);
  assert.equal(html.match(/client="visible"/g)?.length, 2);
  assert.match(demo, /reveal the glow/);
  assert.match(demo, /aria-label="Replay 21st.dev reveal"/);
});

test("mobile navigation exposes the same destinations as desktop", () => {
  const links = [...html.matchAll(/<nav\b[^>]*>(.*?)<\/nav>/gs)].map(([, body]) =>
    [...body.matchAll(/href="([^"]+)"/g)].map(([, href]) => href),
  );
  assert.ok(links[0].includes("#install"));
  assert.deepEqual(links[1], links[0]);
  assert.match(html, /popovertarget="mobile-nav"/);
});
