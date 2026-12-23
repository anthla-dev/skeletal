# Deploying

The site is a folder of static files on Cloudflare Pages' free plan.

## From your machine

You need Node.js 22.19 or newer and a free Cloudflare account.

1. Install the dependencies and sign in:

   ```bash
   npm ci
   npx wrangler login
   ```

2. Create the Pages project. You only do this once:

   ```bash
   npx wrangler pages project create skeletal --production-branch main
   ```

   If the name is taken, pick another, and change it in `wrangler.toml`, `package.json` and `.github/workflows/ci.yml` too.

3. Build the site and upload it:

   ```bash
   npm run deploy
   ```

To try a change online without touching the live site, upload a preview:

```bash
npm run build
npx wrangler pages deploy dist --project-name skeletal --branch preview
```

## From GitHub

`deploy.yml` lints, tests, builds and deploys every push to `main`, unless only Markdown changed. `ci.yml` runs the same checks and the browser tests on every pull request, then uploads a preview and puts its address in the run's summary. Pull requests from forks and from Dependabot get no preview, because GitHub doesn't give them the secrets.

Both need two secrets, under **Settings → Secrets and variables → Actions**:

- `CLOUDFLARE_API_TOKEN`: create a custom token under **Account API tokens** in the Cloudflare dashboard, with the permission **Account → Cloudflare Pages → Edit**.
- `CLOUDFLARE_ACCOUNT_ID`: `npx wrangler whoami` prints it.

## Checking a deploy

Open the site and press **Run**, then compile something in the terminal. If the terminal can't reach Compiler Explorer, check that `connect-src` in `public/_headers` still lists `https://godbolt.org`.

Two of the headers there are easy to lose and hard to notice. Without cross-origin isolation, interactive problems and clangd stop working. Without the cache rule, every visit downloads the compiler again.

```bash
curl -sI https://skeletal.pages.dev/ | grep -i cross-origin
curl -sI https://skeletal.pages.dev/clang/VERSION/llvm.core.wasm.bin | grep -i cache-control
```

The first should show `same-origin` and `require-corp`, and the second `immutable`. `VERSION` is the version of `@yowasp/clang` in `package-lock.json`.
