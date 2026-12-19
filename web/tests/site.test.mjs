import { strict as assert } from "node:assert";
import { existsSync, readFileSync } from "node:fs";
const { test } = process.env.VITEST ? await import("vite-plus/test") : await import("node:test");

const html = readFileSync(new URL("../dist/index.html", import.meta.url), "utf8");

test("both installers match the documented commands", () => {
  const readme = readFileSync(new URL("../../README.md", import.meta.url), "utf8");
  const commands = readme.match(/^(?:curl |powershell ).+$/gm);
  assert.equal(commands.length, 2);
  assert.ok(commands[0].includes("https://lazel.rohanprasenkedari.dev/install.sh"));
  assert.ok(commands[1].includes("https://lazel.rohanprasenkedari.dev/install.ps1"));
  for (const command of commands) {
    assert.ok(html.includes(`<code>${command.replaceAll('"', "&quot;")}</code>`));
  }
});

test("hosted installer scripts are emitted verbatim with plain-text Vercel headers", () => {
  const vercel = JSON.parse(readFileSync(new URL("../vercel.json", import.meta.url), "utf8"));
  for (const name of ["install.sh", "install.ps1"]) {
    const source = readFileSync(new URL(`../../script/${name}`, import.meta.url));
    const built = readFileSync(new URL(`../dist/${name}`, import.meta.url));
    assert.deepEqual(built, source, `expected dist/${name} to match script/${name}`);
    if (name === "install.sh") {
      assert.equal(built.includes(0x0d), false, "expected dist/install.sh to use LF line endings");
    }
    const rule = vercel.headers.find((entry) => entry.source === `/${name}`);
    assert.ok(rule, `expected Vercel header rule for /${name}`);
    assert.ok(
      rule.headers.some(
        (header) => header.key === "Content-Type" && header.value === "text/plain; charset=utf-8",
      ),
      `expected text/plain Content-Type header for /${name}`,
    );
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

test("the landing page documents v0.1.7/v0.1.8 features, caching, parallelism, comparison, and roadmap", () => {
  for (const snippet of [
    "lazel.toml",
    "lazel init",
    "--affected",
    "--dry",
    "--graph",
    "^build",
    "--concurrency 2",
    "--filter",
    "323.5 ms",
    "206.0 ms",
    "6.6 ms",
    "lazel update",
    "GNU Make",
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
  assert.match(toml, /^\s*\[workspace\]/);
  assert.match(toml, /\[projects\.generator\]/);
  assert.doesNotMatch(toml, /^\s*\d/m);
});

test("abandoned WebGL demos are removed from the built output", () => {
  assert.equal(existsSync(new URL("../dist/demo/index.html", import.meta.url)), false);
  assert.doesNotMatch(html, /honey-ember|scroll-gradient-reveal|liquid-glass-logo/i);
});

test("centered hero links to setup and GitHub before the interactive showcase", () => {
  const hero = html.match(/<section id="hero-thesis".*?<\/section>/s)?.[0] ?? "";
  assert.match(hero, /hero-horizon/);
  assert.match(hero.replace(/<[^>]+>/g, ""), /Bazel discipline\.\s+Without Starlark\./);
  assert.doesNotMatch(hero, /hero-release|data-latest-release-badge/);
  assert.match(html, /data-replay-run/);
  assert.match(html, /id="view-output"/);
  assert.match(hero, /href="\/docs\/guides\/getting-started\/"/);
  assert.match(hero, /href="https:\/\/github.com\/rohan-prasen\/lazel"/);
  assert.doesNotMatch(hero, /aurora|routing-plate|hero-install-box/);
  assert.match(html, /data-hero-copy-install.*id="task-graph".*class="metrics-band"/s);
  assert.match(html, /href="#task-graph"/);
});

test("the halftone footer keeps navigation available before hydration", () => {
  const footer = html.match(/<footer\b[^>]*>.*?<\/footer>/s)?.[0] ?? "";
  assert.match(footer, /<canvas[^>]*footer-wordmark[^>]*aria-hidden="true"/);
  assert.match(footer, /href="\/docs\/guides\/getting-started\/"/);
  assert.match(footer, /href="#hero-thesis">Back to top/);
  assert.equal(footer.match(/<nav\b/g)?.length, 3);
});

test("the recessed masthead retains the theme, repo and Workbench shortcut", () => {
  const header = html.match(/<header\b.*?<\/header>/s)?.[0] ?? "";
  assert.match(header, /Lazel home.*aria-label="Primary".*class="menu-toggle"/s);
  assert.match(header, /data-theme-select.*View Lazel on GitHub.*data-open-workbench.*data-mod-key/s);
});

test("mobile navigation exposes the same destinations as desktop", () => {
  const links = [...html.matchAll(/<nav\b[^>]*>(.*?)<\/nav>/gs)].map(([, body]) =>
    [...body.matchAll(/href="([^"]+)"/g)].map(([, href]) => href),
  );
  assert.ok(links[0].includes("#install"));
  assert.deepEqual(links[1], links[0]);
  assert.match(html, /popovertarget="mobile-nav"/);
});

test("interactive experience integrates Vaul wrapper, Workbench triggers, TOML copy, Starlight docs, and unified sitemap", () => {
  const sitemapIndex = readFileSync(new URL("../dist/sitemap-index.xml", import.meta.url), "utf8");
  const sitemapUrls = readFileSync(new URL("../dist/sitemap-0.xml", import.meta.url), "utf8");
  const docsHome = readFileSync(new URL("../dist/docs/index.html", import.meta.url), "utf8");
  const docsGuide = readFileSync(
    new URL("../dist/docs/guides/getting-started/index.html", import.meta.url),
    "utf8",
  );
  assert.match(html, /data-vaul-drawer-wrapper/);
  assert.match(html, /data-open-workbench/);
  assert.match(html, /data-hero-copy-install/);
  assert.match(html, /data-copy-toml/);
  assert.match(html, /href="\/docs"/);
  assert.match(html, /lazel-experience/i);
  assert.match(sitemapIndex, /https:\/\/lazel\.rohanprasenkedari\.dev\/sitemap-0\.xml/);
  assert.match(sitemapUrls, /https:\/\/lazel\.rohanprasenkedari\.dev\//);
  assert.match(sitemapUrls, /https:\/\/lazel\.rohanprasenkedari\.dev\/docs\//);
  assert.match(
    sitemapUrls,
    /https:\/\/lazel\.rohanprasenkedari\.dev\/docs\/guides\/getting-started\//,
  );
  assert.doesNotMatch(sitemapUrls, /\/demo/);
  assert.match(docsHome, /Lazel Documentation/);
  assert.match(docsGuide, /Getting Started/);
  assert.doesNotMatch(html, /[—–]/, "expected zero em-dashes or en-dashes on the landing page");
});

test("design taste checks enforce clean headings, hero clutter rules, and accessible copy ticks", () => {
  const styleCss = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  assert.doesNotMatch(styleCss, /background-clip:\s*text/, "headings must not use gradient text fills");
  assert.doesNotMatch(html, /class="[^"]*\bhero-(?:eyebrow|grid)\b/, "hero must not render eyebrow pills or decorative grids");

  assert.match(html, /<symbol id="check-glyph"/, "landing page sprite must define #check-glyph for copy feedback");
  const copyButtons = [...html.matchAll(/<button\b[^>]*(?:class="copy-btn"|data-hero-copy-install|data-copy-hero-cmd|data-copy-inline|data-copy-toml)[^>]*>[\s\S]*?<\/button>/g)];
  assert.ok(copyButtons.length >= 6, `expected at least 6 static copy buttons, found ${copyButtons.length}`);
  for (const [buttonHtml] of copyButtons) {
    assert.match(buttonHtml, /#copy-glyph/, "every static copy button must render a <use href=\"#copy-glyph\"> target for tick swap");
  }
  const experienceSrc = readFileSync(new URL("../src/components/lazel-experience.tsx", import.meta.url), "utf8");
  assert.match(experienceSrc, /#check-glyph/, "interactive copy handler must swap copy icons to #check-glyph");
});
