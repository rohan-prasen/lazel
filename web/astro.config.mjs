import { copyFileSync, readFileSync } from "node:fs";
import react from "@astrojs/react";
import sitemap from "@astrojs/sitemap";
import starlight from "@astrojs/starlight";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "astro/config";

const INSTALL_SCRIPTS = ["install.sh", "install.ps1"];

function installerScripts() {
  return {
    name: "lazel-installer-scripts",
    hooks: {
      "astro:server:setup"({ server }) {
        server.middlewares.use((req, res, next) => {
          if (req.method !== "GET" && req.method !== "HEAD") return next();
          const pathname = req.url?.split("?")[0];
          const name = INSTALL_SCRIPTS.find((file) => `/${file}` === pathname);
          if (!name) return next();
          const source = new URL(`../script/${name}`, import.meta.url);
          res.setHeader("Content-Type", "text/plain; charset=utf-8");
          res.end(req.method === "HEAD" ? undefined : readFileSync(source));
        });
      },
      "astro:build:done"({ dir }) {
        for (const name of INSTALL_SCRIPTS) {
          copyFileSync(new URL(`../script/${name}`, import.meta.url), new URL(name, dir));
        }
      },
    },
  };
}

export default defineConfig({
  site: "https://lazel.rohanprasenkedari.dev",
  integrations: [
    starlight({
      title: "lazel",
      logo: {
        light: "./src/assets/logo-light.png",
        dark: "./src/assets/logo-dark.png",
      },
      description:
        "Documentation for Lazel, the language-agnostic monorepo task runner with local caching and bounded parallelism.",
      customCss: ["./src/styles/docs.css"],
      social: [
        {
          icon: "github",
          label: "GitHub",
          href: "https://github.com/rohan-prasen/lazel",
        },
      ],
      sidebar: [
        {
          label: "Start Here",
          items: [
            { label: "Overview", slug: "docs" },
            { label: "Getting Started", slug: "docs/guides/getting-started" },
          ],
        },
      ],
    }),
    react(),
    sitemap({
      filter: (page) => !page.includes("/demo"),
    }),
    installerScripts(),
  ],
  vite: { plugins: [tailwindcss()] },
});
