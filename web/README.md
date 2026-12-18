# Lazel website

From `web/`, use Node.js 22.23.4 or newer and pnpm.

```sh
pnpm install --frozen-lockfile
pnpm run dev
```

To verify the static site and compare its commands with the CLI documentation and mixed-language fixture, run the following from the same directory.

```sh
pnpm run build
pnpm exec tsc --noEmit
node --test tests/site.test.mjs
pnpm run preview
```

Serve `dist/` at the root of a static host. The site needs no backend. The light and dark PNGs are small exports of the supplied Lazel marks, and self-hosted WOFF2 fonts live under `public/fonts/`. The Astro config copies `../script/install.sh` and `../script/install.ps1` into `dist/` at build time (and serves them at `/install.sh` and `/install.ps1` in dev), and `vercel.json` serves both with `Content-Type: text/plain; charset=utf-8`. When deploying from `web/` on Vercel, keep "Include source files outside of the Root Directory in the Build Step" enabled.

The task graph adapts [Animated Beam](https://21st.dev/@connor_b10a638f/components/honest-animated-beam) to fixed SVG coordinates. The platform control adapts [GooseUI Install Command](https://21st.dev/@goosen-x/components/gooseui-install-command) with native radios and optional local storage. Both render directly in Astro.

## React components

Astro renders the site and hydrates the homepage reveals when they approach the viewport. Visit `/demo/` for Cycloto’s original scroll gradient and the 21st.dev glass logo. The homepage uses the same components with Lazel colors and its four-node mark. The glass renderer includes code from [glass-icon-reveal](https://github.com/zanwei/glass-icon-reveal) under the [MIT license](public/glass-icon-reveal-LICENSE.txt).

The project is already configured. Run `pnpm dlx shadcn@latest info` in `web/` to inspect the paths. The `@/` alias points at `src/`, so `@/components/ui` maps to `web/src/components/ui/`. Keep reusable controls there so shadcn and local imports resolve the same files. Page-specific demos live one level above. The shared stylesheet is `web/src/style.css` and `cn` lives in `web/src/lib/utils.ts`.

For an unconfigured Astro project, start with these commands.

```sh
pnpm astro add react
pnpm add -D typescript @types/react @types/react-dom tailwindcss @tailwindcss/vite
```

Register `tailwindcss()` in the Astro Vite plugins, import `"tailwindcss"` in the global stylesheet, and set `"@/*": ["./src/*"]` under `compilerOptions.paths` in `tsconfig.json`. Run `pnpm dlx shadcn@latest init` once and select the stylesheet and UI alias above. This checkout already contains the resulting configuration.
