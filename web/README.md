# Lazel website

From `web/`, use Node.js 22.23.4 or newer. With `pnpm-lock.yaml`, run the commands below. For an npm checkout with `package-lock.json`, use `npm ci` and `npm run` instead.

```sh
pnpm install --frozen-lockfile
pnpm run dev
```

To verify the static site and compare its commands with the CLI documentation and mixed-language fixture, run the following from the same directory.

```sh
pnpm run build
node --test tests/site.test.mjs
pnpm run preview
```

Serve `dist/` at the root of a static host. The site needs no backend. The light and dark PNGs are small exports of the supplied Lazel marks, and self-hosted WOFF2 fonts live under `public/fonts/`.

The task graph adapts [Animated Beam](https://21st.dev/@connor_b10a638f/components/honest-animated-beam) to fixed SVG coordinates. The platform control adapts [GooseUI Install Command](https://21st.dev/@goosen-x/components/gooseui-install-command) with native radios and optional local storage. Both render directly in Astro.
