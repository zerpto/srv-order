import type { ExtensionApiFetch } from "@zerpto/ui/extension";
import { fromHundredths, lineSubtotal, toHundredths } from "../lib/money";

/** Stands in for the platform API: a few orders of each kind, kept in memory while the page is open. */

const VENDOR = "vnd-0192f3c4-8a1e-7b52-9d36-5e7f1a2c4b80";
const CUSTOMER = "cus-0192f3c4-8a1e-7b52-9d36-5e7f1a2c4b81";
const ITEM = "itm-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25";
const ACCOUNT = "acc-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25";

function line(id: string, extra: Record<string, string>) {
  return {
    id,
    item_id: ITEM,
    description: "Kertas A4 80 gsm",
    quantity: "100.00",
    unit_price: "52000.00",
    tax_rate_id: null,
    account_id: ACCOUNT,
    line_subtotal: "5200000.00",
    line_tax: "0.00",
    line_total: "5200000.00",
    ...extra,
  };
}

function base(id: string, number: string, status: string) {
  return {
    id,
    number,
    status,
    order_date: "2026-10-10",
    currency: "IDR",
    notes: null,
    subtotal: "5200000.00",
    tax_total: "0.00",
    total: "5200000.00",
    created_at: "2026-10-10T02:15:30Z",
    updated_at: "2026-10-10T02:15:30Z",
  };
}

/** A vendor and a customer in the partner service's `BusinessPartner` shape. */
const VENDOR_RECORD = {
  id: VENDOR,
  code: "V-001",
  name: "PT Kertas Nusantara",
  email: "finance@kertasnusantara.co.id",
  phone: "+62 22 4231 8800",
  tax_id: "01.234.567.8-423.000",
  address: {
    region_id: "reg-0192f3b7-3c4d-7a18-b6e2-9f0d5c8a1e73",
    line1: "Jl. Asia Afrika No. 25",
    line2: null,
    country: "ID",
    province: "Jawa Barat",
    district: "Kota Bandung",
    sub_district: "Sumur Bandung",
    village: "Braga",
    postal_code: "40111",
  },
  payment_terms_days: 30,
  category_name: "Raw materials",
  credit_limit: null,
  contacts: [{ name: "Dewi Lestari", primary: true }],
  status: "active",
  created_at: "2026-10-18T03:21:45Z",
  updated_at: "2026-10-18T03:21:45Z",
};

const CUSTOMER_RECORD = {
  id: CUSTOMER,
  code: "C-001",
  name: "CV Maju Bersama",
  email: "ap@majubersama.co.id",
  phone: "+62 21 5790 1200",
  tax_id: "02.345.678.9-012.000",
  address: {
    region_id: "reg-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25",
    line1: "Jl. Kebon Sirih No. 10",
    line2: "Lantai 3",
    country: "ID",
    province: "DKI Jakarta",
    district: "Kota Administrasi Jakarta Pusat",
    sub_district: "Menteng",
    village: null,
    postal_code: "10310",
  },
  payment_terms_days: 14,
  category_name: "Retail",
  credit_limit: "75000000.00",
  contacts: [{ name: "Budi Santoso", primary: true }],
  status: "active",
  created_at: "2026-10-18T03:21:45Z",
  updated_at: "2026-10-18T03:21:45Z",
};

type Mock = Record<string, unknown> & { id: string; status: string };

const purchasing: Mock[] = [
  {
    ...base("po-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d19", "PO-2026-00017", "partially_received"),
    vendor_id: VENDOR,
    expected_date: "2026-10-25",
    lines: [
      line("pol-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d20", {
        received_quantity: "60.00",
        billed_quantity: "0.00",
      }),
    ],
    down_payment_paid: "0.00",
    down_payment_balance: "0.00",
    approval_id: null,
  },
  {
    ...base("po-0192f3f5-4d7b-7e08-9a21-6c3b8f1d5e74", "PO-2026-00018", "draft"),
    vendor_id: VENDOR,
    expected_date: null,
    lines: [
      line("pol-0192f3f5-4d7b-7e08-9a21-6c3b8f1d5e75", {
        received_quantity: "0.00",
        billed_quantity: "0.00",
      }),
    ],
    down_payment_paid: "0.00",
    down_payment_balance: "0.00",
    approval_id: null,
  },
];
const sales: Mock[] = [
  {
    ...base("so-0192f4a1-3c5d-7e62-8b94-2d7a5f1c9e30", "SO-2026-00031", "draft"),
    customer_id: CUSTOMER,
    delivery_date: "2026-10-26",
    quotation_id: null,
    lines: [
      line("sol-0192f4a1-3c5d-7e62-8b94-2d7a5f1c9e31", {
        delivered_quantity: "0.00",
        invoiced_quantity: "0.00",
      }),
    ],
  },
];

/** A second sales order, with 60 of 100 delivered and not yet invoiced. */
sales.push({
  ...base("so-0192f4b3-7a11-7c95-9e08-4b6d2f8a1c47", "SO-2026-00030", "partially_delivered"),
  customer_id: CUSTOMER,
  delivery_date: "2026-10-24",
  quotation_id: null,
  lines: [
    line("sol-0192f4b3-7a11-7c95-9e08-4b6d2f8a1c48", {
      delivered_quantity: "60.00",
      invoiced_quantity: "0.00",
    }),
  ],
});

/** IAM's menu, as far as the order pages read it: fulfillment's and invoicing's entries. */
const MENU = {
  items: [],
  groups: [
    {
      key: "purchases",
      items: [
        {
          key: "zerpto.fulfillment.goods-receipts",
          route: "/fulfillment/receipts",
          create_route: "/fulfillment/receipts/new",
        },
        {
          key: "zerpto.invoicing.bills",
          route: "/invoicing/bills",
          create_route: "/invoicing/bills/new",
        },
      ],
    },
    {
      key: "sales",
      items: [
        {
          key: "zerpto.fulfillment.deliveries",
          route: "/fulfillment/deliveries",
          create_route: "/fulfillment/deliveries/new",
        },
        {
          key: "zerpto.invoicing.invoices",
          route: "/invoicing/invoices",
          create_route: "/invoicing/invoices/new",
        },
      ],
    },
  ],
  settings: { items: [], groups: [] },
};

/** Fulfillment's documents, by order: two receipts of the purchase order, one delivery. */
const RECEIPTS: Record<string, unknown[]> = {
  "po-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d19": [
    {
      id: "gr-0192f600-0000-7000-8000-000000000002",
      number: "GR-2026-00022",
      status: "draft",
      received_date: "2026-10-22",
    },
    {
      id: "gr-0192f600-0000-7000-8000-000000000001",
      number: "GR-2026-00021",
      status: "posted",
      received_date: "2026-10-18",
      lines: [
        {
          id: "grl-0192f600-0000-7000-8000-000000000011",
          po_line_id: "pol-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d20",
          quantity: "40.00",
          returned_quantity: "0.00",
        },
        {
          id: "grl-0192f600-0000-7000-8000-000000000012",
          po_line_id: "pol-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d20",
          quantity: "20.00",
          returned_quantity: "0.00",
        },
      ],
    },
  ],
};
const DELIVERIES: Record<string, unknown[]> = {
  "so-0192f4b3-7a11-7c95-9e08-4b6d2f8a1c47": [
    {
      id: "dn-0192f600-0000-7000-8000-000000000003",
      number: "DN-2026-00018",
      status: "posted",
      delivery_date: "2026-10-19",
    },
  ],
};

/**
 * Invoicing's documents: a bill for the first received line of the purchase order, and an invoice
 * for 40 of the 60 delivered on the sales order, so both orders still have something left.
 */
const BILLS = [
  {
    id: "bil-0192f700-0000-7000-8000-000000000001",
    number: "AP-2026-00031",
    status: "partially_paid",
    invoice_date: "2026-10-19",
    currency: "IDR",
    total: "2080000.00",
    amount_due: "1580000.00",
    lines: [{ quantity: "40.00", receipt_line_id: "grl-0192f600-0000-7000-8000-000000000011" }],
  },
];
const INVOICES = [
  {
    id: "inv-0192f700-0000-7000-8000-000000000002",
    number: "INV-2026-00045",
    status: "partially_paid",
    invoice_date: "2026-10-20",
    currency: "IDR",
    total: "2600000.00",
    amount_due: "1600000.00",
    lines: [
      {
        quantity: "40.00",
        sales_order_id: "so-0192f4b3-7a11-7c95-9e08-4b6d2f8a1c47",
        sales_order_line_id: "sol-0192f4b3-7a11-7c95-9e08-4b6d2f8a1c48",
      },
    ],
  },
];

/**
 * Payment's vendor payments: a down payment against the purchase order, not yet applied, and a
 * payment of part of that bill.
 */
const VENDOR_PAYMENTS = [
  {
    id: "apy-0192f800-0000-7000-8000-000000000002",
    status: "posted",
    payment_date: "2026-10-16",
    currency: "IDR",
    amount: "1000000.00",
    reference: "TRF-BCA-20261016-0042",
    purchase_order_id: "po-0192f3d2-9c4e-7a63-b1d8-4e2f6a0c7d19",
    allocations: [],
  },
  {
    id: "apy-0192f800-0000-7000-8000-000000000003",
    status: "posted",
    payment_date: "2026-10-25",
    currency: "IDR",
    amount: "500000.00",
    reference: "TRF-BCA-20261025-0093",
    purchase_order_id: null,
    allocations: [{ invoice_id: "bil-0192f700-0000-7000-8000-000000000001", amount: "500000.00" }],
  },
];

/** Payment's customer payments: one of part of that invoice, and of another one of the customer. */
const PAYMENTS = [
  {
    id: "rcp-0192f800-0000-7000-8000-000000000001",
    number: "RCP-2026-00012",
    status: "posted",
    payment_date: "2026-10-24",
    currency: "IDR",
    reference: "TRF-BCA-20261024-0087",
    allocations: [
      { invoice_id: "inv-0192f700-0000-7000-8000-000000000002", amount: "1000000.00" },
      { invoice_id: "inv-0192f700-0000-7000-8000-000000000009", amount: "500000.00" },
    ],
  },
];

const ITEM_RECORD = {
  id: ITEM,
  sku: "KRT-A4",
  name: "Kertas A4 80 gsm",
  unit: "rim",
  status: "active",
  sales_price: { amount: "65000.00", currency: "IDR" },
  purchase_price: { amount: "52000.00", currency: "IDR" },
};

/** `?q=` as the real lists take it: a case-blind match on name or code. */
function matching<T extends { name: string }>(url: URL, records: T[]) {
  const q = (url.searchParams.get("q") ?? "").toLowerCase();
  return records.filter((record) => JSON.stringify(record).toLowerCase().includes(q));
}

const NEXT: Record<string, Record<string, string>> = {
  purchasing: { submit: "approved", cancel: "cancelled", close: "closed" },
  sales: { confirm: "confirmed", cancel: "cancelled" },
};

/** The lines and totals the server would work out for the lines sent. */
function written(kind: "purchasing" | "sales", body: Record<string, unknown>) {
  let total = 0n;
  const sent = (body.lines ?? []) as Record<string, string>[];
  const lines = sent.map((input, index) => {
    const subtotal = lineSubtotal(input.quantity, input.unit_price) ?? 0n;
    total += subtotal;
    return line(`${kind === "purchasing" ? "pol" : "sol"}-0192f500-0000-7000-9000-${index}`, {
      ...input,
      line_subtotal: fromHundredths(subtotal),
      line_total: fromHundredths(subtotal),
      quantity: fromHundredths(toHundredths(input.quantity) ?? 0n),
      ...(kind === "purchasing"
        ? { received_quantity: "0.00", billed_quantity: "0.00" }
        : { delivered_quantity: "0.00", invoiced_quantity: "0.00" }),
    });
  });
  const amount = fromHundredths(total);
  return { lines, subtotal: amount, total: amount };
}

function reply(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

function page(data: unknown[]) {
  const url = "https://api.zerpto.com/v1/mock?page=1&per_page=25";
  return {
    data,
    meta: {
      pagination: {
        page: 1,
        per_page: 25,
        total_items: data.length,
        total_pages: 1,
        self: url,
        first: url,
        prev: null,
        next: null,
        last: url,
      },
    },
  };
}

export const mockApiFetch: ExtensionApiFetch = async (path, init) => {
  const url = new URL(path, "http://mock");
  const method = (init?.method ?? "GET").toUpperCase();
  const parts = url.pathname.split("/").filter(Boolean); // v1, purchasing, orders, id, action

  if (url.pathname === "/v1/iam/menu") return reply({ data: MENU, meta: {} });
  if (url.pathname === "/v1/purchasing/receipts")
    return reply(page(RECEIPTS[url.searchParams.get("purchase_order_id") ?? ""] ?? []));
  if (url.pathname === "/v1/sales/deliveries")
    return reply(page(DELIVERIES[url.searchParams.get("sales_order_id") ?? ""] ?? []));
  // Unfiltered, like a server without the order filters: the screens check the lines.
  if (url.pathname === "/v1/ap/invoices") return reply(page(BILLS));
  if (url.pathname === "/v1/ar/invoices") return reply(page(INVOICES));
  if (url.pathname === "/v1/ap/payments")
    return reply(page(url.searchParams.get("vendor_id") === VENDOR ? VENDOR_PAYMENTS : []));
  if (url.pathname === "/v1/ar/payments")
    return reply(page(url.searchParams.get("customer_id") === CUSTOMER ? PAYMENTS : []));
  if (url.pathname === "/v1/partner/vendors") return reply(page(matching(url, [VENDOR_RECORD])));
  if (url.pathname === "/v1/partner/customers")
    return reply(page(matching(url, [CUSTOMER_RECORD])));
  if (parts[1] === "partner" && parts[3]) {
    const partner = parts[2] === "vendors" ? VENDOR_RECORD : CUSTOMER_RECORD;
    return decodeURIComponent(parts[3]) === partner.id
      ? reply({ data: partner, meta: {} })
      : reply({ error: { message: "No such record." } }, 404);
  }
  if (url.pathname === `/v1/catalog/items/${ITEM}`) return reply({ data: ITEM_RECORD, meta: {} });
  if (url.pathname === "/v1/catalog/items") return reply(page(matching(url, [ITEM_RECORD])));
  if (
    url.pathname === "/v1/sales/customer-summaries" ||
    url.pathname === "/v1/purchasing/vendor-summaries"
  ) {
    const ids = (
      url.searchParams.get("customer_ids") ??
      url.searchParams.get("vendor_ids") ??
      ""
    ).split(",");
    return reply({
      data: {
        currency: "IDR",
        rows: ids.map((party_id) => ({
          party_id,
          open_orders_count: 2,
          open_amount: "4884000.00",
          uninvoiced_amount: "7048500.00",
          ordered_amount: "48840000.00",
          orders_count: 12,
          last_order_date: "2026-11-24",
        })),
      },
      meta: {},
    });
  }
  if (url.pathname === "/v1/sales/customer-items" || url.pathname === "/v1/purchasing/vendor-items")
    return reply({
      data: {
        party_id: url.searchParams.get("customer_id") ?? url.searchParams.get("vendor_id"),
        currency: "IDR",
        total_amount: "18000000.00",
        rows: [
          {
            item_id: ITEM,
            description: "Kertas A4 80 gsm",
            orders_count: 4,
            quantity: "180.00",
            amount: "11700000.00",
            share: "0.6500",
            last_unit_price: "51000.00",
            last_order_date: "2026-11-24",
          },
        ],
      },
      meta: {},
    });
  if (url.pathname === "/v1/accounting/accounts")
    return reply(
      page([
        { id: ACCOUNT, code: "5-1100", name: "Pembelian", is_postable: true, status: "active" },
      ]),
    );

  const kind = parts[1] === "purchasing" ? "purchasing" : parts[1] === "sales" ? "sales" : null;
  if (kind && parts[2] === "orders") {
    const store = kind === "purchasing" ? purchasing : sales;
    const id = parts[3];
    if (!id) {
      if (method === "GET") {
        const status = url.searchParams.get("status");
        return reply(page(store.filter((order) => !status || order.status === status)));
      }
      const body = JSON.parse(String(init?.body ?? "{}")) as Record<string, unknown>;
      const created: Mock = {
        ...base(
          `${kind === "purchasing" ? "po" : "so"}-0192f500-0000-7000-8000-${String(store.length).padStart(12, "0")}`,
          `${kind === "purchasing" ? "PO" : "SO"}-2026-${String(100 + store.length).padStart(5, "0")}`,
          "draft",
        ),
        ...body,
        ...written(kind, body),
      };
      store.push(created);
      return reply({ data: created, meta: {} }, 201);
    }
    const order = store.find((candidate) => candidate.id === decodeURIComponent(id));
    if (!order) return reply({ error: { message: "No such order." } }, 404);
    const action = parts[4];
    if (action) {
      const next = NEXT[kind][action];
      if (!next) return reply({ error: { message: "Not mocked" } }, 404);
      if (order.status !== "draft" && action !== "cancel" && action !== "close")
        return reply({ error: { message: "Only a draft can be moved." } }, 409);
      order.status = next;
    } else if (method === "PATCH") {
      if (order.status !== "draft")
        return reply({ error: { message: "Only a draft order can be edited." } }, 409);
      const body = JSON.parse(String(init?.body ?? "{}")) as Record<string, unknown>;
      Object.assign(order, body, body.lines ? written(kind, body) : {});
    }
    return reply({ data: order, meta: {} });
  }
  return reply({ error: { message: "Not mocked" } }, 404);
};
