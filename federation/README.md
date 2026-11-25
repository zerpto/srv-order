# Orders frontend

The pluggable frontend of the order service: a first-party extension for the web app
(`web.app`) to load at run time. The theme and components come from [`@zerpto/ui`](../../web.ui).
The backend is in [`../service`](../service).

Screens (English and Bahasa Indonesia) for purchase orders and sales orders:

| Path                                  | Screen                                                                                                                                           |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `/order`, `/order/purchasing`         | Purchase order list: status, vendor and created-date filters, sort by number or order date, load more                                            |
| `/order/sales`                        | Sales order list, same with customers                                                                                                            |
| `/order/{purchasing,sales}/new`       | Create: counterparty, lines, note, dates, currency; save the draft, or save and submit or confirm it; can start from an order or a party (below) |
| `/order/{purchasing,sales}/{id}`      | Read-only document: party, flow bar, progress, lines, totals, and the moves (submit, cancel, close; confirm, cancel) each behind a confirmation  |
| `/order/{purchasing,sales}/{id}/edit` | Edit a draft, same layout as create                                                                                                              |

A new order can be started from a link. `?duplicate=<order id>` copies that order. `/order/purchasing/new?vendor=<vendor id>`
and `/order/sales/new?customer=<customer id>` (the partner API's ids; the partner pages link here) open the form with that
party selected, as if picked by hand; it can still be changed. A party that is unknown, archived or can't be read leaves
the form empty. `duplicate` wins over the party, the other kind's parameter is ignored, and so are all of them on edit.

It calls the order API (`/v1/purchasing/orders`, `/v1/sales/orders`) and, for names, pickers and progress, the partner,
inventory, accounting, IAM (the menu), fulfillment, invoicing and payment APIs (see `Service dependencies` in `../service/README.md`), all
through the host's `apiFetch`. The manifest declares the permissions `purchasing.*` and `sales.*` and two menu entries
(Purchase orders under `purchases`, Sales orders under `sales`), which is how `web.app` finds the pages.

**`web.app` cannot load it yet.** See [How the web app finds it](#how-the-web-app-finds-it).

One **Next.js 16** app serves everything on **one port, 3009**:

| URL                                         | What                                                |
| ------------------------------------------- | --------------------------------------------------- |
| <http://localhost:3009/>                    | Index page listing these URLs                       |
| <http://localhost:4009/manifest.yaml>       | The extension's manifest                            |
| <http://localhost:3009/mf/mf-manifest.json> | Module Federation manifest, the manifest's `remote` |
| `http://localhost:3009/mf/static/...`       | Remote entry, chunks and stylesheets                |

Next.js cannot expose Module Federation modules itself, so the federated UI in `remote/` is built
by **Rsbuild** (Module Federation 2.0) into `public/mf/`, which Next.js serves as static files. That
output is generated and gitignored.

The contract between host and extension (props, shared libraries, CSS scoping) is defined in
`web.ui`: read [its README](../../web.ui/README.md) and `src/extension.ts`. It is not repeated here.

## Set up and run

Needs Node 22.12 or later and pnpm. `@zerpto/ui` is downloaded from GitHub by `pnpm install`, within
the range in `package.json`.

```bash
pnpm install
pnpm dev                      # for web.app, http://localhost:3009
pnpm dev:standalone           # alone, with a mock host, same address
pnpm build && pnpm start      # production
```

| Command                                       | What                                                               |
| --------------------------------------------- | ------------------------------------------------------------------ |
| `pnpm dev`                                    | Builds the remote, rebuilds it on change, and runs `next dev`      |
| `pnpm build`                                  | `public/mf/` (Rsbuild), then `next build`                          |
| `pnpm start`                                  | `next start` on what `pnpm build` made                             |
| `pnpm dev:standalone`                         | Rsbuild dev server with the mock host                              |
| `pnpm build:standalone`, `preview:standalone` | The mock host as a static site in `dist-standalone/`, and serve it |
| `pnpm typecheck`, `pnpm format:check`         | Checks                                                             |

- The remote is **always a production build**, so a `next dev` and a production web app can both
  load it. There is no hot reload inside the web app: after a change under `remote/`, reload the
  page. Use the standalone run for hot reload.
- The servers use the same port, so run one at a time. `pnpm dev` and `pnpm build` also write the
  same folders; run `pnpm build` again before `pnpm start`.
- Rsbuild prints a Module Federation warning that CORS options are not set. With `pnpm dev`, CORS
  is set in `proxy.ts`, not by an Rsbuild server.

### Standalone mock host

`remote/standalone/` stands in for the web app, with switches for language and dark mode and links to the two lists. It
passes every permission the pages look at, and `mock-api.ts` answers their calls with a few sample records. It runs on
Rsbuild alone, without Next.js. It is never part of the build for the host, and `dist-standalone/`
must never be deployed for the web app.

## Local development

For local development `package.json` can point `@zerpto/ui` at the sibling folder,
`"@zerpto/ui": "link:../../web.ui"` (`web.ui` must be checked out next to `srv.order`); the released form is:

```json
"@zerpto/ui": "git+https://github.com/zerpto/web-ui.git#semver:~0.1.1"
```

Switch by editing that line and running `pnpm install` to regenerate `pnpm-lock.yaml`. The image build and the release
need the git form (`make build-prod` refuses the link); see "Docker" in the root `README.md`. Nothing has to be
built in `web.ui`: its `exports` point at `src/`, which Rsbuild compiles with this app. `web.ui` needs its own
`pnpm install` (its React and Headless UI come from there only for type checks; `resolve.dedupe` in
`rsbuild.config.ts` and the `react` paths in `tsconfig.remote.json` keep one copy). `make build-dev` passes
`web.ui` as a build context, so the image can be built with the link.

## Settings

The port is `port` in [`extension.json`](extension.json). Override it with the `PORT` environment
variable (`PORT=3114 pnpm dev`), not in `.env`. The rest is in [`.env.example`](.env.example),
read when the server starts (no rebuild needed):

| Variable        | Default                   | What                                                                              |
| --------------- | ------------------------- | --------------------------------------------------------------------------------- |
| `EXTENSION_URL` | `http://localhost:<port>` | Public address of this app. The backend reads it too, for the manifest's `remote` |
| `WEB_APP_URL`   | `http://localhost:3000`   | The one origin allowed (CORS) to load the remote                                  |

## How the web app finds it

`order` is a first-party extension, not a core one: it is registered in IAM with the address of its `manifest.yaml` (`POST /v1/iam/extensions`, then approved) and each company enables it. Nothing registers it yet. The backend serves the manifest at `/manifest.yaml`; the file is `../manifest.yaml`.

### The web app's way to the page

Done through the manifest's menu entries
(`/order/purchasing`, `/order/sales`): `web.app` loads an extension for a path only when a menu entry
of its manifest owns that path (`web.app/src/lib/extension-routes.ts`). Not yet checked end to end,
as nothing registers the extension yet.

The order screens show the `pending_approval` status (badge, and only Cancel offered).

The lines editor of the order form (`remote/components/lines-editor.tsx`) uses the shared `EditableTable` and
`TableTotals` of `@zerpto/ui`: the item column is frozen, errors are placed per cell (`lines.N.field` of a `422`),
and items are searched in inventory as you type.

The order pages are built from the document kit of `@zerpto/ui`. A view page (`components/order-document.tsx` with
`purchase-order-view.tsx` and `sales-order-view.tsx`) and the create and edit page (`components/order-form.tsx`) share
that layout; the lists are `pages/orders-page.tsx`.

The pages follow the dummy design in `web.app`. The new and edit forms share one layout: a large vendor or customer
picker (rich options with contact, terms, open orders and, for customers, the credit limit), a quotation picker (Soon),
a lines table with a money field for the unit price and a tax rate per line (Soon: there is no tax service yet), notes, and a files card (Soon). The flow
bar has this service's step, the receipts or deliveries step, the bill or invoice step and the payment step live;
quotation is shown disabled with a "Soon" badge. The receipts or deliveries step lists the order's documents from fulfillment
(cancelled ones left out), the bill or invoice step those from invoicing (void ones left out, each checked against the
order by its lines). Both link to `<route>/<id>` and `<route>?order=<id>`, with `route` taken from the menu. Without the
owner's `.read` key or menu entry, while loading, or when a call fails, the step is shown as unavailable: dimmed, no
count, no links. A bill line names only a goods receipt line, so the bill step also needs fulfillment's
`purchasing.read`.

The payment step lists the customer's (sales) or vendor's (purchase) posted payments that have an allocation to one of
the order's invoices or bills, each once with the sum applied to them, and links them to `/payment/ar/<id>` or
`/payment/ap/<id>`. It reads every page of the party's payments, as the list is filtered here. A purchase order's step
also lists the down payments made against the order (`purchase_order_id`), applied or not, each once with the payment's
amount less anything it put on other orders' bills. The step is done when all the order's invoices or bills (drafts
included, void ones not) have nothing left to pay, and partial when something of them is paid, both by their `total` and
`amount_due`; a down payment also makes it partial. A document that also covers another order counts whole. Without
`zerpto.payment.ar.read` or `zerpto.payment.ap.read`, or when the invoices or bills or the payments can't be read, the
step is shown as unavailable, down payments included.

"Receive goods", "Create delivery", "Create bill" and "Create invoice" open the owner's new page: the address is the
`create_route` of its entry in `GET /v1/iam/menu`, with `?order=<id>`. They show only for an order with something left,
to a user with the owner's `.manage` key, and are left out when the menu has no such entry. "Something left" is: to
receive or deliver, from the order's own quantities; to invoice, a line delivered beyond what the non-void invoices
hold; to bill, a posted receipt line that no non-void bill holds.

Received, billed, delivered and invoiced progress is what the order itself reports on its lines. `todo.md` lists what
the design has and the contracts do not serve yet.

## Layout

```
extension.json              key, route, port
app/page.tsx                index page
proxy.ts                    CORS for /mf/*
lib/config.ts               public URL and web app origin
rsbuild.config.ts           builds remote/ into public/mf/, or the standalone mock host
scripts/run.mjs             runs the processes of pnpm dev and pnpm start
remote/Routes.tsx           the exposed module: page switch
remote/router.ts            app paths and path matching
remote/messages.ts          every text, en and id
remote/permissions.ts       the permission keys and what each lets the user do
remote/api/                 hand-typed wire types, the client over apiFetch, hooks
remote/lib/                 decimal-string money (no floats), form values and validation
remote/components/          document view pages, order form, line editor and table, action dialog
remote/pages/               one file per page
remote/hosted.ts            entry of the build for the host
remote/standalone/          mock host (never part of the hosted build)
```

## Writing pages

- `Routes` receives the whole pathname in `path`. Add a page in `router.ts` and `Routes.tsx`.
- Navigate with the `Link` and `navigate` props, never `window.location`.
- Do not add a `UiProvider` or `ExtensionScope` outside `remote/standalone/`: the host provides both.
- Call the platform API with the `apiFetch` prop only. Do not set `Authorization`. Show failures
  with `QueryError`. A new endpoint also needs a canned answer in `remote/standalone/mock-api.ts`.
- Permissions only hide controls; the service enforces access.
- Every text goes in `messages.ts` in both languages.
- The host's React and `@zerpto/ui` are used at run time, whatever versions are installed here.
- A portal you render yourself needs `useExtensionScope()`; see the `web.ui` README for this and the
  other CSS rules.

## Deploy

Run `pnpm build`, then `pnpm start` with `EXTENSION_URL=https://<public address>` and
`WEB_APP_URL=<web app origin>`. Don't let a proxy or CDN cache `mf-manifest.json` and
`manifest.yaml` for long; the files under `mf/static/` carry content hashes.
