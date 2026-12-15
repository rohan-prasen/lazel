# Lazel website

Run these commands from `web/` with Node.js 22.23.4 or newer and npm.

```sh
npm ci
npm run dev
```

To verify the static site and compare its commands with the CLI documentation and mixed-language fixture, run the following from the same directory.

```sh
npm run build
node --test tests/site.test.mjs
npm run preview
```

Serve `dist/` at the root of a static host. The site needs no backend. The light and dark PNGs are small exports of the supplied Lazel marks. The original generation prompt for the valley is stored next to the WebP in `src/assets/`.
