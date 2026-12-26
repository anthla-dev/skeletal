# Deploying

The site is a folder of static files on Cloudflare Pages' free plan.

## From your machine

You need Node.js 22.19 or newer, Rust from [rustup](https://rustup.rs), and a free Cloudflare account.

1. Install the dependencies and sign in:

   ```bash
   rustup toolchain install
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

   Outside of GitHub, the compiler is packed quickly instead of tightly. Set `CI=1` for the first build to get the smaller files that GitHub makes.

To try a change online without touching the live site, upload a preview:

```bash
npm run build
npx wrangler pages deploy dist --project-name skeletal --branch preview
```

## From GitHub

`ci.yml` runs every check and test on every pull request, then uploads a preview, checks it, and puts its address in the run's summary. Pull requests from forks and from Dependabot get no preview, because GitHub doesn't give them the secrets.

`deploy.yml` runs `ci.yml` again on every push to `main`, unless only Markdown changed. If all of it passes, it builds and uploads the site, and then checks the live one.

Both need two secrets, under **Settings → Secrets and variables → Actions**:

- `CLOUDFLARE_API_TOKEN`: create a custom token under **Account API tokens** in the Cloudflare dashboard, with the permission **Account → Cloudflare Pages → Edit**.
- `CLOUDFLARE_ACCOUNT_ID`: `npx wrangler whoami` prints it.

## Checking a deploy

`e2e/site.live.ts` checks a deployed copy of the site. It waits until the new build is served, compares the security headers with `public/_headers`, checks that the browser may keep the compiler, runs a program, and opens the site again without a connection. Every preview and every deploy goes through it. To check any copy yourself, build the same code and give the address:

```bash
npm run build
LIVE_URL=https://skeletal.pages.dev npm run test:live
```

It leaves out the terminal, because Compiler Explorer can be down for reasons of its own. If the terminal can't reach it, check that `connect-src` in `public/_headers` still lists `https://godbolt.org`.

## Going back

If the check of the live site fails, the new version is already online. In the Cloudflare dashboard, open **Workers & Pages → skeletal → Deployments**, find the last good one, and choose **Rollback to this deployment**. Then fix `main`, because the next push deploys it again.

Visitors get the older version at once too, because pages come from the network whenever there is one.

## Switching offline use off

A service worker stays in people's browsers until a new `sw.js` replaces it, so deleting it from the build changes nothing for them. To remove it from every browser, along with the files it kept, change `offlineSite()` to `offlineSite({ retired: true })` in `vite.config.ts` and deploy. Leave it like that for a few months, so that people who rarely come back get it too.
