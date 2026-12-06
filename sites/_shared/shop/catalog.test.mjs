import assert from "node:assert/strict";
import {
  CLOUD_CATALOG,
  formatInrPaise,
  isBooksId,
  liveCloudPaise,
  mergeShopCartLine,
  minLivePaise,
  PRICING,
} from "./catalog.js";

assert.equal(CLOUD_CATALOG.length, 4);
assert.deepEqual(
  CLOUD_CATALOG.map((p) => p.id),
  ["free", "live_cloud", "support_only", "custom"]
);
assert.ok(CLOUD_CATALOG.find((p) => p.id === "live_cloud").sellable);
assert.ok(
  CLOUD_CATALOG.find((p) => p.id === "live_cloud").multiShop,
  "live_cloud allows several shops per account"
);
assert.ok(CLOUD_CATALOG.find((p) => p.id === "support_only").sellable);
assert.ok(CLOUD_CATALOG.find((p) => p.id === "custom").quoteOnly);
assert.ok(!CLOUD_CATALOG.find((p) => p.id === "free").sellable);
assert.equal(minLivePaise(), 900_000);
assert.equal(liveCloudPaise(10, 2.5), 900_000);
assert.equal(liveCloudPaise(11, 3.0), 900_000 + 30_000 + 30_000);
assert.equal(PRICING.stepQuotaGb, 1);
assert.equal(PRICING.stepSpeedMbps, 0.5);
assert.equal(formatInrPaise(900_000), "₹9,000/yr ex-tax");
assert.equal(formatInrPaise(null), "Quote");
assert.ok(
  !/\bLAN\b/i.test(CLOUD_CATALOG.find((p) => p.id === "free").blurb),
  "free blurb must not mention LAN (shop copy)"
);

const shopA = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
const shopB = "bbbbbbbb-cccc-4ddd-8eee-ffffffffffff";
assert.equal(isBooksId(shopA), true);
assert.equal(isBooksId("not-a-shop"), false);
assert.equal(
  mergeShopCartLine([], { offer: "live_cloud", quotaGb: 10, speedMbps: 2.5 }).reason,
  "books_id_required"
);
assert.equal(
  mergeShopCartLine([], { offer: "support_only", booksId: "nope", priceInrPaise: 300_000 }).reason,
  "books_id_required"
);

let cart = mergeShopCartLine([], {
  offer: "live_cloud",
  booksId: shopA,
  quotaGb: 10,
  speedMbps: 2.5,
  priceInrPaise: 900_000,
});
assert.equal(cart.ok, true);
cart = mergeShopCartLine(cart.lines, {
  offer: "live_cloud",
  booksId: shopB,
  quotaGb: 20,
  speedMbps: 2.5,
  priceInrPaise: 1_200_000,
});
assert.equal(cart.lines.length, 2, "two live_cloud shops stay in the cart");
assert.deepEqual(
  cart.lines.map((l) => l.booksId).sort(),
  [shopA, shopB]
);
cart = mergeShopCartLine(cart.lines, {
  offer: "live_cloud",
  booksId: shopA,
  quotaGb: 12,
  speedMbps: 3,
  priceInrPaise: 990_000,
});
assert.equal(cart.lines.length, 2, "same shop reconfigures instead of stacking");
assert.equal(cart.lines.find((l) => l.booksId === shopA).quotaGb, 12);
assert.equal(cart.lines.find((l) => l.booksId === shopB).quotaGb, 20);

const supportOnA = mergeShopCartLine(cart.lines, {
  offer: "support_only",
  booksId: shopA,
  priceInrPaise: 300_000,
});
assert.equal(supportOnA.ok, false);
assert.equal(supportOnA.reason, "support_included");
const supportOnC = mergeShopCartLine(cart.lines, {
  offer: "support_only",
  booksId: "cccccccc-dddd-4eee-8fff-000000000000",
  priceInrPaise: 300_000,
});
assert.equal(supportOnC.ok, true);
assert.equal(supportOnC.lines.length, 3);

console.log("catalog.test.mjs OK");
